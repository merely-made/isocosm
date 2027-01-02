use crate::{Result, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

mod choice;
mod guidance;
mod experience;
pub(crate) use experience::Encounter;
pub(crate) use guidance::Guidance;
mod holding;
mod infeasible;
mod learn;
mod offers;
pub mod movement;
pub mod found;
pub mod interim;
pub mod policy;
pub mod readings;
pub mod rhythm;
pub use crate::lineage::revise;
pub mod tier;

pub(crate) use choice::{Chosen, Deliberated, destinations, hunts, moves};
pub(crate) use learn::inherited;
pub use found::Played;
pub use tier::{Tier, TierLine};

pub const PLACELESS: Id = Id::MAX;
pub const PARTICIPANT: &str = "kingdom:participant";
pub const BOND: &str = "directing:bond";
pub const KNOWS: &str = "directing:knows";
pub const PLAYS: &str = "directing:plays";
pub const WORLD: &str = "kingdom:world";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Aim {
    Attend,
    Act,
    MoveToward,
    MoveAway,
    StayNear,
    ActHere,
}

impl Aim {
    pub fn is_direction(self) -> bool {
        matches!(self, Self::MoveToward | Self::MoveAway | Self::StayNear)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Toward {
    Site(Id),
    Thing(Id),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub tick: Tick,
    pub process: Key,
    pub site: Id,
    pub served: bool,
}

impl Answer {
    pub fn resident_site(&self) -> Option<Id> { (self.site != PLACELESS).then_some(self.site) }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nudge {
    pub tick: Tick,
    pub participant: Id,
    pub critter: Id,
    pub aim: Aim,
    pub toward: Toward,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<Key>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub considered: Option<Tick>,
}

impl Nudge {
    pub fn travel_request(&self) -> bool {
        matches!(self.aim, Aim::MoveToward | Aim::MoveAway)
    }
}

pub fn is_participant(e: &Entity) -> bool {
    e.kingdom == PARTICIPANT
}

pub(crate) fn hold(relations: &mut BTreeSet<Relation>, relation: Relation, present: bool) {
    let held = related(relations, relation.subject, &relation.kind, relation.object).cloned();
    match (held, present) {
        (None, true) => {
            relations.insert(relation);
        },
        (Some(held), false) => {
            relations.remove(&held);
        },
        _ => {},
    }
}

impl Simulation {
    pub fn player_seed(&self, participant: Id) -> Result<u64> {
        self.participant(participant)?;
        Ok(crate::draw(self.genesis.seed, "directing:player", &[participant]))
    }
    pub fn bond(&self, participant: Id, critter: Id) -> Option<i64> {
        related(&self.state.relations, participant, BOND, critter).map(|r| r.value)
    }
    pub fn plays(&self, participant: Id) -> Option<Id> {
        self.played(participant).into_iter().next()
    }
    pub fn played(&self, participant: Id) -> Vec<Id> {
        let at = |object| Relation::new(participant, PLAYS, object);
        let held = self.state.relations.range(at(0)..=at(Id::MAX));
        held.filter(|r| r.kind == PLAYS).map(|r| r.object).collect()
    }
    pub fn observer(&self, participant: Id, requested: Option<Id>) -> Result<Option<Id>> {
        match requested {
            Some(id) if !self.plays_body(participant, id) =>
                Err("the reading's body is not one this participant plays".into()),
            Some(id) => Ok(Some(id)),
            None => Ok(self.plays(participant)),
        }
    }
    pub fn plays_body(&self, participant: Id, critter: Id) -> bool {
        self.state.relations.iter().any(|r| r.kind == PLAYS && r.subject == participant && r.object == critter)
    }
    pub fn bonded(&self, critter: Id) -> Vec<(Id, i64)> {
        let rs = &self.state.relations;
        let bonds = rs.iter().filter(|r| r.kind == BOND && r.object == critter);
        bonds.map(|r| (r.subject, r.value)).collect()
    }
    fn participant(&self, id: Id) -> Result<&Entity> {
        let e = self.state.population.get(id).filter(|e| is_participant(e));
        e.ok_or_else(|| format!("{id} is no participant"))
    }
    pub(crate) fn join(&mut self) -> Result<Id> {
        let entity = Entity {
            drawn: None,
            lineage: "participant:player".into(),
            kingdom: PARTICIPANT.into(),
            scale: "scale:meso".into(),
            provenance: Provenance::Intrinsic("participant:player".into()),
            method: Method::Inert,
            place: PLACELESS,
            arrived: self.state.tick,
            visits: vec![], movement: None,
            journey: None,
            born: self.state.tick,
            alive: true,
            body_revision: 1,
            body: None,
            parts: Default::default(),
            traits: Default::default(),
            accounts: Default::default(),
            skills: Default::default(),
            tenets: Default::default(),
            disposition: [0; 5],
            soma: vec![],
            absent: vec![],
            systems: Default::default(),
            varied: vec![],
            patch: None,
            authored: None,
            settled: None,
            spent: None,
            learned: None,
            died: None,
            places: None,
            switched: Vec::new(), ancestry: None, work: None,
        };
        if self.state.population.count() >= self.genesis.rules.limits.entities {
            return Err("entity limit".into());
        }
        let id = self.state.population.insert(entity, 1)?;
        self.state.roots.insert(id);
        Ok(id)
    }
    pub(crate) fn take(&mut self, participant: Id, critter: Id) -> Result<()> {
        self.take_up(participant, critter, false)
    }
    pub(crate) fn take_also(&mut self, participant: Id, critter: Id) -> Result<()> {
        if self.plays_body(participant, critter) {
            return Err("the participant already plays this critter".into());
        }
        self.take_up(participant, critter, true)
    }
    pub(crate) fn leave(&mut self, participant: Id, critter: Id) -> Result<()> {
        self.participant(participant)?;
        if !self.plays_body(participant, critter) {
            return Err("the participant does not play this critter".into());
        }
        hold(&mut self.state.relations, Relation::new(participant, PLAYS, critter), false);
        Ok(())
    }
    fn take_up(&mut self, participant: Id, critter: Id, beside: bool) -> Result<()> {
        self.participant(participant)?;
        let e = self
            .state
            .population
            .get(critter)
            .ok_or("unknown critter")?;
        if !e.alive || !matches!(e.method, Method::Deliberative | Method::Normative) {
            return Err("only a living deliberative critter or sophont is taken up".into());
        }
        let lineage = e.lineage.clone();
        let rules = self.genesis.rules.directing();
        let before = self.plays(participant);
        let forebear = before
            .filter(|b| {
                self.state
                    .population
                    .get(*b)
                    .is_some_and(|f| f.lineage == lineage)
            })
            .and_then(|b| self.bond(participant, b));
        let regard = rules.regard.and(self.state.lineages.get(&lineage))
            .and_then(|l| l.regard.get(&participant)).copied();
        let weight = self
            .bond(participant, critter)
            .unwrap_or_else(|| regard.map_or_else(|| rules.inherit(forebear), |r| r.clamp(0, rules.most)));
        if !beside {
            for before in self.played(participant) {
                hold(&mut self.state.relations, Relation::new(participant, PLAYS, before), false);
            }
        }
        self.set_bond(participant, critter, weight);
        let plays = Relation::new(participant, PLAYS, critter);
        hold(&mut self.state.relations, plays, true);
        self.state.population.lift(critter)?;
        if let Some(site) = self.state.population.get(critter).and_then(|e| e.resident_site()) {
            if self.places_bands() && self.state.settled.contains(&site) {
                self.release_watched()?;
            } else {
                self.seat_founders(site);
            }
        }
        Ok(())
    }
    pub(crate) fn set_bond(&mut self, participant: Id, critter: Id, weight: i64) {
        let new = Relation {
            value: weight,
            ..Relation::new(participant, BOND, critter)
        };
        let s = &mut self.state;
        let held = related(&s.relations, participant, BOND, critter).cloned();
        if let Some(j) = &mut self.journal {
            if let Some(held) = &held {
                j.relation(held, true);
            }
            j.relation(&new, s.relations.contains(&new));
        }
        if let Some(held) = held {
            s.relations.remove(&held);
        }
        s.relations.insert(new);
    }
    pub(crate) fn set_regard(&mut self, participant: Id, knows: &[Id], regard: &[(Key, i64)]) -> Result<()> {
        self.participant(participant)?;
        let most = match self.genesis.rules.directing().regard {
            Some(_) => self.genesis.rules.directing().most,
            None => return Err("the world keeps no regard".into()),
        };
        if let Some(missing) = knows.iter().find(|id| self.state.population.get(**id).is_none()) {
            return Err(format!("{missing} is no entity to know a lineage by"));
        }
        if let Some((key, _)) = regard.iter().find(|(k, _)| !self.state.lineages.contains_key(k)) {
            return Err(format!("{key} is no lineage"));
        }
        for object in knows {
            let new = Relation::new(participant, KNOWS, *object);
            if related(&self.state.relations, participant, KNOWS, *object).is_none() {
                if let Some(j) = &mut self.journal {
                    j.relation(&new, false);
                }
                self.state.relations.insert(new);
            }
        }
        for (key, value) in regard {
            if let Some(line) = self.state.lineages.get_mut(key) {
                line.regard.insert(participant, (*value).clamp(0, most));
            }
        }
        Ok(())
    }
    pub(crate) fn nudge(
        &mut self,
        participant: Id,
        critter: Id,
        aim: Aim,
        to: Toward,
        act: Option<Key>,
    ) -> Result<()> {
        self.participant(participant)?;
        if aim.is_direction() && act.is_some() {
            return Err("a spatial direction cannot also name an act".into());
        }
        if aim == Aim::ActHere && !(matches!(to, Toward::Site(_)) && act.as_ref()
            .and_then(|id| self.genesis.rules.processes.get(id))
            .is_some_and(|p| p.target.is_none() && p.causation == crate::rules::Causation::Choice)) {
            return Err("a local suggestion needs a site and a named targetless choice".into());
        }
        if !self.state.population.get(critter).is_some_and(|e| e.alive) {
            return Err("the critter is not living".into());
        }
        if self.bond(participant, critter).is_none() {
            return Err("no bond to nudge by".into());
        }
        let named = match to {
            Toward::Site(id) => self.state.sites.contains_key(&id),
            Toward::Thing(id) => self
                .state
                .population
                .get(id)
                .is_some_and(|e| !is_participant(e)),
        };
        if !named {
            return Err("the nudge names nothing in the world".into());
        }
        self.state.nudges.push(Nudge {
            tick: self.state.tick,
            participant,
            critter,
            aim,
            toward: to,
            act,
            answer: None,
            considered: None,
        });
        Ok(())
    }
    pub(crate) fn live_nudges(&self, critter: Id, tick: Tick) -> Vec<usize> {
        let rules = self.genesis.rules.directing_ref();
        let mut latest = std::collections::BTreeMap::new();
        for (i, n) in self.state.nudges.iter().enumerate().rev() {
            if !rules.travel_through_decision && tick >= n.tick.saturating_add(rules.span) { break; }
            if n.critter == critter && n.tick <= tick {
                latest.entry(n.participant).or_insert(i);
            }
        }
        latest.into_values().filter(|&i| {
            let n = &self.state.nudges[i];
            let waiting = rules.travel_through_decision && n.travel_request()
                && n.considered.is_none_or(|at| at >= tick);
            (waiting || tick < n.tick.saturating_add(rules.span))
                && (n.answer.is_none() || n.aim.is_direction())
        }).collect()
    }
}

#[cfg(test)]
mod choice_tests;
#[cfg(test)]
pub(crate) mod holding_tests;
#[cfg(test)]
mod known_tests;
#[cfg(test)]
mod movement_tie_tests;
#[cfg(test)]
mod feeding_tests;
#[cfg(test)]
mod pass_start_tests;
#[cfg(test)]
mod policy_tests;
#[cfg(test)]
mod ruled_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tier_tests;
#[cfg(test)]
mod wound_tests;

#[cfg(test)]
mod learning_tests;
