use super::{
    FamilyCheckpointDescriptor, FamilyCheckpointResource, FamilyRecordAccess, FamilyRecordBatch, FamilyRecordExt,
    FamilyRecordLane, read_stored_suffix, verify_checkpoint_resource, verify_host_record,
};
use super::acceptance::{Delivery, Listener};
use crate::family::{Checkpoint, FamilyReplica, SessionId, WireLimits};
use chirograph::{ProjectionSession, ResourceResponse};
use muniment::Backend;
use murm_replication::{JoinError, MunimentStore};
use murm_sync::IrohOverlay;
use murm_replication::Writer;
use p2panda_core::VerifyingKey;
use std::collections::VecDeque;

pub const MAX_REPLICA_RECORD_QUEUE: usize = 64;

pub struct FamilyHostNetwork<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    lane: FamilyRecordLane<B>,
    store: MunimentStore<B, FamilyRecordExt>,
    signing_key: Writer,
    host_key: VerifyingKey,
    session: SessionId,
    limits: WireLimits,
    publication_gate: tokio::sync::Mutex<()>,
    _discarded_echoes: tokio::task::JoinHandle<()>,
}

impl<B> FamilyHostNetwork<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    pub async fn join(
        transport: &IrohOverlay,
        store: MunimentStore<B, super::FamilyRecordExt>,
        session: SessionId,
        topic: [u8; 32],
        signing_key: Writer,
        access: FamilyRecordAccess,
        limits: WireLimits,
    ) -> Result<Self, String> {
        let host_key = VerifyingKey::from_bytes(&signing_key.public_key())
            .map_err(|error| format!("the record key: {error}"))?;
        let (incoming, mut echoes) = tokio::sync::mpsc::channel(1);
        let discarded_echoes = tokio::spawn(async move { while echoes.recv().await.is_some() {} });
        let lane = match FamilyRecordLane::join(
            transport,
            store.clone(),
            session,
            topic,
            host_key,
            access,
            limits,
            incoming,
        )
        .await
        {
            Ok(lane) => lane,
            Err(error) => {
                let _ = discarded_echoes.await;
                return Err(error.to_string());
            },
        };
        Ok(Self {
            lane,
            store,
            signing_key,
            host_key,
            session,
            limits,
            publication_gate: tokio::sync::Mutex::new(()),
            _discarded_echoes: discarded_echoes,
        })
    }

    pub async fn signed_checkpoint(
        &self,
        checkpoint: Checkpoint,
        projection_session: ProjectionSession,
    ) -> Result<FamilyCheckpointResource, String> {
        let _publication = self.publication_gate.lock().await;
        checkpoint.validate()?;
        if checkpoint.session != self.session {
            return Err("family host network and World name different sessions".into());
        }
        let latest = self
            .store
            .get_latest_entry(&self.host_key, &self.session.0)
            .await
            .map_err(|error| error.to_string())?;
        if let Some(latest) = latest {
            let tail = self
                .store
                .get_operation(&latest.hash)
                .await
                .map_err(|error| error.to_string())?
                .ok_or("checkpoint has no matching signed log tail")?;
            let tail = verify_host_record(&tail, &self.host_key, self.session, self.limits)?;
            if checkpoint.sequence == 0 {
                return Err("empty host checkpoint does not match the nonempty signed log".into());
            }
            if tail.sequence > checkpoint.sequence {
                return Err("checkpoint is behind the signed host log".into());
            }
            if tail.sequence != checkpoint.sequence || tail.digest != checkpoint.parent_digest {
                return Err("checkpoint does not match the signed log tail".into());
            }
        }
        FamilyCheckpointResource::new(
            &checkpoint,
            &self.signing_key,
            projection_session,
            self.limits,
        )
    }

    pub async fn publish_batch(&self, batch: &FamilyRecordBatch) -> Result<usize, String> {
        let _publication = self.publication_gate.lock().await;
        if batch
            .records()
            .iter()
            .any(|record| record.session != self.session)
        {
            return Err("accepted batch belongs to another family session".into());
        }
        self.lane.resync().await;
        let mut published = 0usize;
        for record in batch.records() {
            let latest = self
                .store
                .get_latest_entry(&self.host_key, &self.session.0)
                .await
                .map_err(|error| error.to_string())?;
            let after = match latest {
                Some(latest) => latest.header.extensions.after,
                None => record
                    .sequence
                    .checked_sub(1)
                    .ok_or("accepted record sequence must start at one")?,
            };
            let log_sequence = after
                .checked_add(1)
                .and_then(|first| record.sequence.checked_sub(first))
                .ok_or("accepted record precedes the signed log")?;
            let log_sequence = u32::try_from(log_sequence)
                .map_err(|_| "accepted record exceeds the signed log sequence range")?;
            let after_sequence = log_sequence.checked_sub(1);
            let stored = read_stored_suffix(
                &self.store,
                self.session,
                &self.host_key,
                after_sequence,
                1,
                self.limits.max_bytes,
                self.limits,
            )
            .await?;
            if let Some(existing) = stored.records.first() {
                if existing != record {
                    return Err(format!(
                        "stored host record {} conflicts with accepted batch",
                        record.sequence
                    ));
                }
                published += 1;
                continue;
            }
            if let Err(error) = self
                .lane
                .publish_delivery(record, &self.signing_key, self.limits,
                    batch.delivery(record.sequence, self.limits))
                .await
            {
                let resync = self.lane.resync().await;
                return Err(format!(
                    "publishing family record {} failed after {published} records ({error}); lane resync: {resync:?}",
                    record.sequence
                ));
            }
            published += 1;
        }
        Ok(published)
    }

    pub async fn resync(&self) -> murm_sync::SyncRound {
        self.lane.resync().await
    }

    pub fn host_key(&self) -> VerifyingKey {
        self.host_key
    }

    pub async fn leave_and_wait(self) -> Result<(), JoinError> {
        let Self {
            lane,
            _discarded_echoes,
            ..
        } = self;
        lane.leave_and_wait().await?;
        _discarded_echoes
            .await
            .map_err(|error| JoinError::Spawn(format!("record echo drain stopped: {error}")))
    }
}

pub struct FamilyReplicaNetwork<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    lane: FamilyRecordLane<B>,
    records: tokio::sync::mpsc::Receiver<Delivery>,
    pending: VecDeque<Delivery>,
    pending_capacity: usize,
    limits: WireLimits,
    #[cfg(test)]
    pub(super) applied_advances: usize,
}

impl<B> FamilyReplicaNetwork<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    pub async fn join(
        transport: &IrohOverlay,
        store: MunimentStore<B, super::FamilyRecordExt>,
        descriptor: &FamilyCheckpointDescriptor,
        topic: [u8; 32],
        pinned_host: VerifyingKey,
        access: FamilyRecordAccess,
        limits: WireLimits,
        record_capacity: usize,
    ) -> Result<Self, String> {
        if record_capacity == 0 || record_capacity > MAX_REPLICA_RECORD_QUEUE {
            return Err(format!(
                "replica record queue capacity must be between 1 and {MAX_REPLICA_RECORD_QUEUE}"
            ));
        }
        let (sender, records) = tokio::sync::mpsc::channel(record_capacity);
        let lane = FamilyRecordLane::listen(
            transport,
            store,
            descriptor.family_session,
            topic,
            pinned_host,
            access,
            limits,
            Listener::Replica(sender),
        )
        .await
        .map_err(|error| error.to_string())?;
        Ok(Self {
            lane,
            records,
            pending: VecDeque::new(),
            pending_capacity: record_capacity,
            limits,
            #[cfg(test)]
            applied_advances: 0,
        })
    }

    pub fn install_checkpoint(
        response: &ResourceResponse,
        descriptor: &FamilyCheckpointDescriptor,
        pinned_host: &VerifyingKey,
        limits: WireLimits,
        execution: cosmograph::Execution,
    ) -> Result<FamilyReplica, String> {
        let checkpoint = verify_checkpoint_resource(response, descriptor, pinned_host, limits)?;
        FamilyReplica::install(checkpoint, &[], execution)
    }

    pub fn apply_ready(&mut self, replica: &mut FamilyReplica) -> Result<usize, String> {
        while self.pending.len() < self.pending_capacity {
            match self.records.try_recv() {
                Ok(record) => self.pending.push_back(record),
                Err(_) => break,
            }
        }
        let mut applied = 0usize;
        loop {
            let Some(Delivery { record, signed_body }) = self.pending.front() else {
                break;
            };
            if record.sequence <= replica.sequence() {
                self.pending.pop_front();
                continue;
            }
            let expected = replica
                .sequence()
                .checked_add(1)
                .ok_or("replica record sequence overflow")?;
            if record.sequence != expected {
                return Err(format!(
                    "received family sequence {}, expected {expected}",
                    record.sequence
                ));
            }
            if let Some(checkpoint) = Checkpoint::decode_advance(signed_body, self.limits)? {
                replica.apply_checkpoint(record.clone(), checkpoint)?;
                #[cfg(test)]
                { self.applied_advances += 1; }
            } else {
                replica.apply(record.clone())?;
            }
            self.pending.pop_front();
            applied += 1;
        }
        Ok(applied)
    }

    pub async fn resync(&self) -> murm_sync::SyncRound {
        self.lane.resync().await
    }

    pub async fn leave_and_wait(self) -> Result<(), JoinError> {
        self.lane.leave_and_wait().await
    }
}
