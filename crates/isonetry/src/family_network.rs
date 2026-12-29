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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyRecordExt {
    pub session: SessionId,
    pub format: u16,
    #[serde(default, skip_serializing_if = "starts_the_history")]
    pub after: u64,
}

fn starts_the_history(after: &u64) -> bool {
    *after == 0
}

impl Default for FamilyRecordExt {
    fn default() -> Self {
        Self {
            session: SessionId([0; 16]),
            format: 0,
            after: 0,
        }
    }
}

pub fn writer_key(key: &dyn WriterKey) -> Result<VerifyingKey, String> {
    VerifyingKey::from_bytes(&key.public_key()).map_err(|error| error.to_string())
}

pub fn sign_record(
    record: &AcceptedRecord,
    key: &dyn WriterKey,
    sequence: u32,
    backlink: Option<[u8; 32]>,
    limits: WireLimits,
) -> Result<Operation<FamilyRecordExt>, String> {
    sign_record_after(record, key, 0, sequence, backlink, limits, None)
}

fn log_position_holds(record: u64, after: u64, position: u32) -> bool {
    after.checked_add(u64::from(position) + 1) == Some(record)
}

// The replica lane runs over Iroh. Both live and catch-up sync put a
// RawOperation in one CBOR frame. Each byte of its Vec<u8> costs at most
// two encoded bytes; reserve the fixed family header and sync envelope.
fn fits_replica_frame(body: &[u8]) -> bool {
    let frame = murm_sync::StreamSyncLimits::default().max_frame_bytes() as usize;
    body.len() <= frame.saturating_sub(1024) / 2
}

fn sign_record_after(
    record: &AcceptedRecord,
    key: &dyn WriterKey,
    after: u64,
    sequence: u32,
    backlink: Option<[u8; 32]>,
    limits: WireLimits,
    delivery: Option<&[u8]>,
) -> Result<Operation<FamilyRecordExt>, String> {
    if record.format != FAMILY_FORMAT_VERSION || !log_position_holds(record.sequence, after, sequence)
    {
        return Err("family and host log sequences do not match".into());
    }
    let bare;
    let bytes = if let Some(body) = delivery {
        if &AcceptedRecord::decode_with_limits(body, limits)? != record {
            return Err("checkpoint delivery names another accepted record".into());
        }
        body
    } else {
        bare = record.encode_with_limits(limits)?;
        &bare
    };
    let body = Body::from_bytes(bytes);
    let builder = Header::builder()
        .body(bytes)
        .seq_num(sequence)
        .backlink(backlink.map(Hash::from));
    let extensions = FamilyRecordExt {
        session: record.session,
        format: FAMILY_FORMAT_VERSION,
        after,
    };
    let header = header_by(key, builder, extensions).map_err(|error| error.to_string())?;
    let hash = header.hash();
    Ok(Operation {
        hash,
        header,
        body: Some(body),
    })
}

pub fn verify_host_record(
    operation: &Operation<FamilyRecordExt>,
    host: &VerifyingKey,
    session: SessionId,
    limits: WireLimits,
) -> Result<AcceptedRecord, String> {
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
    let header = &signed_operation.header;
    if !log_position_holds(record.sequence, header.extensions.after, header.seq_num) {
        return Err("accepted record sequence does not match its signed log position".into());
    }
    if !record.authentic() {
        return Err("accepted record digest mismatch".into());
    }
    Ok(record)
}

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
        Self::listen(transport, store, session, topic, host, access, limits,
            acceptance::Listener::Records(received)).await
    }

    async fn listen(
        transport: &IrohOverlay,
        store: MunimentStore<B, FamilyRecordExt>,
        session: SessionId,
        topic: [u8; 32],
        host: VerifyingKey,
        access: FamilyRecordAccess,
        limits: WireLimits,
        received: acceptance::Listener,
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

    pub async fn publish(
        &self,
        record: &AcceptedRecord,
        key: &dyn WriterKey,
        limits: WireLimits,
    ) -> Result<Operation<FamilyRecordExt>, String> {
        self.publish_delivery(record, key, limits, None).await
    }

    async fn publish_delivery(
        &self,
        record: &AcceptedRecord,
        key: &dyn WriterKey,
        limits: WireLimits,
        delivery: Option<&[u8]>,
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
            delivery,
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
pub mod invited;
pub mod reach;
pub mod handoff;
mod lifecycle;
pub use lifecycle::{FamilyHostNetwork, FamilyReplicaNetwork, MAX_REPLICA_RECORD_QUEUE};

pub mod stream {
    pub use graphshell_native::{admission, carrier, lifecycle, network_carrier, session_loop};
}
