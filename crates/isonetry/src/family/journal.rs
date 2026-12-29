use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
};

use cosmograph::Session;
use cosmograph_host::{
    save::{FORMAT_VERSION as WORLD_FORMAT_VERSION, WorldSave},
    world::{BatchCommit, CommitGate, ReplicationSnapshot},
};

use super::{
    AcceptedRecord, DEFAULT_MAX_RECORD_BYTES, FAMILY_FORMAT_VERSION, SessionId, WireLimits,
    ledger::DurableState, section_diff,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FamilyLimits {
    pub max_record_bytes: usize,
    pub max_outbox_bytes: usize,
}

impl Default for FamilyLimits {
    fn default() -> Self {
        Self {
            max_record_bytes: DEFAULT_MAX_RECORD_BYTES,
            max_outbox_bytes: 16 * 1_048_576,
        }
    }
}

struct JournalState {
    sequence: u64,
    head_digest: String,
    outbox: VecDeque<(AcceptedRecord, usize)>,
    outbox_bytes: usize,
    durable: Option<DurableState>,
    frozen: bool,
    #[cfg(feature = "family-net")]
    advances: super::advance::PendingAdvances,
}

pub(super) struct FamilyJournal {
    session: SessionId,
    limits: FamilyLimits,
    state: RefCell<JournalState>,
    accepting_handoff: Cell<bool>,
}

impl FamilyJournal {
    pub(super) fn new_at(
        session: SessionId,
        sequence: u64,
        head_digest: String,
        limits: FamilyLimits,
        durable: Option<DurableState>,
    ) -> Self {
        Self {
            session,
            limits,
            state: RefCell::new(JournalState {
                sequence,
                head_digest,
                outbox: VecDeque::new(),
                outbox_bytes: 0,
                durable,
                frozen: false,
                #[cfg(feature = "family-net")]
                advances: Default::default(),
            }),
            accepting_handoff: Cell::new(false),
        }
    }

    pub(super) fn sequence(&self) -> u64 {
        self.state.borrow().sequence
    }

    pub(super) fn head_digest(&self) -> String {
        self.state.borrow().head_digest.clone()
    }

    pub(super) fn outbox_bytes(&self) -> usize {
        self.state.borrow().outbox_bytes
    }

    pub(super) fn ensure_confirmed(&self) -> Result<(), String> {
        if let Some(durable) = self.state.borrow().durable.as_ref() {
            durable.storage.ensure_confirmed()?;
        }
        Ok(())
    }

    pub(super) fn freeze_for_handoff(&self) {
        self.state.borrow_mut().frozen = true;
    }

    #[cfg(feature = "family-net")]
    pub(super) fn handoff_frozen(&self) -> bool {
        self.state.borrow().frozen
    }

    #[cfg(feature = "family-net")]
    pub(super) fn activate_handoff(&self) -> Result<(), String> {
        self.ensure_confirmed()?;
        self.state.borrow_mut().frozen = false;
        Ok(())
    }

    #[cfg(feature = "family-net")]
    pub(super) fn publish_handoff(
        &self,
        publish: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        self.accepting_handoff.set(true);
        let result = publish();
        self.accepting_handoff.set(false);
        result
    }

    #[cfg(test)]
    pub(super) fn fail_confirmation_once(&self) {
        self.state
            .borrow_mut()
            .durable
            .as_mut()
            .unwrap()
            .storage
            .fail_confirmation_once();
    }

    pub(super) fn record(&self, sequence: u64) -> Option<AcceptedRecord> {
        self.state
            .borrow()
            .outbox
            .iter()
            .find(|(record, _)| record.sequence == sequence)
            .map(|(record, _)| record.clone())
    }

    pub(super) fn drain_records(&self) -> Vec<AcceptedRecord> {
        let mut state = self.state.borrow_mut();
        #[cfg(feature = "family-net")]
        state.advances.clear();
        let drained = std::mem::take(&mut state.outbox);
        state.outbox_bytes = 0;
        drained.into_iter().map(|(record, _)| record).collect()
    }

    #[cfg(feature = "family-net")]
    pub(super) fn advances(&self) -> std::cell::RefMut<'_, super::advance::PendingAdvances> {
        std::cell::RefMut::map(self.state.borrow_mut(), |state| &mut state.advances)
    }

    pub(super) fn attach_durable(&self, durable: DurableState) -> Result<(), String> {
        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| "family journal is already publishing")?;
        let last = durable.snapshot.records.last();
        let sequence = last.map_or(durable.snapshot.checkpoint.sequence, |record| {
            record.sequence
        });
        let checkpoint = &durable.snapshot.checkpoint;
        let digest = match last {
            Some(record) => &record.digest,
            None if checkpoint.sequence == 0 => &checkpoint.digest,
            None => &checkpoint.parent_digest,
        };
        if sequence != state.sequence || digest != &state.head_digest {
            return Err("family ledger does not match the resumed journal head".into());
        }
        if state.durable.is_some() {
            return Err("family journal already has a durable ledger".into());
        }
        state.durable = Some(durable);
        Ok(())
    }

    pub(super) fn persisted_suffix_after(
        &self,
        sequence: u64,
    ) -> Result<Vec<AcceptedRecord>, String> {
        self.state
            .borrow()
            .durable
            .as_ref()
            .ok_or("family host has no file ledger")?
            .suffix_after(sequence)
    }
}

impl CommitGate for FamilyJournal {
    fn before_batch(&self, batch: BatchCommit<'_>) -> Result<(), String> {
        self.publish(batch.before, batch.before_sections, batch.before_revision,
            batch.candidate, batch.sections, batch.revision, Some(batch.cut.state_hash))
    }

    fn before_publish(
        &self,
        before: &Session,
        before_sections: &std::collections::BTreeMap<String, Vec<u8>>,
        before_revision: u64,
        candidate: &Session,
        candidate_sections: &std::collections::BTreeMap<String, Vec<u8>>,
        candidate_revision: u64,
    ) -> Result<(), String> {
        self.publish(before, before_sections, before_revision, candidate, candidate_sections,
            candidate_revision, None)
    }
}

impl FamilyJournal {
    fn publish(
        &self,
        before: &Session,
        before_sections: &std::collections::BTreeMap<String, Vec<u8>>,
        before_revision: u64,
        candidate: &Session,
        candidate_sections: &std::collections::BTreeMap<String, Vec<u8>>,
        candidate_revision: u64,
        batch_hash: Option<u64>,
    ) -> Result<(), String> {
        self.ensure_confirmed()?;
        if self.state.borrow().frozen {
            return Err("this sequencer froze at a signed handoff".into());
        }
        let section = super::handoff::LEASE_SECTION;
        let handoff = before_sections.get(section) != candidate_sections.get(section);
        if handoff && !self.accepting_handoff.get() {
            return Err("the sequencer lease requires the signed handoff path".into());
        }
        let expected_revision = before_revision
            .checked_add(1)
            .ok_or("world revision overflow")?;
        if candidate_revision != expected_revision {
            return Err("family commit revision is not contiguous".into());
        }
        if candidate.branch != before.branch || candidate.sim.genesis() != before.sim.genesis() {
            return Err("family commit changes the native branch or genesis".into());
        }
        if !candidate.entries.starts_with(&before.entries) {
            return Err("family commit replaces or truncates native history".into());
        }

        let suffix = &candidate.entries[before.entries.len()..];
        let final_tick = candidate.sim.state().tick;
        let native_hash = if let Some(hash) = batch_hash {
            hash
        } else if std::ptr::eq(before, candidate) {
            before.sim.state_hash()
        } else {
            let replayed = replay_suffix(before, suffix, final_tick)?;
            if !replayed.same_authority(candidate) {
                return Err("family commit native suffix does not reproduce its candidate".into());
            }
            candidate.sim.state_hash()
        };
        if suffix.is_empty() && final_tick == before.sim.state().tick && before_sections == candidate_sections {
            return Err("empty family commit".into());
        }

        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| "family journal is already publishing")?;
        let sequence = state.sequence.checked_add(1).ok_or("sequence overflow")?;
        let (session, head, anchor) = (self.session, state.head_digest.clone(), state.sequence);
        if let Some(durable) = state
            .durable
            .as_mut()
            .filter(|durable| durable.checkpoint_due())
        {
            let snapshot = ReplicationSnapshot {
                save: WorldSave {
                    format: WORLD_FORMAT_VERSION,
                    native: before.save(),
                    sections: before_sections.clone(),
                },
                revision: before_revision,
            };
            durable.compact(super::checkpoint(session, anchor, head, snapshot).seal())?;
        }
        let (section_updates, section_changes) =
            section_diff(before_sections, candidate_sections);
        let record = AcceptedRecord {
            format: FAMILY_FORMAT_VERSION,
            session: self.session,
            sequence,
            parent_digest: state.head_digest.clone(),
            native_cut: candidate.entries.len(),
            final_tick,
            native_hash,
            section_updates,
            section_changes,
            section_digest: cosmograph::digest(candidate_sections),
            revision: candidate_revision,
            native_suffix: suffix.to_vec(),
            digest: String::new(),
        }
        .seal();
        let encoded_len = record
            .encode_with_limits(WireLimits {
                max_bytes: self.limits.max_record_bytes,
            })
            .map_err(|_| "That change is too large to save in this campaign.")?
            .len();
        let next_outbox_bytes = state
            .outbox_bytes
            .checked_add(encoded_len)
            .ok_or("family outbox size overflow")?;
        if state.durable.is_none() && next_outbox_bytes > self.limits.max_outbox_bytes {
            return Err("family accepted-record outbox is full".into());
        }

        if let Some(durable) = state.durable.as_mut() {
            durable.append(&record)?;
        }

        #[cfg(feature = "family-net")]
        state.advances.capture(&record, before, candidate, candidate_sections, encoded_len);
        state.outbox.push_back((record.clone(), encoded_len));
        state.outbox_bytes = next_outbox_bytes;
        while state.outbox_bytes > self.limits.max_outbox_bytes && state.outbox.len() > 1 {
            let Some((_, length)) = state.outbox.pop_front() else {
                break;
            };
            state.outbox_bytes -= length;
        }
        state.sequence = sequence;
        state.head_digest = record.digest;
        if handoff {
            state.frozen = true;
        }
        Ok(())
    }
}

fn replay_suffix(
    before: &Session,
    suffix: &[cosmograph::history::Entry],
    final_tick: u64,
) -> Result<Session, String> {
    let mut replayed = before.clone();
    for expected in suffix {
        let ticks = expected
            .tick
            .checked_sub(replayed.sim.state().tick)
            .ok_or("native suffix entry moves time backwards")?;
        if ticks > 0 {
            replayed.replay_interval(ticks)?;
        }
        replayed.command(expected.command.clone())?;
        if replayed.entries.last() != Some(expected) {
            return Err("native suffix entry differs from replay".into());
        }
    }
    let ticks = final_tick
        .checked_sub(replayed.sim.state().tick)
        .ok_or("native suffix final tick moves backwards")?;
    if ticks > 0 {
        replayed.replay_interval(ticks)?;
    }
    Ok(replayed)
}
