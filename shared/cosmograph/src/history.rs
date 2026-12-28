use crate::{Result, schema::*, simulation::*};
use serde::{Deserialize, Serialize};
use state_witness::{Witness, first_divergence};
use std::collections::BTreeMap;

mod read;
mod movement;
mod time; pub use time::LifeHistory;
pub use read::{CheckpointV1, CheckpointV2, SavedV1, SavedV2, LegacyCohort, LegacyEntity, LegacyGenesis, LegacyPart, LegacyPopulation};

mod command;
mod dispatch;
pub use command::Command;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: Key,
    pub tick: Tick,
    pub order: u64,
    pub command: Command,
    pub outcome: String,
}

pub const SAVE_VERSION: u32 = 6;
pub const CONTINUITY_SAVE_VERSION: u32 = 7;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub tick: Tick,
    pub witness: Witness,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement: Option<Movement>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life_history: Option<LifeHistory>,
    pub genesis: Genesis,
    pub genesis_digest: Key,
    pub branch: Key,
    pub entries: Vec<Entry>,
    pub tick: Tick,
    pub state_hash: u64,
    pub witness: Witness,
    pub checkpoints: Vec<Checkpoint>,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub sim: Simulation,
    pub branch: Key,
    pub entries: Vec<Entry>,
    pub checkpoints: Vec<Checkpoint>,
    pub life_history: LifeHistory,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflict {
    pub entry: Key,
    pub before: String,
    pub after: String,
}

#[derive(Clone, Debug)]
pub struct Merge {
    pub proposed: Session,
    pub changes: Vec<Conflict>,
}

impl Session {
    pub fn new(genesis: Genesis, mode: Execution) -> Result<Self> {
        Ok(Self {
            sim: Simulation::new(genesis, mode)?,
            branch: "branch:trunk".into(),
            entries: vec![],
            checkpoints: vec![],
            life_history: LifeHistory::WorldTime,
        })
    }
    pub fn advance(&mut self, ticks: Tick) -> Result<Work> {
        if let Some(work) = self.advance_teachers(ticks)? {
            return Ok(work);
        }
        self.advance_recorded(ticks)
    }

    pub(crate) fn advance_recorded(&mut self, ticks: Tick) -> Result<Work> {
        let end = self
            .sim
            .state
            .tick
            .checked_add(ticks)
            .ok_or("clock overflow")?;
        let checkpoints = self.checkpoints.len();
        let outer = self.sim.begin();
        let work = self.epochs(end);
        self.sim.finish(outer, work.is_ok());
        if work.is_err() {
            self.checkpoints.truncate(checkpoints);
        }
        work
    }
    pub fn advance_traced(
        &mut self,
        ticks: Tick,
        mut each: impl FnMut(&Simulation),
    ) -> Result<Work> {
        let mut work = Work::default();
        for _ in 0..ticks {
            let next = self.advance(1)?;
            work.evaluations += next.evaluations;
            work.represented = work.represented.checked_add(next.represented).ok_or("represented work overflow")?;
            work.arrivals += next.arrivals;
            work.accepted += next.accepted;
            work.blocked += next.blocked;
            each(&self.sim);
        }
        Ok(work)
    }
    fn epochs(&mut self, end: Tick) -> Result<Work> {
        let mut work = Work::default();
        let budget = self.sim.genesis.rules.epoch_budget();
        while self.sim.state.tick < end {
            let now = self.sim.state.tick;
            let boundary = budget
                .and_then(|epoch| now.checked_add(epoch - now % epoch))
                .unwrap_or(end)
                .min(end);
            let next = self.sim.advance(boundary - now)?;
            work.evaluations += next.evaluations;
            work.represented = work.represented.checked_add(next.represented).ok_or("represented work overflow")?;
            work.arrivals += next.arrivals;
            work.accepted += next.accepted;
            work.blocked += next.blocked;
            if work.evaluations > self.sim.genesis.rules.limits.events_per_advance as u64 {
                return Err("advance exceeds configured operation budget".into());
            }
            if budget.is_some_and(|epoch| boundary.is_multiple_of(epoch)) {
                self.checkpoints.push(Checkpoint {
                    tick: boundary,
                    witness: self.sim.witness(),
                });
            }
        }
        Ok(work)
    }
    pub fn replay_interval(&mut self, ticks: Tick) -> Result<()> {
        let unit = self.sim.genesis.rules.tick_microseconds();
        if self.sim.daily_running() != Some(true) || ticks > crate::rules::year_ticks(unit) {
            return self.advance(ticks).map(|_| ());
        }
        let tick = self.sim.state.tick.checked_add(ticks).ok_or("clock overflow")?;
        self.replay_until(tick)
    }
    fn replay_until(&mut self, tick: Tick) -> Result<()> {
        let mut limit = self.sim.genesis.rules.epoch_budget().unwrap_or(Tick::MAX);
        if self.sim.daily_running() == Some(true) && let Some(daily) = &self.sim.genesis.rules.daily {
            limit = limit.min(daily.day.max(1));
        }
        while self.sim.state.tick < tick {
            let mut step = (tick - self.sim.state.tick).min(limit);
            loop {
                match self.advance_recorded(step) {
                    Ok(_) => break,
                    Err(why) if step > 1 && why.contains("operation budget") => {
                        step = step.div_ceil(2);
                        if self.sim.daily_running() == Some(true) {
                            limit = step;
                        }
                    },
                    Err(why) => return Err(why),
                }
            }
        }
        Ok(())
    }
    pub fn command(&mut self, command: Command) -> Result<String> {
        let teachers = self.movement_boundary(&command)?;
        if teachers.is_empty() {
            return self.command_inner(command);
        }
        let mut next = self.clone();
        for actor in teachers {
            next.fit_movement(actor)?;
        }
        let answer = next.command_inner(command)?;
        *self = next;
        Ok(answer)
    }

    fn command_inner(&mut self, command: Command) -> Result<String> {
        if self.entries.len() >= self.sim.genesis.rules.limits.history {
            return Err("command log limit".into());
        }
        let tick = self.sim.state.tick;
        if let Command::Movement { member: Some(actor), rule, .. } = &command
            && self.lesson(*actor)?.as_ref() != Some(rule) {
            return Err("weights do not follow from play; submit them as an edit".into());
        }
        let outcome = self.recorded(&command)?;
        let order = self.entries.len() as u64;
        let id = format!(
            "intent:{}",
            crate::digest(&(&self.branch, tick, order, &command))
        );
        self.entries.push(Entry {
            id,
            tick,
            order,
            command,
            outcome: outcome.clone(),
        });
        Ok(outcome)
    }
    fn recorded(&mut self, command: &Command) -> Result<String> {
        match command {
            Command::Movement { lineage, member, rule, record } =>
                crate::directing::movement::admit(self, lineage, *member, rule, record.as_deref()),
            Command::Rhythm(action) => crate::directing::rhythm::record(self, action),
            Command::Party(crate::party::Change::SelectRoute { participant, party, member, record }) =>
                self.select_route(*participant, party, *member, record.as_deref()),
            Command::Owned { command, selections } => crate::society().and_then(|()| self.owned_command(command,selections)),
            Command::AdvanceGeometry { ticks, resolutions } => self.advance_geometry(*ticks, resolutions),
            Command::AdvanceSpatial { ticks, terrain, steps, arrivals } =>
                self.advance_spatial(*ticks, terrain, steps, arrivals),
            Command::AdvanceBirthSpatial { ticks, terrain, steps, arrivals, births, handbacks } =>
                self.advance_birth_spatial(*ticks, terrain, steps, arrivals, births, handbacks),
            Command::BirthSpatial { command, births } => self.birth_spatial(command, births),
            Command::Undo { entry, by } => {
                let receipt = self.receipt(entry)?;
                let undone = self.sim.undo(&receipt, *by)?;
                self.sim.refresh_attention();
                self.sim.protect_attention();
                serde_json::to_string(&undone).map_err(|e| e.to_string())
            },
            _ => run(&mut self.sim, command),
        }
    }
    pub fn table_receipt(&self, entry: &str) -> Result<isometer_space::table::Receipt> {
        self.receipt(entry)
    }
    fn receipt(&self, entry: &str) -> Result<isometer_space::table::Receipt> {
        let e = self
            .entries
            .iter()
            .find(|e| e.id == entry)
            .ok_or("no such entry to undo")?;
        if !matches!(e.command, Command::Table { .. } | Command::Undo { .. }) {
            return Err("only a table act or an undo is undone".into());
        }
        serde_json::from_str(&e.outcome).map_err(|e| e.to_string())
    }
    pub fn assisted(&self) -> bool {
        let placed = |e: &Entry| {
            matches!(
                e.command,
                Command::PlaceMatter { .. }
                    | Command::Edit { by: crate::schema::EditBy::Dev | crate::schema::EditBy::Seat(_), .. }
                    | Command::Table { .. }
                    | Command::PlantTreeV1 { .. }
                    | Command::Undo { .. }
                    | Command::ForceBirth { .. }
                    | Command::Kill { .. }
                    | Command::AttachSite { attachment: crate::site_authoring::Attachment::New { .. }, .. }
            ) || matches!(&e.command, Command::BirthSpatial { command, .. }
                if matches!(command.as_ref(), Command::ForceBirth { .. }))
        };
        self.entries.iter().any(placed)
    }
    pub fn save(&self) -> Saved {
        let witness = self.sim.witness();
        Saved {
            version: if self.sim.genesis().rules.continuity.is_some() {
                CONTINUITY_SAVE_VERSION
            } else { SAVE_VERSION },
            movement: Some(self.sim.state.movement),
            life_history: Some(self.life_history),
            genesis: self.sim.genesis.as_ref().clone(),
            genesis_digest: crate::digest(&self.sim.genesis),
            branch: self.branch.clone(),
            entries: self.entries.clone(),
            tick: self.sim.state.tick,
            state_hash: witness.digest(),
            witness,
            checkpoints: self.checkpoints.clone(),
        }
    }
    pub fn load_json(json: &[u8], mode: Execution) -> Result<Self> {
        #[derive(Deserialize)]
        struct Version {
            version: u32,
        }
        let parse = |e: serde_json::Error| e.to_string();
        match serde_json::from_slice::<Version>(json)
            .map_err(parse)?
            .version
        {
            1 => Self::load_v1(serde_json::from_slice(json).map_err(parse)?, mode),
            2 => Self::load_v2(serde_json::from_slice(json).map_err(parse)?, mode),
            _ => Self::load(serde_json::from_slice(json).map_err(parse)?, mode),
        }
    }
    pub fn load(saved: Saved, mode: Execution) -> Result<Self> {
        if saved.version < CONTINUITY_SAVE_VERSION && saved.genesis.rules.continuity.is_some() {
            return Err("legacy saves cannot opt into biological continuity".into());
        }
        let (movement, life_history) = match (saved.version, saved.movement, saved.life_history) {
            (3, None, None) => (Movement::ImmediateV3, LifeHistory::Ticks),
            (4, Some(movement), None) => (movement, LifeHistory::Ticks),
            (5 | SAVE_VERSION | CONTINUITY_SAVE_VERSION, Some(movement), Some(life)) => (movement, life),
            _ => return Err("save version, movement or life-history semantics mismatch".into()),
        };
        if crate::digest(&saved.genesis) != saved.genesis_digest {
            return Err("save version or genesis digest mismatch".into());
        }
        let session = Self::replay(
            saved.genesis.clone(),
            saved.branch.clone(),
            saved.entries.clone(),
            saved.tick,
            mode,
            movement,
            None,
            &[],
            |_, _| Ok(()),
        )?;
        session.verify(&saved)?;
        Ok(Self { life_history, ..session })
    }

    pub fn load_after(mut self, saved: &Saved) -> Result<Self> {
        let held = self.entries.len();
        if !matches!(saved.version, SAVE_VERSION | CONTINUITY_SAVE_VERSION)
            || (saved.version == CONTINUITY_SAVE_VERSION) != saved.genesis.rules.continuity.is_some()
            || saved.movement != Some(self.sim.state.movement) || saved.life_history != Some(self.life_history)
            || saved.branch != self.branch || saved.genesis != *self.sim.genesis
            || crate::digest(&saved.genesis) != saved.genesis_digest
            || saved.tick < self.sim.state.tick || !saved.entries.starts_with(&self.entries)
        {
            return Err("save does not follow the world already loaded".into());
        }
        for entry in &saved.entries[held..] {
            if self.entries.iter().any(|known| known.id == entry.id)
                || entry.tick < self.sim.state.tick || entry.tick > saved.tick
            {
                return Err("invalid intent order or identity".into());
            }
            self.replay_until(entry.tick)?;
            if self.recorded(&entry.command)? != entry.outcome {
                return Err(format!("replay outcome mismatch for {}", entry.id));
            }
            self.entries.push(entry.clone());
        }
        self.replay_until(saved.tick)?;
        self.verify(saved)?;
        Ok(self)
    }

    fn verify(&self, saved: &Saved) -> Result<()> {
        let ticks = |c: &[Checkpoint]| c.iter().map(|c| c.tick).collect::<Vec<_>>();
        if ticks(&self.checkpoints) != ticks(&saved.checkpoints) {
            return Err("checkpoint history mismatch".into());
        }
        let read = |w: &Witness| match saved.version < 6 {
            true => ["stores", "hunks", "books"]
                .iter()
                .fold(w.clone(), |w, label| crate::simulation::witness::without(&w, label)),
            false => w.clone(),
        };
        for (ours, theirs) in self.checkpoints.iter().zip(&saved.checkpoints) {
            if let Some(d) = first_divergence(&theirs.witness, &read(&ours.witness)) {
                return Err(format!(
                    "checkpoint at tick {} diverges first at {}",
                    ours.tick, d.label
                ));
            }
        }
        if saved.state_hash != saved.witness.digest() {
            return Err("save state hash mismatch".into());
        }
        if let Some(d) = first_divergence(&saved.witness, &read(&self.sim.witness())) {
            return Err(format!("save state diverges first at {}", d.label));
        }
        Ok(())
    }
    fn replay(
        genesis: Genesis,
        branch: Key,
        entries: Vec<Entry>,
        tick: Tick,
        mode: Execution,
        movement: Movement,
        caches: Option<&Simulation>,
        stops: &[Tick],
        mut at: impl FnMut(usize, &Simulation) -> Result<()>,
    ) -> Result<Self> {
        let mut session = Self::new(genesis, mode)?;
        if let Some(source) = caches {
            session.sim.spatial_geometry = source.spatial_geometry.clone();
            session.sim.foraging_routes = source.foraging_routes.clone();
        }
        session.sim.state.movement = movement;
        session.branch = branch;
        let mut next = 0;
        let mut reach = |session: &mut Self, until: Tick| -> Result<()> {
            while next < stops.len() && stops[next] <= until {
                session.replay_until(stops[next])?;
                at(next, &session.sim)?;
                next += 1;
            }
            session.replay_until(until)
        };
        let mut ids = std::collections::BTreeSet::new();
        for entry in entries {
            if !ids.insert(entry.id.clone())
                || entry.tick < session.sim.state.tick
                || entry.tick > tick
            {
                return Err("invalid intent order or identity".into());
            }
            reach(&mut session, entry.tick)?;
            let outcome = session.recorded(&entry.command)?;
            if outcome != entry.outcome {
                return Err(format!("replay outcome mismatch for {}", entry.id));
            }
            session.entries.push(entry);
        }
        reach(&mut session, tick)?;
        if next < stops.len() {
            return Err("checkpoint history mismatch".into());
        }
        Ok(session)
    }
    pub fn before_entry(&self, key: &str) -> Result<Self> {
        let index = self.entries.iter().position(|entry| entry.id == key)
            .ok_or("history entry is absent")?;
        Self::replay(self.sim.genesis.as_ref().clone(), self.branch.clone(),
            self.entries[..index].to_vec(), self.entries[index].tick,
            self.sim.mode, self.sim.state.movement, Some(&self.sim), &[], |_, _| Ok(()))
    }
    pub fn prefix(&self, entry_count: usize, tick: Tick) -> Result<Self> {
        if entry_count > self.entries.len() || tick > self.sim.state.tick {
            return Err("history prefix exceeds the accepted source".into());
        }
        if self.entries[..entry_count].last().is_some_and(|entry| entry.tick > tick)
            || self.entries.get(entry_count).is_some_and(|entry| entry.tick < tick) {
            return Err("history prefix and requested tick disagree".into());
        }
        let prefix = Self::replay(self.sim.genesis.as_ref().clone(), self.branch.clone(),
            self.entries[..entry_count].to_vec(), tick, self.sim.mode,
            self.sim.state.movement, Some(&self.sim), &[], |_, _| Ok(()))?;
        if prefix.sim.state.tick != tick {
            return Err("history prefix splits a multi-tick command".into());
        }
        Ok(prefix)
    }
    pub fn fork_at(&self, tick: Tick, branch: Key) -> Result<Self> {
        if tick > self.sim.state.tick {
            return Err("cannot fork an unplayed future".into());
        }
        let mut fork = Self::new(self.sim.genesis.as_ref().clone(), self.sim.mode)?;
        fork.sim.spatial_geometry = self.sim.spatial_geometry.clone();
        fork.sim.foraging_routes = self.sim.foraging_routes.clone();
        fork.sim.state.movement = self.sim.state.movement;
        fork.branch = branch;
        for entry in self.entries.iter().filter(|e| e.tick <= tick && match &e.command {
            Command::AdvanceGeometry { ticks, .. } | Command::AdvanceSpatial { ticks, .. }
                | Command::AdvanceBirthSpatial { ticks, .. } =>
                e.tick.checked_add(*ticks).is_some_and(|end| end <= tick),
            _ => true,
        }) {
            fork.replay_until(entry.tick)?;
            let outcome = fork.recorded(&entry.command)?;
            if outcome != entry.outcome {
                return Err("source replay changed".into());
            }
            fork.entries.push(entry.clone());
        }
        fork.replay_until(tick)?;
        Ok(fork)
    }
    pub fn merge(&self, other: &Self) -> Result<Merge> {
        if self.sim.state.tick != other.sim.state.tick {
            return Err("different spans require realignment".into());
        }
        if self.sim.state.movement != other.sim.state.movement {
            return Err("histories use different movement semantics".into());
        }
        if crate::digest(&self.sim.genesis) != crate::digest(&other.sim.genesis) {
            return Err("worlds have different founding facts".into());
        }
        let mut union = BTreeMap::new();
        for entry in self.entries.iter().chain(&other.entries) {
            if let Some(previous) = union.insert(entry.id.clone(), entry.clone())
                && previous != *entry
            {
                return Err("intent identity has conflicting contents".into());
            }
        }
        let mut entries: Vec<_> = union.into_values().collect();
        entries.sort_by(|a, b| (a.tick, a.order, &a.id).cmp(&(b.tick, b.order, &b.id)));
        let mut proposed = Self::new(self.sim.genesis.as_ref().clone(), self.sim.mode)?;
        proposed.sim.state.movement = self.sim.state.movement;
        proposed.branch = format!("branch:{}", crate::digest(&entries));
        let mut changes = Vec::new();
        for mut entry in entries {
            proposed.replay_until(entry.tick)?;
            let outcome = proposed.recorded(&entry.command)?;
            if outcome != entry.outcome {
                changes.push(Conflict {
                    entry: entry.id.clone(),
                    before: entry.outcome.clone(),
                    after: outcome.clone(),
                });
            }
            entry.outcome = outcome;
            proposed.entries.push(entry);
        }
        proposed.replay_until(self.sim.state.tick)?;
        Ok(Merge { proposed, changes })
    }
}

pub(crate) fn run(sim: &mut Simulation, command: &Command) -> Result<String> {
    let outcome = dispatch::dispatch(sim, command)?;
    sim.refresh_attention();
    sim.protect_attention();
    Ok(outcome)
}
