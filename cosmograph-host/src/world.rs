use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use cosmograph::{Command, Execution, Session, attention::WindowId};
use cosmograph::history::Saved as NativeSaved;
use cosmograph_overlay::{ParticipantHandle, PlayerAttention};
use crate::{binding::Binding, native_attention, save::{WorldSave, FORMAT_VERSION}};

mod replication;
pub use replication::ReplicationSnapshot;
mod recorded;
pub use recorded::Recorded;
mod commit_gate;
pub use commit_gate::{BatchCommit, CommandBatch, CommitGate};
#[cfg(test)]
mod authority_tests;
#[cfg(test)]
mod revision_tests;

#[derive(Clone)]
struct OpenWorld {
    pending_sections: BTreeMap<String, Encoder>,
    session: Arc<Session>,
    sections: BTreeMap<String, Vec<u8>>,
    revision: u64,
    native_revision: NativeRevision,
    commit_gate: Option<Rc<dyn CommitGate>>,
    native_cut: Cell<Option<Cut>>,
}

type Encoder = Rc<dyn Fn() -> Result<Vec<u8>,String>>;

impl OpenWorld {
    fn encoded(&self) -> Result<BTreeMap<String,Vec<u8>>,String> {
        let mut out=self.sections.clone();
        for (mode,encode) in &self.pending_sections { out.insert(mode.clone(),encode()?); }
        Ok(out)
    }
    fn materialize(&mut self) -> Result<(),String> {
        if !self.pending_sections.is_empty() {
            self.sections=self.encoded()?;
            self.pending_sections.clear();
        }
        Ok(())
    }
}

pub struct World(Rc<RefCell<OpenWorld>>);

#[derive(Clone, Debug)]
pub struct NativeRevision {
    owner: Rc<()>,
    sequence: u64,
}

impl NativeRevision {
    pub fn sequence(&self) -> u64 { self.sequence }

    pub fn same_source(&self, other: &Self) -> bool { Rc::ptr_eq(&self.owner, &other.owner) }

    fn next(&self) -> Result<Self, String> {
        Ok(Self { owner: self.owner.clone(),
            sequence: self.sequence.checked_add(1).ok_or("native revision overflow")? })
    }
}

impl PartialEq for NativeRevision {
    fn eq(&self, other: &Self) -> bool {
        self.sequence == other.sequence && self.same_source(other)
    }
}
impl Eq for NativeRevision {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut { pub tick: u64, pub entries: usize, pub state_hash: u64 }

fn cut(session: &Session) -> Cut {
    Cut { tick: session.sim.state().tick, entries: session.entries.len(), state_hash: session.sim.state_hash() }
}

impl OpenWorld {
    fn cut(&self) -> Cut {
        if let Some(cut) = self.native_cut.get() { return cut; }
        let cut = cut(&self.session);
        self.native_cut.set(Some(cut));
        cut
    }
}

enum SectionEdit {
    CommandBatch,
    Recorded(Cut),
    Product(Cut),
}

impl World {
    pub fn new(session: Session) -> Self {
        Self::with_sections(session, BTreeMap::new())
    }
    pub fn with_sections(session: Session, sections: BTreeMap<String, Vec<u8>>) -> Self {
        Self(Rc::new(RefCell::new(OpenWorld {
            session: Arc::new(session),
            sections,
            pending_sections: BTreeMap::new(),
            revision: 0,
            native_revision: NativeRevision { owner: Rc::new(()), sequence: 0 },
            commit_gate: None,
            native_cut: Cell::new(None),
        })))
    }
    pub fn share(&self) -> Self { Self(self.0.clone()) }
    pub fn into_exclusive(self) -> Result<Self, String> {
        if Rc::strong_count(&self.0) != 1 { return Err("world has shared owners".into()); }
        Ok(self)
    }
    pub fn install_commit_gate(&self, gate: Rc<dyn CommitGate>) -> Result<(), String> {
        let mut world = self.0.try_borrow_mut().map_err(|_| "world is being read")?;
        if world.commit_gate.is_some() {
            return Err("world already has a commit gate".into());
        }
        world.materialize()?;
        world.commit_gate = Some(gate);
        Ok(())
    }
    pub fn into_parts(self) -> Result<(Session, BTreeMap<String, Vec<u8>>), String> {
        let mut world = Rc::try_unwrap(self.0).map_err(|_|"world has shared owners")?.into_inner();
        world.materialize()?;
        Ok((Arc::unwrap_or_clone(world.session), world.sections))
    }
    pub fn resume(saved: WorldSave, execution: Execution) -> Result<Self, String> {
        if saved.format != FORMAT_VERSION { return Err("unknown mode-host save format".into()); }
        let session = Session::load(saved.native, execution)?;
        Ok(Self::with_sections(session, saved.sections))
    }
    pub fn import(saved: impl crate::save::ImportSave, execution: Execution) -> Result<Self, String> {
        Self::resume(saved.into_world_save()?, execution)
    }
    pub fn resume_native(saved: NativeSaved, execution: Execution) -> Result<Self, String> {
        Ok(Self::new(Session::load(saved, execution)?))
    }
    pub fn save(&self) -> Result<WorldSave, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        Ok(WorldSave { format: FORMAT_VERSION, native: world.session.save(), sections: world.encoded()? })
    }
    pub fn read<T>(&self, read: impl FnOnce(&Session) -> T) -> Result<T, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        Ok(read(&world.session))
    }
    pub fn read_sections<T>(&self, read: impl FnOnce(&Session, &BTreeMap<String, Vec<u8>>) -> T)
        -> Result<T, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        if world.pending_sections.is_empty() {
            Ok(read(&world.session, &world.sections))
        } else {
            Ok(read(&world.session, &world.encoded()?))
        }
    }
    pub fn command(&self, command: Command) -> Result<String, String> {
        self.transaction(None, |session| session.command(command))
    }
    pub fn advance(&self, ticks: u64) -> Result<(), String> {
        self.transaction(None, |session| session.advance(ticks).map(|_| ()))
    }
    pub fn cut(&self) -> Result<Cut, String> {
        Ok(self.0.try_borrow().map_err(|_| "world is being advanced")?.cut())
    }
    pub fn session(&self) -> Result<std::cell::Ref<'_, Session>, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        Ok(std::cell::Ref::map(world, |open| open.session.as_ref()))
    }
    pub fn session_snapshot(&self) -> Result<Arc<Session>, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        Ok(Arc::clone(&world.session))
    }
    pub fn section(&self, mode: &str) -> Result<Option<Vec<u8>>, String> {
        let world=self.0.try_borrow().map_err(|_| "world is being advanced")?;
        match world.pending_sections.get(mode) {
            Some(encode)=>encode().map(Some),
            None=>Ok(world.sections.get(mode).cloned()),
        }
    }

    /// Publish a new local product revision. Capture its native observation
    /// now, even if another command arrives before someone requests bytes.
    /// Replicated hosts always pass complete bytes through the commit gate.
    pub fn publish_local(&self, mode:&str, encode:impl Fn(&Session)->Result<Vec<u8>,String>+'static)
        -> Result<(),String> {
        let mut world=self.0.try_borrow_mut().map_err(|_|"world is being read")?;
        let session=world.session.clone();
        if world.commit_gate.is_some() {
            drop(world);
            return self.put_section(mode,encode(&session)?);
        }
        let next=world.revision.checked_add(1).ok_or("world revision overflow")?;
        world.pending_sections.insert(mode.into(),Rc::new(move||encode(&session)));
        world.revision=next;
        Ok(())
    }
    pub fn put_section(&self, mode: &str, bytes: Vec<u8>) -> Result<(), String> {
        let mut world = self.0.try_borrow_mut().map_err(|_| "world is being read")?;
        world.materialize()?;
        if world.sections.get(mode) != Some(&bytes) {
            let revision = world.revision.checked_add(1).ok_or("world revision overflow")?;
            let mut sections = world.sections.clone();
            sections.insert(mode.into(), bytes);
            if let Some(gate) = world.commit_gate.clone() {
                gate.before_publish(
                    &world.session,
                    &world.sections,
                    world.revision,
                    &world.session,
                    &sections,
                    revision,
                )?;
            }
            world.sections = sections;
            world.revision = revision;
        }
        Ok(())
    }
    pub fn revision(&self) -> Result<u64, String> {
        Ok(self.0.try_borrow().map_err(|_| "world is being advanced")?.revision)
    }
    pub fn native_revision(&self) -> Result<NativeRevision, String> {
        Ok(self.0.try_borrow().map_err(|_| "world is being advanced")?.native_revision.clone())
    }

    fn transaction<T>(&self, expected: Option<Cut>, admit: impl FnOnce(&mut Session) -> Result<T, String>)
        -> Result<T, String> {
        let mut world = self.0.try_borrow_mut().map_err(|_| "world is being read")?;
        if expected.is_some_and(|before| world.cut() != before) {
            return Err("prepared binding is stale".into());
        }
        let mut candidate = world.session.as_ref().clone();
        let accepted = admit(&mut candidate)?;
        if !candidate.same_authority(&world.session) {
            let revision = world.revision.checked_add(1).ok_or("world revision overflow")?;
            let native_revision = world.native_revision.next()?;
            if let Some(gate) = world.commit_gate.clone() {
                gate.before_publish(
                    &world.session,
                    &world.sections,
                    world.revision,
                    &candidate,
                    &world.sections,
                    revision,
                )?;
            }
            world.session = Arc::new(candidate);
            world.native_cut.set(None);
            world.native_revision = native_revision;
            world.revision = revision;
        }
        Ok(accepted)
    }

    pub fn product<T>(&self, before: Cut,
        admit: impl FnOnce(&mut Session) -> Result<T, String>) -> Result<T, String> {
        self.transaction(Some(before), admit)
    }

    pub fn product_current<T>(
        &self,
        admit: impl FnOnce(&mut Session) -> Result<T, String>,
    ) -> Result<T, String> {
        self.transaction(None, admit)
    }

    pub fn product_sections<T>(
        &self, before: Cut,
        admit: impl FnOnce(&mut Session, &BTreeMap<String, Vec<u8>>)
            -> Result<(T, BTreeMap<String, Vec<u8>>), String>,
    ) -> Result<T, String> {
        self.apply_sections(SectionEdit::Product(before), admit)
    }

    pub fn command_batch<T>(
        &self,
        admit: impl FnOnce(&Session, &BTreeMap<String, Vec<u8>>) -> Result<CommandBatch<T>, String>,
    ) -> Result<(T, Vec<String>), String> {
        self.apply_sections(SectionEdit::CommandBatch, |session, sections| {
            let plan = admit(session, sections)?;
            let mut outcomes = Vec::with_capacity(plan.commands.len());
            for command in plan.commands {
                outcomes.push(session.command(command)?);
            }
            if let Some(tick) = plan.final_tick {
                let ticks = tick.checked_sub(session.sim.state().tick)
                    .ok_or("host admission moves time backwards")?;
                if ticks > 0 { session.replay_interval(ticks)?; }
            }
            let mut updated = sections.clone();
            for (key, bytes) in plan.section_updates {
                if let Some(bytes) = bytes { updated.insert(key, bytes); }
                else { updated.remove(&key); }
            }
            Ok(((plan.value, outcomes), updated))
        })
    }

    fn apply_sections<T>(
        &self, edit: SectionEdit,
        admit: impl FnOnce(&mut Session, &BTreeMap<String, Vec<u8>>)
            -> Result<(T, BTreeMap<String, Vec<u8>>), String>,
    ) -> Result<T, String> {
        let mut world = self.0.try_borrow_mut().map_err(|_| "world is being read")?;
        world.materialize()?;
        if let SectionEdit::Product(cut) | SectionEdit::Recorded(cut) = edit
            && cut != world.cut()
        {
            return Err("prepared binding is stale".into());
        }
        let mut candidate = world.session.as_ref().clone();
        let (value, sections) = admit(&mut candidate, &world.sections)?;
        let native_changed = !candidate.same_authority(&world.session);
        if native_changed || sections != world.sections {
            let revision = world.revision.checked_add(1).ok_or("world revision overflow")?;
            let native_revision = native_changed.then(|| world.native_revision.next()).transpose()?;
            let mut published = None;
            if let Some(gate) = world.commit_gate.clone() {
                if matches!(edit, SectionEdit::Product(_)) {
                    gate.before_publish(&world.session, &world.sections, world.revision,
                        &candidate, &sections, revision)?;
                } else {
                    let cut = if native_changed { cut(&candidate) } else { world.cut() };
                    gate.before_batch(BatchCommit {
                        before: &world.session, before_sections: &world.sections,
                        before_revision: world.revision, candidate: &candidate, sections: &sections,
                        revision, cut,
                    })?;
                    published = Some(cut);
                }
            }
            world.session = Arc::new(candidate);
            if let Some(native_revision) = native_revision {
                world.native_cut.set(published);
                world.native_revision = native_revision;
            }
            world.sections = sections;
            world.revision = revision;
        }
        Ok(value)
    }

    pub fn attach_window(&self, participant: ParticipantHandle, binding: &Binding) -> Result<WindowId, String> {
        self.transaction(None, |session| {
            let value = native_attention::lower(session, &binding.attention)?;
            session.attach_window(participant.0, binding.mode.clone(), value)
        })
    }
    pub fn replace_window(&self, participant: ParticipantHandle, window: WindowId,
        binding: &Binding, before: Cut) -> Result<Binding, String> {
        self.transaction(Some(before), |session| {
            let value = native_attention::lower(session, &binding.attention)?;
            session.replace_attention(participant.0, window, binding.mode.clone(), value)?;
            canonical_binding(session, participant, binding.clone())
        })
    }
    pub fn close_window(&self, participant: ParticipantHandle, window: WindowId) -> Result<(), String> {
        self.transaction(None, |session| session.close_attention(participant.0, window).map(|_| ()))
    }
    pub fn player_attention(&self, participant: ParticipantHandle) -> Result<PlayerAttention, String> {
        self.read(|session| native_attention::effective(session, participant))?
    }
}

pub fn canonical_binding(session: &Session, participant: ParticipantHandle, mut binding: Binding)
    -> Result<Binding, String> {
    binding.attention.played = session.sim.played(participant.0)
        .into_iter().map(cosmograph_overlay::EntityHandle).collect();
    binding.attention.care = native_attention::care(session, participant, &binding.mode)?;
    Ok(binding)
}
