use super::statements::{self, Held, Meaning, Source, Statement};
use crate::{Result, Simulation, schema::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Passage {
    Border(Border),
    Named(Key),
    Unmarked,
}

impl Passage {
    pub fn of(route: &Route) -> Self {
        if let Some(road) = &route.authored {
            Self::Named(road.key.clone())
        } else if let Some(border) = route.border {
            Self::Border(border)
        } else {
            Self::Unmarked
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Basis {
    Journey,
    Map,
    Observation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Condition {
    Unknown,
    Passable,
    Blocked,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    pub from: Id,
    pub to: Id,
    pub passage: Passage,
    pub travel: Tick,
    pub condition: Condition,
    pub basis: Basis,
    pub observed_at: Option<Tick>,
}

impl Account {
    pub fn validate(&self, now: Tick) -> Result<()> {
        if self.from == self.to || self.travel == 0 || self.observed_at.is_some_and(|t| t > now) {
            return Err("invalid route account endpoints, duration or observation time".into());
        }
        if let Passage::Named(name) = &self.passage
            && name.trim().is_empty()
        {
            return Err("route account names an empty passage".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Crossing {
    pub account: Account,
    pub departed: Tick,
}

pub(crate) fn arrive(entity: &mut Entity, journey: Journey) -> Result<()> {
    if !entity.alive || !matches!(entity.method, Method::Normative | Method::Deliberative) {
        return Ok(());
    }
    let passage = match Course::selected(entity, journey.to) {
        Some(leg) if leg.from == journey.from => leg.passage.clone(),
        _ => match journey.border {
            Some(border) => Passage::Border(border),
            None => return Ok(()),
        },
    };
    let travel = journey
        .arrives
        .checked_sub(journey.departed)
        .ok_or("invalid crossing interval")?;
    let account = Account {
        from: journey.from,
        to: journey.to,
        passage,
        travel,
        basis: Basis::Journey,
        observed_at: Some(journey.arrives),
        condition: Condition::Passable,
    };
    account.validate(journey.arrives)?;
    let memory = Arc::make_mut(entity.places.get_or_insert_with(Default::default));
    memory.course = None;
    memory.crossings.retain(|c| {
        c.account.from != account.from
            || c.account.to != account.to
            || c.account.passage != account.passage
    });
    memory.crossings.push(Crossing {
        account,
        departed: journey.departed,
    });
    Ok(())
}

impl Crossing {
    pub(super) fn held(&self, holder: Id, sim: &Simulation) -> Result<Held> {
        let statement = Statement::Route(self.account.clone());
        let tick = self
            .account
            .observed_at
            .ok_or("crossing lacks arrival time")?;
        let id = format!("crossing:{}", crate::digest(&(holder, self)));
        let observer = sim
            .state
            .population
            .get(holder)
            .and_then(|e| e.places.as_deref())
            .and_then(|memory| memory.experience.iter().find(|past| tick <= past.until))
            .map_or(holder, |past| past.observer);
        let source_id = format!("crossing:{}", crate::digest(&(observer, self)));
        let note = Note {
            core: wing_impresa::Record {
                subject: format!("entity:{observer}"),
                object: format!("site:{}", self.account.to),
                kind: statements::SOURCE.into(),
                canon_revision: sim.genesis().world.canon.revision,
                cause: source_id,
                tick,
                stance: wing_impresa::Stance::Associate,
            },
            djot: statement.text()?,
            extra: BTreeMap::new(),
            expires: None,
        };
        let source = Source {
            revision: statements::revision(&note),
            hash: crate::digest(&note),
            note,
        };
        Ok(Held {
            id,
            holder,
            statement,
            source,
            meaning: Meaning::Observed,
            received: Some(tick),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Evidence {
    pub passage: Passage,
    pub condition: Condition,
    pub basis: Basis,
    pub observed_at: Option<Tick>,
    pub received: Tick,
    pub holder: Id,
    pub reporter: Option<Id>,
    pub source: Key,
    pub record: Key,
}

impl crate::party::Route {
    pub fn from_held(held: &Held) -> Option<Self> {
        let Statement::Route(account) = &held.statement else {
            return None;
        };
        Some(Self {
            from: account.from,
            to: account.to,
            travel: account.travel,
            evidence: Evidence {
                passage: account.passage.clone(),
                condition: account.condition,
                basis: account.basis,
                observed_at: account.observed_at,
                received: held.received?,
                holder: held.holder,
                source: held.source.note.core.cause.clone(),
                record: held.id.clone(),
                reporter: match held.meaning {
                    Meaning::Observed => None,
                    Meaning::Reported { reporter, .. } => Some(reporter),
                },
            },
        })
    }

    pub fn description(&self) -> String {
        let e = &self.evidence;
        let path = match &e.passage {
            Passage::Border(b) => format!("side {} to side {}", b.side, b.enters),
            Passage::Named(key) => key.clone(),
            Passage::Unmarked => "unmarked".into(),
        };
        let observed = e
            .observed_at
            .map_or_else(|| "unknown date".to_owned(), |t| format!("tick {t}"));
        let by = e.reporter.map_or_else(
            || format!("{:?}", e.basis),
            |id| format!("report from {id}"),
        );
        format!(
            "{path}, {:?}, {by} at {observed}, received at tick {} by {}",
            e.condition, e.received, e.holder
        )
    }
}

impl Simulation {
    pub fn known_routes(&self, holder: Id) -> Result<BTreeSet<crate::party::Route>> {
        Ok(self
            .held_statements(holder)?
            .iter()
            .filter_map(crate::party::Route::from_held)
            .collect())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Course {
    pub from: Id,
    pub to: Id,
    pub passage: Passage,
}

impl Course {
    pub fn selected(entity: &Entity, to: Id) -> Option<&Self> {
        entity
            .places
            .as_ref()?
            .course
            .as_ref()
            .filter(|c| c.from == entity.place && c.to == to)
    }

    pub(crate) fn depart(entity: &mut Entity, route: &Route) {
        if !matches!(entity.method, Method::Normative | Method::Deliberative) {
            return;
        }
        let places = Arc::make_mut(entity.places.get_or_insert_with(Default::default));
        places.course = Some(Self {
            from: entity.place,
            to: route.to,
            passage: Passage::of(route),
        });
    }
}

impl crate::party::Route {
    pub fn course(&self) -> Course {
        Course {
            from: self.from,
            to: self.to,
            passage: self.evidence.passage.clone(),
        }
    }

    pub fn corridor(&self) -> Course {
        if self.from <= self.to {
            return self.course();
        }
        let passage = match &self.evidence.passage {
            Passage::Border(b) => Passage::Border(Border {
                side: b.enters,
                enters: b.side,
                flipped: b.flipped,
            }),
            other => other.clone(),
        };
        Course {
            from: self.to,
            to: self.from,
            passage,
        }
    }
}

impl crate::Session {
    pub(crate) fn select_route(
        &mut self,
        participant: Id,
        party: &str,
        member: Id,
        record: Option<&str>,
    ) -> Result<String> {
        crate::society()?;
        self.sim.participant_observer(participant, member)?;
        let resident = self
            .sim
            .state
            .population
            .get(member)
            .and_then(Entity::resident_site)
            .ok_or("choose the next passage while at its origin")?;
        let course = if let Some(id) = record {
            let known = self.sim.known_routes(member)?;
            let route = match known.into_iter().find(|r| r.evidence.record == id) {
                Some(personal) => personal,
                None => {
                    let map = crate::party::shared_map(self, party)?;
                    if !map
                        .members
                        .iter()
                        .any(|m| m.participant == participant && m.member == member)
                    {
                        return Err("this body is not in the party sharing that account".into());
                    }
                    map.routes
                        .into_iter()
                        .find(|r| r.evidence.record == id)
                        .ok_or("select a held or disclosed route account")?
                },
            };
            if route.from != resident {
                return Err("the selected passage starts elsewhere".into());
            }
            Some(route.course())
        } else {
            None
        };
        let outcome = serde_json::to_string(&crate::party::Outcome::Selected {
            member,
            course: course.clone(),
        })
        .map_err(|e| e.to_string())?;
        let body = self.sim.state.population.lift(member)?;
        Arc::make_mut(body.places.get_or_insert_with(Default::default)).course = course;
        self.sim.refresh_attention();
        self.sim.protect_attention();
        Ok(outcome)
    }
}
