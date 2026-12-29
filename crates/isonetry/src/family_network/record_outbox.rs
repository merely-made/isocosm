use crate::family::{AcceptedRecord, FamilyHost};

pub const MAX_FAMILY_RECORD_BATCHES: usize = 16;
pub const MAX_FAMILY_RECORD_BATCH_BYTES: usize = 64 * 1_048_576;

#[derive(Debug)]
pub struct FamilyRecordBatch {
    records: Vec<AcceptedRecord>,
    encoded_bytes: usize,
    // Sequence -> (inflated checkpoint bytes, compressed delivery body).
    signed_bodies: std::collections::BTreeMap<u64, (usize, Vec<u8>)>,
}

impl FamilyRecordBatch {
    pub(super) fn delivery(&self, sequence: u64, limits: crate::family::WireLimits) -> Option<&[u8]> {
        let (expanded, body) = self.signed_bodies.get(&sequence)?;
        (*expanded <= limits.max_bytes && body.len() <= limits.max_bytes && super::fits_replica_frame(body))
            .then_some(body.as_slice())
    }

    pub fn records(&self) -> &[AcceptedRecord] {
        &self.records
    }

    pub fn encoded_bytes(&self) -> usize {
        self.encoded_bytes
    }

    pub fn into_records(self) -> Vec<AcceptedRecord> {
        self.records
    }

    pub fn persisted_batches(records: Vec<AcceptedRecord>) -> Result<Vec<Self>, String> {
        Self::split(records, MAX_FAMILY_RECORD_BATCH_BYTES)
    }

    fn split(records: Vec<AcceptedRecord>, most_bytes: usize) -> Result<Vec<Self>, String> {
        let mut batches = Vec::new();
        let mut batch = Vec::new();
        let mut bytes = 0usize;
        for record in records {
            let length = record.encode()?.len();
            if !batch.is_empty() && bytes.saturating_add(length) > most_bytes {
                batches.push(Self::persisted(std::mem::take(&mut batch))?);
                bytes = 0;
            }
            bytes = bytes.saturating_add(length);
            batch.push(record);
        }
        if !batch.is_empty() {
            batches.push(Self::persisted(batch)?);
        }
        Ok(batches)
    }

    pub fn persisted(records: Vec<AcceptedRecord>) -> Result<Self, String> {
        if records.windows(2).any(|pair| pair[1].sequence != pair[0].sequence + 1) {
            return Err("persisted family records are not contiguous".into());
        }
        let mut encoded_bytes = 0usize;
        for record in &records {
            encoded_bytes = encoded_bytes.saturating_add(record.encode()?.len());
        }
        if encoded_bytes > MAX_FAMILY_RECORD_BATCH_BYTES {
            return Err(format!("persisted suffix is {encoded_bytes} bytes; batch limit is {MAX_FAMILY_RECORD_BATCH_BYTES}"));
        }
        Ok(Self { records, encoded_bytes, signed_bodies: Default::default() })
    }
}

pub struct FamilyRecordOutbox {
    sender: tokio::sync::mpsc::Sender<FamilyRecordBatch>,
    max_batch_bytes: std::sync::Arc<usize>,
}

impl FamilyRecordOutbox {
    pub fn channel(
        capacity: usize,
        max_batch_bytes: usize,
    ) -> Result<(Self, tokio::sync::mpsc::Receiver<FamilyRecordBatch>), String> {
        if capacity == 0 || max_batch_bytes == 0 {
            return Err("family record queue capacity and batch limit must be nonzero".into());
        }
        if capacity > MAX_FAMILY_RECORD_BATCHES {
            return Err(format!(
                "family record queue capacity exceeds {MAX_FAMILY_RECORD_BATCHES}"
            ));
        }
        if max_batch_bytes > MAX_FAMILY_RECORD_BATCH_BYTES {
            return Err(format!(
                "family record batch limit exceeds {MAX_FAMILY_RECORD_BATCH_BYTES} bytes"
            ));
        }
        let (sender, receiver) = tokio::sync::mpsc::channel(capacity);
        Ok((
            Self {
                sender,
                max_batch_bytes: std::sync::Arc::new(max_batch_bytes),
            },
            receiver,
        ))
    }

    /// Called when opening the full replica stream, after bootstrap.
    pub fn include_advances(&self, host: &FamilyHost) {
        host.watch_advances(&self.max_batch_bytes);
    }

    pub fn try_forward(&self, host: &FamilyHost) -> Result<usize, String> {
        let mut expected_bytes = host.outbox_bytes();
        if expected_bytes == 0 {
            return Ok(0);
        }
        if expected_bytes > *self.max_batch_bytes {
            return Err(format!(
                "accepted batch is {expected_bytes} bytes; queue limit is {}",
                self.max_batch_bytes
            ));
        }

        let permit = self.sender.try_reserve().map_err(|error| match error {
            tokio::sync::mpsc::error::TrySendError::Full(()) => {
                "family record queue is full".to_string()
            },
            tokio::sync::mpsc::error::TrySendError::Closed(()) => {
                "family record queue is closed".to_string()
            },
        })?;
        let (records, signed_bodies) = host.drain_stream(&self.max_batch_bytes, &mut expected_bytes);
        if records.is_empty() {
            drop(permit);
            return Err("host outbox byte count was nonzero but contained no records".into());
        }
        let count = records.len();
        permit.send(FamilyRecordBatch {
            records,
            encoded_bytes: expected_bytes,
            signed_bodies,
        });
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::HostAdmission;
    use cosmograph::{Command, Execution, Founding, Session};
    use cosmograph_host::world::World;
    use std::collections::BTreeMap;

    fn host() -> FamilyHost {
        let genesis = Founding {
            seed: 21,
            sites: 2,
            population: 4,
            lineages: 2,
            ecology: false,
            ..Default::default()
        }
        .generate()
        .expect("small test genesis");
        let session = Session::new(genesis, Execution::Individuals).expect("test session");
        FamilyHost::new(crate::family::SessionId([0x31; 16]), World::new(session))
            .expect("family host")
    }

    fn update(host: &mut FamilyHost, value: u8) {
        host.accept(|_, _| {
            Ok(HostAdmission {
                value: (),
                commands: Vec::<Command>::new(),
                final_tick: None,
                section_updates: BTreeMap::from([(
                    "fixture-section".to_string(),
                    Some(vec![value]),
                )]),
            })
        })
        .expect("opaque section update");
    }

    fn advance(host: &mut FamilyHost, ticks: u64) {
        host.accept(|session, _| Ok(HostAdmission {
            value: (),
            commands: Vec::new(),
            final_tick: Some(session.sim.state().tick + ticks),
            section_updates: BTreeMap::new(),
        })).unwrap();
    }

    #[test]
    fn long_advance_is_attached_at_its_own_cut_or_omitted_for_size() {
        let (outbox, mut receiver) = FamilyRecordOutbox::channel(1, MAX_FAMILY_RECORD_BATCH_BYTES).unwrap();
        let mut host = host();
        outbox.include_advances(&host);
        advance(&mut host, 1_439);
        advance(&mut host, 1_441);
        let vote = host.checkpoint().unwrap();
        update(&mut host, 7);
        let bare = host.outbox_bytes();
        assert_eq!(outbox.try_forward(&host).unwrap(), 3);
        let batch = receiver.try_recv().unwrap();
        assert_eq!(batch.signed_bodies.len(), 1);
        use crate::family::{Checkpoint, WireLimits};
        let body = batch.delivery(2, WireLimits::default()).unwrap();
        assert_eq!(AcceptedRecord::decode(body).unwrap(), batch.records[1]);
        assert!(batch.delivery(2, WireLimits { max_bytes: body.len() }).is_none());
        let extra = Checkpoint::decode_advance(body, WireLimits::default()).unwrap();
        assert_eq!(extra.unwrap(), vote);
        assert!(Checkpoint::decode_advance(body, WireLimits { max_bytes: body.len() }).is_err());
        let added = body.len() - batch.records[1].encode().unwrap().len();
        assert_eq!(batch.encoded_bytes(), bare + added);
        let mut over_frame = batch;
        over_frame.signed_bodies.get_mut(&2).unwrap().1.resize(1_048_576, 0);
        assert!(over_frame.delivery(2, WireLimits::default()).is_none());
        assert!(Checkpoint::decode_advance(
            br#"{"advance_checkpoint":null}"#, WireLimits::default()
        ).is_err());

        let (small, mut receiver) = FamilyRecordOutbox::channel(1, bare).unwrap();
        small.include_advances(&host);
        advance(&mut host, 1_440);
        assert_eq!(small.try_forward(&host).unwrap(), 1);
        let batch = receiver.try_recv().unwrap();
        assert!(batch.signed_bodies.is_empty());
        assert_eq!(batch.encoded_bytes(), batch.records[0].encode().unwrap().len());
    }

    #[test]
    fn full_transport_queue_does_not_drain_host_records() {
        let (outbox, mut receiver) = FamilyRecordOutbox::channel(1, 4 * 1_048_576).unwrap();
        let mut host = host();
        update(&mut host, 1);
        assert_eq!(outbox.try_forward(&host).unwrap(), 1);
        assert_eq!(host.outbox_bytes(), 0);

        update(&mut host, 2);
        let queued_bytes = host.outbox_bytes();
        assert!(queued_bytes > 0);
        assert!(outbox.try_forward(&host).unwrap_err().contains("full"));
        assert_eq!(host.outbox_bytes(), queued_bytes);

        let first = receiver.try_recv().unwrap();
        assert_eq!(first.records().len(), 1);
        assert_eq!(outbox.try_forward(&host).unwrap(), 1);
        let second = receiver.try_recv().unwrap();
        assert_eq!(second.records().len(), 1);
    }

    #[test]
    fn a_long_saved_history_is_sent_in_contiguous_batches() {
        let mut host = host();
        for value in 0..6 {
            update(&mut host, value);
        }
        let records = host.drain_records();
        let largest = records
            .iter()
            .map(|record| record.encode().unwrap().len())
            .max()
            .unwrap();
        let batches = FamilyRecordBatch::split(records.clone(), largest * 2).unwrap();
        assert!(batches.len() >= 3);
        assert!(batches.iter().all(|batch| batch.encoded_bytes() <= largest * 2));
        let sent: Vec<_> = batches
            .into_iter()
            .flat_map(FamilyRecordBatch::into_records)
            .collect();
        assert_eq!(sent, records);
    }

    #[test]
    fn closed_transport_queue_does_not_drain_host_records() {
        let (outbox, receiver) = FamilyRecordOutbox::channel(1, 4 * 1_048_576).unwrap();
        let mut host = host();
        update(&mut host, 1);
        let queued_bytes = host.outbox_bytes();
        drop(receiver);

        assert_eq!(
            outbox.try_forward(&host).unwrap_err(),
            "family record queue is closed"
        );
        assert_eq!(host.outbox_bytes(), queued_bytes);
    }
}
