//! A signed host can supply the result of a long advance. The accepted
//! record, not its optional transport attachment, still names the next head.
use super::*;
use cosmograph::rules::{Rung, Span};

pub(super) fn long_advance(before: &Session, end: u64) -> bool {
    let unit = before.sim.genesis().rules.tick_microseconds();
    Span::new(1, Rung::Day).ticks(unit).is_ok_and(|day| {
        end.checked_sub(before.sim.state().tick)
            .is_some_and(|span| span > 0 && span >= day)
    })
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Compressed {
    zlib: Packed,
}

#[derive(Serialize)]
struct Delivery<'a> {
    #[serde(flatten)]
    record: &'a AcceptedRecord,
    advance_checkpoint: Compressed,
}

#[derive(Deserialize)]
struct Attachment {
    #[serde(default, deserialize_with = "present")]
    advance_checkpoint: Option<Compressed>,
}

// Missing selects replay. An explicitly null or corrupt attachment is not missing.
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Compressed>, D::Error> {
    Compressed::deserialize(d).map(Some)
}

impl Checkpoint {
    /// Transport body, before signing. Keep the durable record and its digest unchanged.
    pub fn encode_advance(&self, record: &AcceptedRecord, limits: WireLimits) -> Result<Vec<u8>, String> {
        self.prepare_advance(record, limits).map(|(_, bytes)| bytes)
    }

    fn prepare_advance(
        &self,
        record: &AcceptedRecord,
        limits: WireLimits,
    ) -> Result<(usize, Vec<u8>), String> {
        use std::io::Write;
        let raw = self.encode_with_limits(limits)?;
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&raw).map_err(|e| e.to_string())?;
        let zlib = Packed(encoder.finish().map_err(|e| e.to_string())?);
        let body = encode_bounded(
            &Delivery {
                record,
                advance_checkpoint: Compressed { zlib },
            },
            limits,
        )?;
        Ok((raw.len(), body))
    }

    /// Read only after authenticating the entire operation. Limit both the
    /// transport body and the inflated checkpoint, then bind on application.
    pub fn decode_advance(bytes: &[u8], limits: WireLimits) -> Result<Option<Self>, String> {
        use std::io::Read;
        let extra: Attachment = decode_bounded(bytes, limits)?;
        let Some(image) = extra.advance_checkpoint else {
            return Ok(None);
        };
        let mut decoder = flate2::bufread::ZlibDecoder::new(image.zlib.0.as_slice());
        let mut raw = Vec::new();
        (&mut decoder)
            .take((limits.max_bytes as u64).saturating_add(1))
            .read_to_end(&mut raw)
            .map_err(|e| e.to_string())?;
        if !decoder.get_ref().is_empty() || raw.len() > limits.max_bytes {
            return Err("advance checkpoint exceeds its bounds or has trailing bytes".into());
        }
        Self::decode_with_limits(&raw, limits).map(Some)
    }
}

impl FamilyReplica {
    /// Accept a result from an authenticated full-replica channel. As with
    /// install(), digests bind contents; the caller verifies host identity.
    /// The record must extend this exact replica by one revision.
    pub fn apply_checkpoint(&mut self, record: AcceptedRecord, result: Checkpoint) -> Result<(), String> {
        let before = self.predecessor(&record)?;
        let execution = self
            .read(|session, _| long_advance(session, record.final_tick).then_some(session.sim.mode()))?
            .ok_or("a short record must replay")?;
        result.validate()?;
        if result.session != record.session
            || result.sequence != record.sequence
            || result.parent_digest != record.digest
            || result.revision != record.revision
            || result.native_cut != record.native_cut
            || result.final_tick != record.final_tick
            || result.native_hash != record.native_hash
            || result.section_digest != record.section_digest
        {
            return Err("advance checkpoint does not name the accepted result".into());
        }

        let prior = &before.save.native;
        let next = &result.world.native;
        if next.snapshot.is_none()
            || next.genesis_digest != prior.genesis_digest
            || next.branch != prior.branch
            || next.life_history != prior.life_history
            || !next.entries.starts_with(&prior.entries)
            || next.entries[prior.entries.len()..] != record.native_suffix
            || !next.checkpoints.starts_with(&prior.checkpoints)
        {
            return Err("advance checkpoint changes the native history".into());
        }
        let mut tick = prior.tick;
        for entry in &record.native_suffix {
            if entry.tick < tick || entry.tick > record.final_tick {
                return Err("accepted record has out-of-order operations".into());
            }
            tick = entry.tick;
        }
        let mut sections = before.save.sections;
        for (key, update) in wire::resolved_updates(&record, &sections, DEFAULT_MAX_WIRE_BYTES)? {
            match update {
                Some(bytes) => {
                    sections.insert(key, bytes);
                },
                None => {
                    sections.remove(&key);
                },
            }
        }
        if sections != result.world.sections {
            return Err("advance checkpoint differs from accepted section changes".into());
        }

        // Restore off to the side. A bad seal, account or state witness must
        // leave both the preceding world and its cursor intact.
        self.world = World::resume_replica(
            ReplicationSnapshot {
                save: result.world,
                revision: record.revision,
            },
            execution,
        )?;
        self.accept_head(record);
        Ok(())
    }
}

#[cfg(feature = "family-net")]
pub(super) use stream::PendingAdvances;

#[cfg(feature = "family-net")]
mod stream {
    use super::*;
    use std::sync::{Arc, Weak};

    /// Only a live replica outbox asks for images. Capture at the accepted
    /// cut: another change may already be queued when the outbox drains.
    /// The file ledger and the mandatory record budget never carry these.
    #[derive(Default)]
    pub(in crate::family) struct PendingAdvances {
        budget: Weak<usize>,
        bodies: BTreeMap<u64, (usize, usize, Vec<u8>)>,
        held: usize,
    }

    impl PendingAdvances {
        pub(in crate::family) fn clear(&mut self) {
            self.bodies.clear();
            self.held = 0;
        }

        pub(in crate::family) fn capture(
            &mut self,
            record: &AcceptedRecord,
            before: &Session,
            candidate: &Session,
            sections: &BTreeMap<String, Vec<u8>>,
            bare_size: usize,
        ) {
            let Some(limit) = self.budget.upgrade() else {
                return;
            };
            if !long_advance(before, record.final_tick) || self.held.saturating_add(bare_size) >= *limit {
                return;
            }
            let snapshot = ReplicationSnapshot {
                save: WorldSave {
                    format: cosmograph_host::save::FORMAT_VERSION,
                    native: candidate.save(),
                    sections: sections.clone(),
                },
                revision: record.revision,
            };
            let image = checkpoint(record.session, record.sequence, record.digest.clone(), snapshot).seal();
            let Ok((expanded, bytes)) = image.prepare_advance(record, WireLimits::default()) else {
                return;
            };
            if bytes.len() <= limit.saturating_sub(self.held) {
                self.held += bytes.len();
                self.bodies.insert(record.sequence, (bare_size, expanded, bytes));
            }
        }
    }

    impl FamilyHost {
        pub(crate) fn watch_advances(&self, budget: &Arc<usize>) {
            let mut pending = self.journal.advances();
            pending.clear();
            pending.budget = Arc::downgrade(budget);
        }

        pub(crate) fn drain_stream(
            &self,
            budget: &Arc<usize>,
            bytes: &mut usize,
        ) -> (Vec<AcceptedRecord>, BTreeMap<u64, (usize, Vec<u8>)>) {
            let mut bodies = BTreeMap::new();
            let mut pending = self.journal.advances();
            if pending.budget.ptr_eq(&Arc::downgrade(budget)) {
                for (sequence, (bare, expanded, body)) in std::mem::take(&mut pending.bodies) {
                    let extra = body.len().saturating_sub(bare);
                    if extra <= budget.saturating_sub(*bytes) {
                        *bytes += extra;
                        bodies.insert(sequence, (expanded, body));
                    }
                }
            }
            drop(pending);
            (self.drain_records(), bodies)
        }
    }
}
