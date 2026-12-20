use crate::{
    Result,
    history::{Command, Session},
    rules::{AccountKind, Binding, Effect, Rules},
    schema::*,
    simulation::{Simulation, Work},
};
use serde::{Deserialize, Serialize};

mod composition;
pub use composition::{Composition, Conversion};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Holder {
    Site(Id),
    Entity(Id),
    Part(Id, crate::schema::PartId),
    Dev,
    ProjectReservation(crate::projects::ProjectId),
    ProjectConstruction(crate::projects::ProjectId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MadeBy {
    Process(Key),
    Command(Key),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    pub tick: Tick,
    pub made_by: MadeBy,
    pub from: (Holder, Key),
    pub to: (Holder, Key),
    pub amount: u64,
    pub count: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_kind: Option<Kind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_kind: Option<Kind>,
    #[serde(default, skip_serializing_if = "no_body_locations")]
    pub body_locations: [Option<(Id, bool)>; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition: Option<Composition>,
}

fn no_body_locations(pair: &[Option<(Id, bool)>; 2]) -> bool {
    pair == &[None, None]
}

fn location(population: &crate::population::Population, holder: Holder) -> Option<(Id, bool)> {
    let e = population.get(holder.body()?)?;
    Some((e.place, e.alive))
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Kind {
    pub lineage: Key,
    pub kingdom: Key,
}

impl Holder {
    pub fn body(self) -> Option<Id> {
        match self {
            Holder::Entity(id) | Holder::Part(id, _) => Some(id),
            Holder::Site(_) | Holder::Dev | Holder::ProjectReservation(_) | Holder::ProjectConstruction(_) => None,
        }
    }
}

impl Flow {
    pub fn internal(&self) -> bool {
        matches!((self.from.0.body(), self.to.0.body()), (Some(a), Some(b)) if a == b)
    }

    pub fn by_process(&self, key: &str) -> bool {
        matches!(&self.made_by, MadeBy::Process(k) if k == key)
    }
}

pub fn issued(flows: &[Flow]) -> u64 {
    let out = flows.iter().filter(|f| f.from.0 == Holder::Dev);
    out.map(|f| f.amount.saturating_mul(f.count)).sum()
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct FlowResult<T> {
    pub tick: Tick,
    pub result: T,
    pub flows: Vec<Flow>,
}

impl Session {
    pub fn advance_tick_with_flows(&mut self) -> Result<FlowResult<Work>> {
        self.with_flows(|session| session.advance(1))
    }

    pub fn command_with_flows(&mut self, command: Command) -> Result<FlowResult<String>> {
        self.with_flows(|session| session.command(command))
    }

    fn with_flows<T>(&mut self, run: impl FnOnce(&mut Self) -> Result<T>) -> Result<FlowResult<T>> {
        self.sim.flows.keeping = true;
        self.sim.flows.harms.clear();
        let result = run(self);
        let taken = std::mem::take(&mut self.sim.flows);
        self.sim.flows.harms = taken.harms;
        let flows = taken.flows;
        result.map(|result| FlowResult {
            tick: self.sim.state.tick,
            result,
            flows,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Leg {
    pub from: (Holder, Key),
    pub to: (Holder, Key),
    pub amount: u64,
}

pub(crate) struct Kinded {
    pub made_by: MadeBy,
    pub leg: Leg,
    pub kinds: [Option<Kind>; 2],
}

#[derive(Clone, Debug)]
pub(crate) struct Routed {
    pub body: Id,
    pub key: Key,
    pub give: bool,
    pub parts: Vec<(crate::schema::PartId, u64)>,
}

pub(crate) fn split(legs: Vec<Leg>, routed: Vec<Routed>) -> Vec<Leg> {
    use std::collections::{BTreeMap, VecDeque};
    if routed.is_empty() {
        return legs;
    }
    let mut queues: BTreeMap<(Id, Key, bool), VecDeque<(crate::schema::PartId, u64)>> =
        BTreeMap::new();
    for r in routed {
        queues
            .entry((r.body, r.key, r.give))
            .or_default()
            .extend(r.parts);
    }
    let mut side = |(holder, key): &(Holder, Key), amount: u64, give: bool| {
        let Holder::Entity(body) = *holder else {
            return vec![(*holder, amount)];
        };
        let Some(queue) = queues.get_mut(&(body, key.clone(), give)) else {
            return vec![(*holder, amount)];
        };
        let (mut left, mut pieces) = (amount, vec![]);
        while left > 0 {
            let Some((part, held)) = queue.front_mut() else {
                pieces.push((*holder, left));
                break;
            };
            let moved = left.min(*held);
            pieces.push((Holder::Part(body, *part), moved));
            (*held, left) = (*held - moved, left - moved);
            if *held == 0 {
                queue.pop_front();
            }
        }
        pieces
    };
    let mut out = vec![];
    for leg in legs {
        let from = side(&leg.from, leg.amount, false);
        let mut to = side(&leg.to, leg.amount, true).into_iter();
        let mut current = to.next();
        for (holder, mut amount) in from {
            while amount > 0 {
                let Some((into, room)) = current.as_mut() else {
                    break;
                };
                let moved = amount.min(*room);
                out.push(Leg {
                    from: (holder, leg.from.1.clone()),
                    to: (*into, leg.to.1.clone()),
                    amount: moved,
                });
                amount -= moved;
                *room -= moved;
                if *room == 0 {
                    current = to.next();
                }
            }
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harm {
    pub tick: Tick,
    pub made_by: Key,
    pub eater: Id,
    pub prey: Id,
    pub flesh: crate::ecology::Flesh,
    pub lineage: Key,
    pub cells: u32,
    pub tough: bool,
    pub ward: Option<crate::ecology::Ward>,
    pub withheld: u64,
    pub place: Id,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Flows {
    keeping: bool,
    flows: Vec<Flow>,
    kept: usize,
    harms: Vec<Harm>,
    kept_harms: usize,
}

impl Simulation {
    pub(crate) fn flowing(&self) -> bool {
        self.flows.keeping
    }

    #[must_use]
    pub fn harms(&self) -> &[Harm] {
        &self.flows.harms
    }

    pub(crate) fn harmed(&mut self, harms: Vec<Harm>) {
        if self.flows.keeping {
            self.flows.harms.extend(harms);
        }
    }

    pub(crate) fn flowed(&mut self, made_by: MadeBy, legs: Vec<Leg>, count: u64) {
        if !self.flows.keeping {
            return;
        }
        let tick = self.state.tick;
        let population = &self.state.population;
        let body = |h: Holder| {
            let e = h.body().and_then(|id| population.get(id));
            (e.map(|e| Kind { lineage: e.lineage.clone(), kingdom: e.kingdom.clone() }),
                e.map(|e| (e.place, e.alive)))
        };
        self.flows.flows.extend(legs.into_iter().map(|leg| {
            let (from_kind, from_location) = body(leg.from.0);
            let (to_kind, to_location) = body(leg.to.0);
            Flow {
                tick,
                made_by: made_by.clone(),
                from_kind,
                to_kind,
                body_locations: [from_location, to_location],
                from: leg.from,
                to: leg.to,
                amount: leg.amount,
                count,
                composition: None,
            }
        }));
    }

    pub(crate) fn flowed_kinds(&mut self, moves: Vec<Kinded>) {
        if !self.flows.keeping {
            return;
        }
        let tick = self.state.tick;
        let population = &self.state.population;
        self.flows.flows.extend(moves.into_iter().map(|m| Flow {
            tick,
            made_by: m.made_by,
            body_locations: [location(population, m.leg.from.0), location(population, m.leg.to.0)],
            from_kind: m.kinds[0].clone(),
            to_kind: m.kinds[1].clone(),
            from: m.leg.from,
            to: m.leg.to,
            amount: m.leg.amount,
            count: 1,
            composition: None,
        }));
    }

    pub(crate) fn flows_from(&mut self) {
        self.flows.kept = self.flows.flows.len();
        self.flows.kept_harms = self.flows.harms.len();
    }

    pub(crate) fn unflow(&mut self) {
        self.flows.flows.truncate(self.flows.kept);
        self.flows.harms.truncate(self.flows.kept_harms);
    }
}

pub(crate) fn moves(
    e: &Effect,
    rules: &Rules,
    holder: impl Fn(Binding) -> Option<Holder>,
) -> Vec<Leg> {
    let matter = |k: &Key| matches!(rules.accounts.get(k), Some(AccountKind::Matter { .. }));
    let held = |l: &Ledger| -> Vec<(Key, u64)> {
        let moved = l.iter().filter(|(k, v)| matter(k) && **v > 0);
        moved.map(|(k, v)| (k.clone(), *v)).collect()
    };
    match e {
        Effect::Transfer {
            from,
            to,
            account,
            amount,
        } if matter(account) => match (holder(*from), holder(*to), amount.resolved()) {
            (Some(f), Some(t), Ok(amount)) if f != t && amount > 0 => vec![Leg {
                from: (f, account.clone()),
                to: (t, account.clone()),
                amount,
            }],
            _ => vec![],
        },
        Effect::Transform {
            who, take, give, ..
        } => holder(*who).map_or(vec![], |h| poured(h, held(take), held(give))),
        _ => vec![],
    }
}

pub(crate) fn poured(
    holder: Holder,
    take: impl IntoIterator<Item = (Key, u64)>,
    give: impl IntoIterator<Item = (Key, u64)>,
) -> Vec<Leg> {
    let mut gives = give.into_iter().filter(|(_, v)| *v > 0);
    let mut left_in_give = 0;
    let mut give_key = Key::new();
    let mut legs = Vec::new();
    for (take_key, amount) in take {
        let mut left = amount;
        while left > 0 {
            if left_in_give == 0 {
                let Some((k, v)) = gives.next() else {
                    return legs;
                };
                (give_key, left_in_give) = (k, v);
            }
            let moved = left.min(left_in_give);
            if take_key != give_key {
                legs.push(Leg {
                    from: (holder, take_key.clone()),
                    to: (holder, give_key.clone()),
                    amount: moved,
                });
            }
            left -= moved;
            left_in_give -= moved;
        }
    }
    legs
}
