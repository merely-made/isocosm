use super::*;
use crate::{
    Command, Session,
    simulation::Work,
    spatial::{Handback, HandbackReport},
};

const DRIVEN: &str = "; driven steps ";

impl Session {
    fn movement_enabled(&self) -> bool {
        self.sim.genesis().rules.directing.as_ref().is_some_and(|rules| rules.movement.is_some())
    }

    pub(super) fn driven_steps(outcome: &str) -> Result<Vec<Demonstration>> {
        match outcome.split_once(DRIVEN) {
            Some((_, value)) => serde_json::from_str(value).map_err(|e| e.to_string()),
            None => Ok(Vec::new()),
        }
    }

    pub(crate) fn record_driven(
        &self, handbacks: &[Handback], results: &[HandbackReport], outcome: &mut String,
    ) -> Result<()> {
        if !self.movement_enabled() {
            return Ok(());
        }
        let state = self.sim.state();
        let mut plays = Vec::new();
        for h in handbacks {
            let id = h.actor;
            if !state.relations.iter().any(|r| r.kind == super::super::PLAYS && r.object == id)
                || !results.iter().any(|r| r.actor == id && r.patch.is_ok()) {
                continue;
            }
            let Some(before) = state.spatial_poses.get(&id) else { continue };
            let from = before.pose.at;
            let to = h.geometry.pose.at;
            if from == to {
                continue;
            }
            let axis = (0..3).max_by_key(|&i| from[i].abs_diff(to[i])).unwrap();
            let mut step = [0; 3];
            step[axis] = if to[axis] > from[axis] { 1 } else { -1 };
            let mut heading = None;
            for entry in self.entries.iter().rev() {
                if let Some(play) = Self::driven_steps(&entry.outcome)?.iter().find(|p| p.member == id)
                    && let To::Cell(direction) = play.chosen {
                    heading = Some(direction);
                    break;
                }
            }
            plays.push(self.sim.movement_beat(id, Some(step), heading)?);
        }
        if !plays.is_empty() {
            plays.sort_by_key(|p| p.member);
            outcome.push_str(DRIVEN);
            outcome.push_str(&serde_json::to_string(&plays).map_err(|e| e.to_string())?);
        }
        Ok(())
    }

    fn pending_teachers(&self) -> Result<BTreeSet<Id>> {
        let mut pending = BTreeSet::new();
        if !self.movement_enabled() {
            return Ok(pending);
        }
        for entry in &self.entries {
            match &entry.command {
                Command::Rhythm(_) => {
                    let report: crate::directing::rhythm::Report =
                        serde_json::from_str(&entry.outcome).map_err(|e| e.to_string())?;
                    pending.extend(report.movement.keys().copied());
                }
                Command::AdvanceBirthSpatial { handbacks, .. } if !handbacks.is_empty() =>
                    pending.extend(Self::driven_steps(&entry.outcome)?.into_iter().map(|p| p.member)),
                Command::Movement { member: Some(id), .. } => { pending.remove(id); }
                _ => {}
            }
        }
        pending.retain(|id| self.sim.state().population.get(*id).is_some_and(|e| e.alive));
        Ok(pending)
    }

    pub(crate) fn movement_boundary(&self, command: &Command) -> Result<BTreeSet<Id>> {
        let mut due = BTreeSet::new();
        if !self.movement_enabled() {
            return Ok(due);
        }
        match command {
            Command::ForceBirth { parent } | Command::Kill { entity: parent }
            | Command::Leave { critter: parent, .. } => { due.insert(*parent); }
            Command::Take { participant, .. } => due.extend(self.sim.played(*participant)),
            Command::BirthSpatial { command, births } => {
                due.extend(self.movement_boundary(command)?);
                due.extend(births.iter().map(|b| b.request.parent));
            }
            Command::AdvanceBirthSpatial { ticks, births, .. } => {
                due.extend(births.iter().map(|b| b.request.parent));
                let now = self.sim.state().tick;
                if self.sim.genesis().rules.epoch_budget().is_some_and(|n|
                    n > 0 && *ticks >= n - now % n) {
                    return self.pending_teachers();
                }
            }
            _ => {}
        }
        if !due.is_empty() {
            let pending = self.pending_teachers()?;
            due.retain(|id| pending.contains(id));
        }
        Ok(due)
    }

    pub(crate) fn advance_teachers(&mut self, ticks: Tick) -> Result<Option<Work>> {
        if ticks == 0 || !self.movement_enabled() {
            return Ok(None);
        }
        let mut teachers = self.pending_teachers()?;
        if teachers.is_empty() {
            return Ok(None);
        }
        let mut next = self.clone();
        let mut work = Work::default();
        let mut left = ticks;
        while left > 0 {
            let span = if teachers.is_empty() { left } else { 1 };
            let mut after = next.clone();
            let mut step = after.advance_recorded(span)?;
            let end = after.sim.state();
            let shift = next.sim.genesis().rules.epoch_budget().is_some_and(|n| n > 0 && end.tick.is_multiple_of(n));
            let first = next.sim.state().population.next_id;
            let mut due: BTreeSet<_> = end.relations.iter()
                .filter(|r| r.kind == "sim:parent" && r.subject >= first && teachers.contains(&r.object))
                .map(|r| r.object).collect();
            due.extend(teachers.iter().copied().filter(|id| shift ||
                !end.population.get(*id).is_some_and(|e| e.alive)));
            if due.is_empty() {
                next = after;
            } else {
                for id in due {
                    next.fit_movement(id)?;
                    teachers.remove(&id);
                }
                step = next.advance_recorded(span)?;
            }
            work.evaluations = work.evaluations.checked_add(step.evaluations).ok_or("work overflow")?;
            if work.evaluations > next.sim.genesis().rules.limits.events_per_advance as u64 {
                return Err("advance exceeds configured operation budget".into());
            }
            work.represented = work.represented.checked_add(step.represented).ok_or("represented work overflow")?;
            work.arrivals += step.arrivals;
            work.accepted += step.accepted;
            work.blocked += step.blocked;
            left -= span;
        }
        *self = next;
        Ok(Some(work))
    }
}
