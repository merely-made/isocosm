use super::readings::{self, Mode, Region, View};
use crate::{
    Execution, Result, Session, history::Command, rules::DeepTimeSpan, schema::*,
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};

pub use crate::lineage::boundary;
pub mod deep;
mod ahead;
mod begin;
mod borrowed;
mod held;
pub(crate) mod regard;
pub use borrowed::BorrowedInterim;

pub use boundary::{Candidate, Score, Turn};
pub use deep::{Handover, run_deep_time, run_deep_time_using};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    pub within: u32,
    pub epochs: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<Id>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnCollapse {
    #[default]
    Stay,
    Elsewhere,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pace {
    pub round: Tick,
    pub scoring: Tick,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ending {
    pub wait: bool,
    pub since: Tick,
    pub call: bool,
    pub extend: bool,
    pub forfeit: bool,
    pub par: Option<u128>,
}

impl Ending {
    pub fn began(&self, from: Tick, epoch: Tick) -> Tick {
        if self.wait { self.since } else { (from / epoch) * epoch }
    }

    pub fn due(&self, from: Tick, now: Tick, epoch: Tick, held: u128) -> bool {
        let met = self.par.is_some_and(|par| held > par);
        met || self.forfeit || if self.wait { self.call && now - self.since >= epoch }
            else { now / epoch > from / epoch && !self.extend }
    }

    pub fn span_passed(&self, from: Tick, now: Tick, epoch: Tick) -> bool {
        self.wait && self.since + epoch > from && self.since + epoch <= now
    }

    pub fn begin(&mut self, now: Tick) {
        *self = Self { wait: self.wait, since: now, ..Self::default() };
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Happening {
    Born {
        parent: Id,
        child: Id,
    },
    Died {
        critter: Id,
        next: Option<Id>,
    },
    Boundary {
        tick: Tick,
        turns: Vec<Turn>,
    },
    Collapsed {
        region: Region,
        moved_to: Option<Id>,
    },
    LineageEnded {
        lineage: Key,
    },
    WorldEnded { tick: Tick },
    SpanPassed { tick: Tick },
    ConditionMet { tick: Tick, held: u128, par: u128 },
    Surfaced(crate::spread::Surfaced),
    Raised(readings::Raised),
}

#[derive(Clone, Debug)]
pub struct Interim {
    pub session: Session,
    pub participant: Id,
    pub mode: Mode,
    pub pace: Pace,
    pub on_collapse: OnCollapse,
    pub handover: Handover,
    pub habitable_at: Tick,
    pub ending: Ending,
}

pub fn no_candidates(_: &Session, _: &str) -> Vec<Candidate> {
    vec![]
}

impl Interim {
    pub fn found(
        genesis: Genesis,
        start: Start,
        mode: Mode,
        pace: Pace,
        execution: Execution,
    ) -> Result<Self> {
        Self::found_session(Session::new(genesis, execution)?, start, mode, pace)
    }

    pub fn found_session(session: Session, start: Start, mode: Mode, pace: Pace) -> Result<Self> {
        let (mut interim, lineage) = Self::join_session(session, start, mode, pace, false)?;
        interim.take_first_life(&lineage, start)?;
        Ok(interim)
    }

    fn join_session(mut session: Session, start: Start, mode: Mode, pace: Pace, physical: bool)
        -> Result<(Self, Key)> {
        if session.sim.state().population.groups.values().any(|g| super::is_participant(&g.entity)) {
            return Err("an existing controller must be resumed, not begun again".into());
        }
        let played = session.sim.genesis().founding.as_ref().and_then(|f| f.played);
        let lineage = format!(
            "lineage:{}",
            played
                .ok_or("the interim plays a generated lineage (682)")?
                .lineage
        );
        let epochs = |epochs| DeepTimeSpan { epochs };
        let span = session.sim.genesis().rules.deep_time;
        let first = run_deep_time(&mut session, span)?;
        let mut waited = 0;
        let ready = |s: &Session| {
            if physical {
                readings::starts::living(&s.sim, &lineage)
            } else {
                !readings::habitable(&s.sim, &lineage).is_empty()
            }
        };
        while !ready(&session) {
            if waited == start.within {
                if physical {
                    return Err(format!("{lineage} has no living member within {waited} epochs"));
                }
                return Err(format!(
                    "{lineage} found no habitable site within {waited} epochs"
                ));
            }
            run_deep_time(&mut session, epochs(1))?;
            waited += 1;
        }
        let habitable_at = session.sim.state().tick;
        let last = run_deep_time(&mut session, epochs(start.epochs))?;
        let handover = Handover {
            span: hagiograph::DeepTime {
                epochs: span.epochs + waited + start.epochs,
            },
            to_epoch: last.to_epoch,
            to_tick: last.to_tick,
            ..first
        };
        let joined = session.command(Command::Join)?;
        let participant = joined
            .strip_prefix("participant:")
            .and_then(|id| id.parse().ok())
            .ok_or("a join names its participant")?;
        let interim = Self {
            session,
            participant,
            mode,
            pace,
            on_collapse: OnCollapse::Stay,
            handover,
            habitable_at,
            ending: Ending::default(),
        };
        Ok((interim, lineage))
    }

    pub fn resume(session: Session, mode: Mode, pace: Pace) -> Result<Self> {
        let state = session.sim.state();
        let participant = state
            .population
            .groups
            .iter()
            .find(|(_, g)| super::is_participant(&g.entity))
            .map(|(first, _)| *first)
            .ok_or("the session has no participant")?;
        Self::resume_as(session, participant, mode, pace)
    }

    pub fn resume_as(session: Session, participant: Id, mode: Mode, pace: Pace) -> Result<Self> {
        let state = session.sim.state();
        if !state.population.get(participant).is_some_and(super::is_participant) {
            return Err("saved interim participant absent".into());
        }
        let tick = state.tick;
        let epoch = session.sim.genesis().rules.epoch_ticks.max(1);
        let handover = Handover {
            span: hagiograph::DeepTime { epochs: 0 },
            from_epoch: 0,
            to_epoch: tick / epoch,
            from_tick: 0,
            to_tick: tick,
        };
        Ok(Self {
            session,
            participant,
            mode,
            pace,
            on_collapse: OnCollapse::Stay,
            handover,
            habitable_at: 0,
            ending: Ending::default(),
        })
    }

    pub fn critter(&self) -> Option<Id> {
        self.session.sim.plays(self.participant)
    }

    pub fn take(&mut self, critter: Id) -> Result<()> {
        let participant = self.participant;
        self.session.command(Command::Take {
            participant,
            critter,
        })?;
        Ok(())
    }

    pub fn nudge(
        &mut self,
        aim: super::Aim,
        toward: super::Toward,
        act: Option<Key>,
    ) -> Result<String> {
        let critter = self.critter().ok_or("nobody is played")?;
        let participant = self.participant;
        self.session.command(Command::Nudge {
            participant,
            critter,
            aim,
            toward,
            act,
        })
    }

    pub fn view(&self) -> View {
        let critter = self.critter().unwrap_or(super::PLACELESS);
        readings::view(&self.session.sim, critter, self.mode)
    }

    fn first_life(&self, lineage: &str) -> Option<Id> {
        let sim = &self.session.sim;
        let homes = readings::habitable(sim, lineage);
        let ours = sim.state().population.groups.iter().filter(|(_, g)| {
            let e = &g.entity;
            e.alive && e.lineage == lineage && e.method == Method::Deliberative
        });
        let ours: Vec<(Id, Option<Id>)> = ours.map(|(f, g)| (*f, g.entity.resident_site())).collect();
        let home = ours.iter().find(|(_, place)| place.is_some_and(|place| homes.contains(&place)));
        home.or(ours.first()).map(|(f, _)| *f)
    }

    pub fn round(
        &mut self,
        candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>,
    ) -> Result<Vec<Happening>> {
        self.round_with_flows(candidates).map(|(out, _)| out)
    }

    pub fn round_with_flows(
        &mut self,
        candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>,
    ) -> Result<(Vec<Happening>, Vec<crate::flows::Flow>)> {
        self.round_with_flows_using(candidates, &mut |session| {
            session.advance_tick_with_flows().map(|out| out.flows)
        })
    }

    pub fn round_with_flows_using(
        &mut self,
        candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>,
        advance: &mut dyn FnMut(&mut Session) -> Result<Vec<crate::flows::Flow>>,
    ) -> Result<(Vec<Happening>, Vec<crate::flows::Flow>)> {
        self.round_with_flows_and_score(candidates, advance, &mut boundary::score)
    }

    pub fn round_with_flows_and_score(
        &mut self, candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>,
        advance: &mut dyn FnMut(&mut Session) -> Result<Vec<crate::flows::Flow>>,
        score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>,
    ) -> Result<(Vec<Happening>, Vec<crate::flows::Flow>)> {
        let mut borrowed = BorrowedInterim::new(&mut self.session, self.participant,
            self.mode, self.pace, self.on_collapse)?;
        borrowed.ending = self.ending;
        let out = borrowed.round(candidates, advance, score);
        self.ending = borrowed.ending;
        out
    }

    pub fn set_par(&mut self) -> Result<Option<u128>> {
        let Some(played) = self.critter() else { return Ok(None); };
        let Some(entity) = self.session.sim.state().population.get(played) else { return Ok(None); };
        let lineage = entity.lineage.clone();
        let span = self.session.sim.genesis().rules.epoch_ticks;
        let par = boundary::par(&self.session, &lineage, span)?;
        self.ending.par = Some(par);
        Ok(Some(par))
    }

}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod diag;

#[cfg(test)]
mod start_tests;

#[cfg(test)]
mod ending_tests;

#[cfg(test)]
mod reproduction;

#[cfg(test)]
mod ahead_tests;

#[cfg(test)]
mod held_tests;
