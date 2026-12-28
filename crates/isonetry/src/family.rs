use std::collections::BTreeMap;
use std::rc::Rc;

use cosmograph::{Command, Execution, Session, history::Entry};
use cosmograph_host::{
    save::WorldSave,
    world::{Cut, ReplicationSnapshot, World},
};
use serde::{Deserialize, Serialize};

type Digest = String;

mod journal;
use journal::FamilyJournal;
pub use journal::FamilyLimits;
mod ledger;
use ledger::DurableState;
pub use ledger::{DEFAULT_MAX_LEDGER_BYTES, FamilyLedgerLimits, HISTORY_ENDING, LOCK_ENDING};
mod carry;
pub use carry::{ChainPoint, KeptPlay, found_from, go_on_from, session_of, world_from};
mod durable;
mod handoff;
mod wire;
pub use wire::{Packed, Piece, SectionChange};
use wire::{checkpoint_digest, record_digest, section_diff};

pub const FAMILY_FORMAT_VERSION: u16 = 1;

pub const DEFAULT_MAX_WIRE_BYTES: usize = 64 * 1_048_576;
pub const DEFAULT_MAX_RECORD_BYTES: usize = 32 * 1_048_576;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireLimits {
    pub max_bytes: usize,
}

impl Default for WireLimits {
    fn default() -> Self {
        Self {
            max_bytes: DEFAULT_MAX_WIRE_BYTES,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub [u8; 16]);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub format: u16,
    pub session: SessionId,
    pub sequence: u64,
    pub parent_digest: Digest,
    pub native_cut: usize,
    pub native_hash: u64,
    pub final_tick: u64,
    pub section_digest: Digest,
    pub revision: u64,
    #[serde(with = "wire::packed_world")]
    pub world: WorldSave,
    pub digest: Digest,
}

impl Checkpoint {
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        self.encode_with_limits(WireLimits::default())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        Self::decode_with_limits(bytes, WireLimits::default())
    }

    pub fn encode_with_limits(&self, limits: WireLimits) -> Result<Vec<u8>, String> {
        encode_bounded(self, limits)
    }

    pub fn decode_with_limits(bytes: &[u8], limits: WireLimits) -> Result<Self, String> {
        decode_bounded(bytes, limits)
    }

    fn seal(mut self) -> Self {
        self.digest = checkpoint_digest(&self);
        self
    }

    fn authentic(&self) -> bool {
        !self.digest.is_empty() && self.digest == checkpoint_digest(self)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.format != FAMILY_FORMAT_VERSION {
            return Err("unsupported family checkpoint format".into());
        }
        if !self.authentic() {
            return Err("checkpoint digest mismatch".into());
        }
        verify_checkpoint(self)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedRecord {
    pub format: u16,
    pub session: SessionId,
    pub sequence: u64,
    pub parent_digest: Digest,
    pub native_cut: usize,
    pub final_tick: u64,
    pub native_hash: u64,
    #[serde(with = "wire::packed_updates")]
    pub section_updates: BTreeMap<String, Option<Vec<u8>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub section_changes: BTreeMap<String, SectionChange>,
    pub section_digest: Digest,
    pub revision: u64,
    pub native_suffix: Vec<Entry>,
    pub digest: Digest,
}

impl AcceptedRecord {
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        self.encode_with_limits(WireLimits::default())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        Self::decode_with_limits(bytes, WireLimits::default())
    }

    pub fn encode_with_limits(&self, limits: WireLimits) -> Result<Vec<u8>, String> {
        encode_bounded(self, limits)
    }

    pub fn decode_with_limits(bytes: &[u8], limits: WireLimits) -> Result<Self, String> {
        decode_bounded(bytes, limits)
    }

    pub(crate) fn seal(mut self) -> Self {
        self.digest = record_digest(&self);
        self
    }

    pub(crate) fn authentic(&self) -> bool {
        !self.digest.is_empty() && self.digest == record_digest(self)
    }
}

fn encode_bounded(value: &impl Serialize, limits: WireLimits) -> Result<Vec<u8>, String> {
    let bytes = serde_json::to_vec(value).map_err(|why| why.to_string())?;
    if bytes.len() > limits.max_bytes {
        return Err("family record exceeds configured wire limit".into());
    }
    Ok(bytes)
}

fn decode_bounded<T: for<'de> Deserialize<'de>>(
    bytes: &[u8],
    limits: WireLimits,
) -> Result<T, String> {
    if bytes.len() > limits.max_bytes {
        return Err("family record exceeds configured wire limit".into());
    }
    serde_json::from_slice(bytes).map_err(|why| why.to_string())
}

pub struct HostAdmission<T> {
    pub value: T,
    pub commands: Vec<Command>,
    pub final_tick: Option<u64>,
    pub section_updates: BTreeMap<String, Option<Vec<u8>>>,
}

pub struct FamilyHost {
    session: SessionId,
    world: World,
    journal: Rc<FamilyJournal>,
}

impl FamilyHost {
    pub fn new(session: SessionId, world: World) -> Result<Self, String> {
        Self::new_with_limits(session, world, FamilyLimits::default())
    }

    pub fn new_with_limits(
        session: SessionId,
        world: World,
        limits: FamilyLimits,
    ) -> Result<Self, String> {
        let world = world.into_exclusive()?;
        let snapshot = world.replication_snapshot()?;
        let checkpoint = checkpoint(session, 0, String::new(), snapshot).seal();
        Self::attach_journal(session, world, 0, checkpoint.digest, limits, None)
    }

    fn attach_journal(
        session: SessionId,
        world: World,
        sequence: u64,
        head_digest: Digest,
        limits: FamilyLimits,
        durable: Option<DurableState>,
    ) -> Result<Self, String> {
        let world = world.into_exclusive()?;
        let frozen = world.section(handoff::LEASE_SECTION)?.is_some();
        let journal = Rc::new(FamilyJournal::new_at(
            session,
            sequence,
            head_digest,
            limits,
            durable,
        ));
        if frozen { journal.freeze_for_handoff(); }
        world.install_commit_gate(journal.clone())?;
        Ok(Self {
            session,
            world,
            journal,
        })
    }

    pub fn resume(
        checkpoint: Checkpoint,
        suffix: &[AcceptedRecord],
        execution: Execution,
        limits: FamilyLimits,
    ) -> Result<Self, String> {
        let replica = FamilyReplica::install(checkpoint, suffix, execution)?;
        let FamilyReplica {
            session,
            world,
            sequence,
            head_digest,
            ..
        } = replica;
        Self::attach_journal(session, world, sequence, head_digest, limits, None)
    }

    pub fn session(&self) -> SessionId {
        self.session
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn read<T>(
        &self,
        read: impl FnOnce(&Session, &BTreeMap<String, Vec<u8>>) -> T,
    ) -> Result<T, String> {
        self.world.read_sections(read)
    }

    pub fn revision(&self) -> Result<u64, String> {
        self.world.revision()
    }

    pub fn sequence(&self) -> u64 {
        self.journal.sequence()
    }

    pub fn outbox_bytes(&self) -> usize {
        self.journal.outbox_bytes()
    }

    pub fn ensure_confirmed(&self) -> Result<(), String> {
        self.journal.ensure_confirmed()
    }

    pub fn drain_records(&self) -> Vec<AcceptedRecord> {
        self.journal.drain_records()
    }

    pub fn persisted_suffix_after(&self, sequence: u64) -> Result<Vec<AcceptedRecord>, String> {
        self.journal.persisted_suffix_after(sequence)
    }

    pub fn checkpoint(&mut self) -> Result<Checkpoint, String> {
        self.ensure_confirmed()?;
        let snapshot = self.world.replication_snapshot()?;
        let sequence = self.journal.sequence();
        let parent_digest = if sequence == 0 {
            String::new()
        } else {
            self.journal.head_digest()
        };
        let checkpoint = checkpoint(self.session, sequence, parent_digest, snapshot).seal();
        Ok(checkpoint)
    }

    pub fn accept<T>(
        &mut self,
        admit: impl FnOnce(&Session, &BTreeMap<String, Vec<u8>>) -> Result<HostAdmission<T>, String>,
    ) -> Result<(T, Vec<String>, Option<AcceptedRecord>), String> {
        self.ensure_confirmed()?;
        let before = self.world.replication_snapshot()?;
        let before_cut = cut(&before.save);
        let previous_sequence = self.journal.sequence();
        let (value, outcomes) = self
            .world
            .product_sections(before_cut, |session, sections| {
                let plan = admit(session, sections)?;
                let mut outcomes = Vec::with_capacity(plan.commands.len());
                for command in plan.commands {
                    outcomes.push(session.command(command)?);
                }
                if let Some(tick) = plan.final_tick {
                    let ticks = tick
                        .checked_sub(session.sim.state().tick)
                        .ok_or("host admission moves time backwards")?;
                    if ticks > 0 {
                        session.replay_interval(ticks)?;
                    }
                }
                let mut updated = sections.clone();
                for (key, bytes) in plan.section_updates {
                    match bytes {
                        Some(bytes) => {
                            updated.insert(key, bytes);
                        },
                        None => {
                            updated.remove(&key);
                        },
                    }
                }
                Ok(((plan.value, outcomes), updated))
            })?;
        let after = self.world.replication_snapshot()?;
        if after.save.native == before.save.native && after.save.sections == before.save.sections {
            return Ok((value, outcomes, None));
        }
        let sequence = self.journal.sequence();
        if sequence
            != previous_sequence
                .checked_add(1)
                .ok_or("sequence overflow")?
        {
            return Err("world commit was not journaled".into());
        }
        let record = self
            .journal
            .record(sequence)
            .ok_or("accepted record left the bounded outbox during admission")?;
        Ok((value, outcomes, Some(record)))
    }
}

pub struct FamilyReplica {
    session: SessionId,
    world: World,
    sequence: u64,
    head_digest: Digest,
    #[cfg(feature = "family-net")]
    last_parent_digest: Option<Digest>,
}

impl FamilyReplica {
    pub fn install(
        checkpoint: Checkpoint,
        suffix: &[AcceptedRecord],
        execution: Execution,
    ) -> Result<Self, String> {
        checkpoint.validate()?;
        let head_digest = if checkpoint.sequence == 0 {
            checkpoint.digest.clone()
        } else {
            checkpoint.parent_digest.clone()
        };
        let world = World::resume_replica(
            ReplicationSnapshot {
                save: checkpoint.world.clone(),
                revision: checkpoint.revision,
            },
            execution,
        )?;
        let mut replica = Self {
            session: checkpoint.session,
            world,
            sequence: checkpoint.sequence,
            head_digest,
            #[cfg(feature = "family-net")]
            last_parent_digest: None,
        };
        for record in suffix {
            replica.apply(record.clone())?;
        }
        Ok(replica)
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    #[cfg(feature = "family-net")]
    pub(crate) fn session(&self) -> SessionId {
        self.session
    }

    pub fn read<T>(
        &self,
        read: impl FnOnce(&Session, &BTreeMap<String, Vec<u8>>) -> T,
    ) -> Result<T, String> {
        self.world.read_sections(read)
    }

    pub fn snapshot(&self) -> Result<ReplicationSnapshot, String> {
        self.world.replication_snapshot()
    }

    pub fn apply(&mut self, record: AcceptedRecord) -> Result<(), String> {
        if record.format != FAMILY_FORMAT_VERSION {
            return Err("unsupported family record format".into());
        }
        if !record.authentic() {
            return Err("accepted record digest mismatch".into());
        }
        if record.session != self.session {
            return Err("record belongs to another session".into());
        }
        let next_sequence = self.sequence.checked_add(1).ok_or("sequence overflow")?;
        if record.sequence != next_sequence {
            return Err(if record.sequence <= self.sequence {
                "duplicate or stale record".into()
            } else {
                "accepted record gap or reordering".into()
            });
        }
        if record.parent_digest != self.head_digest {
            return Err("accepted record parent digest mismatch".into());
        }
        let before = self.world.replication_snapshot()?;
        let expected_cut = before.save.native.entries.len();
        if record.native_cut
            != expected_cut
                .checked_add(record.native_suffix.len())
                .ok_or("native cut overflow")?
        {
            return Err("accepted record native cut mismatch".into());
        }
        if record.revision
            != before
                .revision
                .checked_add(1)
                .ok_or("world revision overflow")?
        {
            return Err("accepted record revision is not contiguous".into());
        }
        let verify = |native: &Session, sections: &BTreeMap<String, Vec<u8>>, revision| {
            if native.entries.len() != record.native_cut
                || native.sim.state().tick != record.final_tick
                || native.sim.state_hash() != record.native_hash
                || cosmograph::digest(sections) != record.section_digest
                || revision != record.revision
            {
                return Err("accepted record postcondition mismatch".into());
            }
            Ok(())
        };
        let section_updates = wire::resolved_updates(
            &record,
            &before.save.sections,
            DEFAULT_MAX_WIRE_BYTES,
        )?;
        self.world.apply_replica_record(
            before.revision,
            expected_cut,
            &record.native_suffix,
            record.final_tick,
            &section_updates,
            verify,
        )?;
        self.sequence = next_sequence;
        #[cfg(feature = "family-net")]
        {
            self.last_parent_digest = Some(record.parent_digest);
        }
        self.head_digest = record.digest;
        Ok(())
    }
}

fn checkpoint(
    session: SessionId,
    sequence: u64,
    parent_digest: Digest,
    snapshot: ReplicationSnapshot,
) -> Checkpoint {
    Checkpoint {
        format: FAMILY_FORMAT_VERSION,
        session,
        sequence,
        parent_digest,
        native_cut: snapshot.save.native.entries.len(),
        native_hash: snapshot.save.native.state_hash,
        final_tick: snapshot.save.native.tick,
        section_digest: cosmograph::digest(&snapshot.save.sections),
        revision: snapshot.revision,
        world: snapshot.save,
        digest: String::new(),
    }
}

fn verify_checkpoint(checkpoint: &Checkpoint) -> Result<(), String> {
    if checkpoint.format != FAMILY_FORMAT_VERSION {
        return Err("unsupported family checkpoint format".into());
    }
    if (checkpoint.sequence == 0 && !checkpoint.parent_digest.is_empty())
        || (checkpoint.sequence > 0 && checkpoint.parent_digest.is_empty())
    {
        return Err("checkpoint chain anchor is invalid".into());
    }
    if checkpoint.world.native.entries.len() != checkpoint.native_cut
        || checkpoint.world.native.state_hash != checkpoint.native_hash
        || checkpoint.world.native.tick != checkpoint.final_tick
        || cosmograph::digest(&checkpoint.world.sections) != checkpoint.section_digest
    {
        return Err("checkpoint contents do not match their declared cut".into());
    }
    Ok(())
}

fn cut(save: &WorldSave) -> Cut {
    Cut {
        tick: save.native.tick,
        entries: save.native.entries.len(),
        state_hash: save.native.state_hash,
    }
}

#[cfg(test)]
#[path = "family/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "family/durable_tests.rs"]
mod durable_tests;

#[cfg(test)]
#[path = "family/carry_tests.rs"]
mod carry_tests;

#[cfg(test)]
#[path = "family/size_tests.rs"]
mod size_tests;
