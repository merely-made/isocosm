mod aggregate;
pub mod check;
mod crowd;
mod draws;
mod exact;
pub mod fight;
mod found;
pub mod readings;
pub mod settle;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod climate_tests;

pub use crate::rules::{Competition, Competitor, Mind, Need, Similitude};
pub use crowd::{Crowd, Variant};
pub use exact::{ExactRun, run_exact, run_exact_traced};
pub use found::{BodyFounding, HarmFounding, PredatorFounding, ProbeFounding};

use crate::{Result, schema::*, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeWorld {
    pub genesis: Genesis,
    pub ticks: Tick,
}

impl ProbeWorld {
    pub(crate) fn spread_supported(&self) -> Result<()> {
        let g = &self.genesis;
        if g.rules.senses.is_some() {
            return Err("independent spread crowd does not read a sensing territory's gradient".into());
        }
        if !g.spreads.places.is_empty() || !g.spreads.transit_marks.is_empty()
            || g.spreads.next_transit != 0 {
            return Err("independent spread crowd supports site grain without titled transit".into());
        }
        if g.rules.hosting.is_some() {
            return Err("independent spread crowd does not model a surface's hosting turns".into());
        }
        if g.rules.owned_stock.is_some() || g.rules.item_custody.is_some()
            || g.rules.processes.values().any(|p| p.period.is_some() && crowd::directing(p).is_none())
            || !g.rules.competitions.is_empty() {
            return Err("independent spread crowd requires a stock timeline without scheduled body or title processes".into());
        }
        Ok(())
    }

    pub(crate) fn movement_supported(&self) -> Result<()> {
        fn paced(e: &crate::rules::Effect) -> bool {
            matches!(e, crate::rules::Effect::MovePaced { .. }) || e.branches().any(paced)
        }
        if self.genesis.rules.processes.values().any(|p| p.commitments.iter().chain(&p.effects)
            .chain(p.risk.iter().flat_map(|r| &r.effects)).any(paced))
        { return Err("paced travel requires the native individual stock and title interpreter".into()); }
        fn moved(e: &crate::rules::Effect) -> bool {
            matches!(e, crate::rules::Effect::Move { .. }) || e.branches().any(moved)
        }
        let moving = self.genesis.rules.processes.values().filter(|p|
            p.commitments.iter().chain(&p.effects)
                .chain(p.risk.iter().flat_map(|r| &r.effects)).any(moved)).collect::<Vec<_>>();
        if !moving.is_empty() && self.genesis.population.groups.values()
            .any(|g| g.entity.method == Method::Deliberative)
        { return Err("moving aggregate worlds require the native deliberative chooser".into()); }
        if moving.iter().any(|p| p.note || p.risk.is_some() || p.target.is_some()) {
            return Err("identity-bound migration runs individually".into());
        }
        Ok(())
    }

    pub fn competitions(&self) -> &BTreeMap<Key, Competition> {
        &self.genesis.rules.competitions
    }
    pub fn kinds(&self) -> Vec<&Competitor> {
        let mut kinds: Vec<&Competitor> = Vec::new();
        for kind in self.competitions().values().flat_map(|c| &c.kinds) {
            if !kinds.iter().any(|k| k.identity == kind.identity) {
                kinds.push(kind);
            }
        }
        kinds
    }
    pub fn similitude(&self) -> Result<&Similitude> {
        self.genesis
            .rules
            .similitude
            .as_ref()
            .ok_or_else(|| "the world states no similitude".into())
    }
    pub fn hunts(&self) -> impl Iterator<Item = &Key> {
        let processes = self.genesis.rules.processes.values();
        let weighted = processes.filter(|p| p.target.as_ref().is_some_and(|t| t.weighted));
        weighted.map(|p| &p.id)
    }
    pub fn mind(&self) -> Result<&Mind> {
        self.genesis
            .rules
            .mind
            .as_ref()
            .ok_or_else(|| "the world has no mind".into())
    }
}

pub const REFUSED: &str = "prey run out part way through hunters in more than one state";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Meals {
    pub count: u64,
    pub held: u128,
}

pub type MealLog = BTreeMap<Key, Meals>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meeting {
    Settled([u64; 2]),
    Fight,
}

pub fn meet(c: &Competition, contest: [bool; 2], reserve: [u64; 2]) -> Meeting {
    let r = c.ration;
    match contest {
        [false, false] => Meeting::Settled([r / 2, r / 2]),
        [true, false] => Meeting::Settled([r, 0]),
        [false, true] => Meeting::Settled([0, r]),
        [true, true] if reserve[0].abs_diff(reserve[1]) <= c.margin => Meeting::Fight,
        [true, true] if reserve[0] > reserve[1] => Meeting::Settled([r, 0]),
        [true, true] => Meeting::Settled([0, r]),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub doubles: u64,
    pub contested: u64,
}

pub fn allocate(hungry: u64, rations: u64) -> Option<Allocation> {
    if rations >= hungry {
        return None;
    }
    let pairs = hungry / 2;
    let doubles = rations.saturating_sub(pairs);
    let contested = (rations - 2 * doubles).min(pairs - doubles);
    Some(Allocation { doubles, contested })
}
