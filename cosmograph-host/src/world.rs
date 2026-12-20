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
mod commit_gate;
pub use commit_gate::CommitGate;
#[cfg(test)]
mod authority_tests;
#[cfg(test)]
mod revision_tests;

#[derive(Clone)]
struct OpenWorld {
    session: Arc<Session>,
    sections: BTreeMap<String, Vec<u8>>,
    revision: u64,
    native_revision: NativeRevision,
    commit_gate: Option<Rc<dyn CommitGate>>,
    native_cut: Cell<Option<Cut>>,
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

fn same_authority(a: &Session, b: &Session) -> bool {
    a.sim.state() == b.sim.state()
        && a.branch == b.branch && a.entries == b.entries && a.checkpoints == b.checkpoints
        && a.life_history == b.life_history
        && (std::ptr::eq(a.sim.genesis(), b.sim.genesis()) || a.sim.genesis() == b.sim.genesis())
}

impl World {
    pub fn new(session: Session) -> Self {
        Self::with_sections(session, BTreeMap::new())
    }
    pub fn with_sections(session: Session, sections: BTreeMap<String, Vec<u8>>) -> Self {
        Self(Rc::new(RefCell::new(OpenWorld {
            session: Arc::new(session),
            sections,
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
        world.commit_gate = Some(gate);
        Ok(())
    }
    pub fn into_parts(self) -> Result<(Session, BTreeMap<String, Vec<u8>>), String> {
        let world = Rc::try_unwrap(self.0).map_err(|_|"world has shared owners")?.into_inner();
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
        Ok(WorldSave { format: FORMAT_VERSION, native: world.session.save(), sections: world.sections.clone() })
    }
    pub fn read<T>(&self, read: impl FnOnce(&Session) -> T) -> Result<T, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        Ok(read(&world.session))
    }
    pub fn read_sections<T>(&self, read: impl FnOnce(&Session, &BTreeMap<String, Vec<u8>>) -> T)
        -> Result<T, String> {
        let world = self.0.try_borrow().map_err(|_| "world is being advanced")?;
        Ok(read(&world.session, &world.sections))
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
        Ok(self.0.try_borrow().map_err(|_| "world is being advanced")?.sections.get(mode).cloned())
    }
    pub fn put_section(&self, mode: &str, bytes: Vec<u8>) -> Result<(), String> {
        let mut world = self.0.try_borrow_mut().map_err(|_| "world is being read")?;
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
        if !same_authority(&candidate, &world.session) {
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
        let mut world = self.0.try_borrow_mut().map_err(|_| "world is being read")?;
        if world.cut() != before { return Err("prepared binding is stale".into()); }
        let mut candidate = world.session.as_ref().clone();
        let (value, sections) = admit(&mut candidate, &world.sections)?;
        let native_changed = !same_authority(&candidate, &world.session);
        if native_changed || sections != world.sections {
            let revision = world.revision.checked_add(1).ok_or("world revision overflow")?;
            let native_revision = native_changed.then(|| world.native_revision.next()).transpose()?;
            if let Some(gate) = world.commit_gate.clone() {
                gate.before_publish(
                    &world.session,
                    &world.sections,
                    world.revision,
                    &candidate,
                    &sections,
                    revision,
                )?;
            }
            world.session = Arc::new(candidate);
            if let Some(native_revision) = native_revision {
                world.native_cut.set(None);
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
