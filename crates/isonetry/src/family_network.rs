//! Signed host-only family records over JoinedSpace. The `!Send` family world
//! stays on its owner thread; accepted records cross by Tokio channel.

use muniment::Backend;
use murm_replication::{JoinError, MunimentStore, WriterKey, header_by, lane_id};
use murm_sync::{IrohOverlay, JoinedSpace};
use p2panda_core::{
    Body, Hash, Header, Operation, Topic, VerifyingKey, operation::validate_operation,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use crate::family::{AcceptedRecord, FAMILY_FORMAT_VERSION, SessionId, WireLimits};

mod bootstrap;
pub use bootstrap::{
    FamilyCheckpointDescriptor, FamilyCheckpointResource, verify_checkpoint_resource,
};

/// Signed extension used by the single-host accepted-record log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyRecordExt {
    pub session: SessionId,
    pub format: u16,
}

impl Default for FamilyRecordExt {
    fn default() -> Self {
        Self {
            session: SessionId([0; 16]),
            format: 0,
        }
    }
}

/// The verifying key of a record writer.
pub fn writer_key(key: &dyn WriterKey) -> Result<VerifyingKey, String> {
    VerifyingKey::from_bytes(&key.public_key()).map_err(|error| error.to_string())
}

/// Sign one bounded record at its host log position (record sequence is log + 1).
/// The key signs wherever it is kept: the owner's, in custody (dramatis
/// persona document D92).
pub fn sign_record(
    record: &AcceptedRecord,
    key: &dyn WriterKey,
    sequence: u32,
    backlink: Option<[u8; 32]>,
    limits: WireLimits,
) -> Result<Operation<FamilyRecordExt>, String> {
    if record.format != FAMILY_FORMAT_VERSION || record.sequence != u64::from(sequence) + 1 {
        return Err("family and host log sequences do not match".into());
    }
    let bytes = record.encode_with_limits(limits)?;
    let body = Body::from_bytes(&bytes);
    let builder = Header::builder()
        .body(&bytes)
        .seq_num(sequence)
        .backlink(backlink.map(Hash::from));
    let extensions = FamilyRecordExt {
        session: record.session,
        format: FAMILY_FORMAT_VERSION,
    };
    let header = header_by(key, builder, extensions).map_err(|error| error.to_string())?;
    let hash = header.hash();
    Ok(Operation {
        hash,
        header,
        body: Some(body),
    })
}

/// Verify p2panda authorship and the family envelope before insert.
pub fn verify_host_record(
    operation: &Operation<FamilyRecordExt>,
    host: &VerifyingKey,
    session: SessionId,
    limits: WireLimits,
) -> Result<AcceptedRecord, String> {
    // Header's cached in-memory verifier is intentionally permissive in
    // production builds. Decode its signed bytes at this trust boundary: the
    // p2panda decoder performs strict signature verification and recomputes
    // the header hash from those bytes.
    let header = Header::<FamilyRecordExt>::decode(&operation.header.encode())
        .map_err(|error| format!("accepted record header is invalid: {error}"))?;
    if operation.hash != header.hash() {
        return Err("accepted record operation hash does not match its signed header".into());
    }
    let signed_operation = Operation {
        hash: operation.hash,
        header,
        body: operation.body.clone(),
    };
    validate_operation(&signed_operation).map_err(|error| error.to_string())?;
    if &signed_operation.header.verifying_key != host {
        return Err("accepted record was not authored by the pinned host".into());
    }
    if signed_operation.header.extensions.session != session
        || signed_operation.header.extensions.format != FAMILY_FORMAT_VERSION
    {
        return Err("accepted record extension names another family session".into());
    }
    let body = signed_operation
        .body
        .as_ref()
        .ok_or_else(|| "accepted record has no body".to_string())?;
    let record = AcceptedRecord::decode_with_limits(body.to_bytes().as_slice(), limits)?;
    if record.format != FAMILY_FORMAT_VERSION || record.session != session {
        return Err("accepted record body names another family session".into());
    }
    if record.sequence != u64::from(signed_operation.header.seq_num) + 1 {
        return Err("accepted record sequence does not match its signed log position".into());
    }
    let mut unsigned = record.clone();
    let digest = std::mem::take(&mut unsigned.digest);
    if digest.is_empty() || digest != cosmograph::digest(&unsigned) {
        return Err("accepted record digest mismatch".into());
    }
    Ok(record)
}

/// The authenticated transport peer explicitly trusted to receive this full record log.
#[derive(Clone, Copy, Debug)]
pub struct FamilyRecordAccess {
    peer: [u8; 32],
    expires_at_ms: u64,
}

impl FamilyRecordAccess {
    pub fn until(peer: [u8; 32], expires_at_ms: u64) -> Self {
        Self {
            peer,
            expires_at_ms,
        }
    }

    pub fn is_live(&self, now_ms: u64) -> bool {
        now_ms <= self.expires_at_ms
    }

    pub fn permits(&self, peer: [u8; 32], now_ms: u64) -> bool {
        self.peer == peer && self.is_live(now_ms)
    }
}

#[derive(Clone, Copy, Debug)]
struct RecordSyncGate {
    access: FamilyRecordAccess,
    topic: [u8; 32],
}

impl murm_sync::SyncHooks for RecordSyncGate {
    type Handshake = Topic;

    async fn after_handshake(
        &self,
        remote: VerifyingKey,
        topic: &Topic,
    ) -> murm_sync::AfterHandshakeOutcome {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        if *topic == Topic::from(self.topic)
            && now.is_ok_and(|time| {
                self.access.permits(
                    *remote.as_bytes(),
                    u64::try_from(time.as_millis()).unwrap_or(u64::MAX),
                )
            })
        {
            murm_sync::AfterHandshakeOutcome::Accept
        } else {
            murm_sync::AfterHandshakeOutcome::Reject
        }
    }
}

/// One continuously reconciling host-author log and its local store.
pub struct FamilyRecordLane<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    store: MunimentStore<B, FamilyRecordExt>,
    joined: JoinedSpace<FamilyRecordExt>,
    session: SessionId,
    topic: [u8; 32],
    host: VerifyingKey,
    rejected_records: Arc<AtomicU64>,
}

impl<B> FamilyRecordLane<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    /// Start the host-only record lane. Authenticated records are persisted in
    /// Stickleback before they are sent to the owner's local world thread.
    pub async fn join(
        transport: &IrohOverlay,
        store: MunimentStore<B, FamilyRecordExt>,
        session: SessionId,
        topic: [u8; 32],
        host: VerifyingKey,
        access: FamilyRecordAccess,
        limits: WireLimits,
        received: tokio::sync::mpsc::Sender<AcceptedRecord>,
    ) -> Result<Self, JoinError> {
        let (space_host, space_peers) = transport
            .space_parts()
            .ok_or_else(|| JoinError::Spawn("transport gossip is disabled".into()))?;
        let receiving_store = store.clone();
        let topic_for_accept = topic;
        let rejected_records = Arc::new(AtomicU64::new(0));
        let rejects = Arc::clone(&rejected_records);
        let joined = JoinedSpace::join_with_hooks::<_, [u8; 16], _, _, _>(
            &space_host,
            &space_peers,
            lane_id("cosmograph/family-records/v1", topic),
            store.clone(),
            topic,
            move |operation: Operation<FamilyRecordExt>| {
                let store = receiving_store.clone();
                let received = received.clone();
                let host = host.clone();
                let rejects = Arc::clone(&rejects);
                let limits = limits;
                async move {
                    acceptance::accept_incoming(
                        &store,
                        operation,
                        topic_for_accept,
                        session,
                        &host,
                        limits,
                        received,
                        rejects,
                    )
                    .await
                }
            },
            RecordSyncGate { access, topic },
        )
        .await?;
        Ok(Self {
            store,
            joined,
            session,
            topic,
            host,
            rejected_records,
        })
    }

    /// Persist a host-signed record, then publish it to connected replicas.
    /// A publish failure leaves the operation in the log for later resync.
    pub async fn publish(
        &self,
        record: &AcceptedRecord,
        key: &dyn WriterKey,
        limits: WireLimits,
    ) -> Result<Operation<FamilyRecordExt>, String> {
        let author = writer_key(key)?;
        if author != self.host {
            return Err("record signing key differs from pinned family host".into());
        }
        if record.session != self.session {
            return Err("record belongs to another family session".into());
        }
        let log_id = self.session.0;
        let operation = acceptance::sign_next_record(
            &self.store,
            record,
            key,
            &self.host,
            self.session,
            limits,
        )
        .await?;
        let topic = Topic::from(self.topic);
        let inserted = self
            .store
            .insert_indexed_operation(&topic, &operation, &log_id)
            .await
            .map_err(|error| error.to_string())?;
        if !inserted {
            return Err("host record already exists in the operation store".into());
        }
        self.joined
            .publish(operation.clone())
            .map_err(|error| error.to_string())?;
        Ok(operation)
    }

    pub fn sync_status(&self) -> murm_sync::SyncStatus {
        self.joined.sync_status()
    }

    pub fn rejected_records(&self) -> u64 {
        self.rejected_records.load(Ordering::Relaxed)
    }

    pub async fn resync(&self) -> murm_sync::SyncRound {
        self.joined.resync().await
    }

    pub async fn leave_and_wait(self) -> Result<(), JoinError> {
        self.joined.leave_and_wait().await
    }
}

#[cfg(test)]
#[path = "family_network/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "family_network/test_key.rs"]
pub(crate) mod test_key;

#[path = "family_network/acceptance.rs"]
mod acceptance;

#[path = "family_network/stored_suffix.rs"]
mod stored_suffix;

pub use stored_suffix::{StoredSuffix, read_stored_suffix};

mod endpoint_bridge;
pub use endpoint_bridge::{
    AdmittedEndpointRequest, AdmittedRequestPump, AuthenticatedPeerKey, BridgeEndpoint,
    EndpointAnswer, EndpointBridgeError, EndpointBridgeLimits, EndpointCall,
    MAX_ENDPOINT_BRIDGE_QUEUE, MAX_ENDPOINT_MESSAGE_BYTES, MAX_ENDPOINT_RESPONSE_TIMEOUT,
    MissingAuthenticatedPeer,
};
mod record_outbox;
pub use record_outbox::{
    FamilyRecordBatch, FamilyRecordOutbox, MAX_FAMILY_RECORD_BATCH_BYTES, MAX_FAMILY_RECORD_BATCHES,
};
/// Invited peers: the owner's card and the guest's dial (isocosm case 1060).
pub mod invited;
pub mod handoff;
mod lifecycle;
pub use lifecycle::{FamilyHostNetwork, FamilyReplicaNetwork, MAX_REPLICA_RECORD_QUEUE};

/// Graphshell's admitted stream path, re-exported at the wing seam.
///
/// Admission and request semantics remain owned by Graphshell. Cosmograph owns
/// the family host, signed accepted-record log, and replica application.
pub mod stream {
    pub use graphshell_native::{admission, carrier, lifecycle, network_carrier, session_loop};
}
