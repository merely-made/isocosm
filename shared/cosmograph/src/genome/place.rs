use super::{ChemId, Dose, Genetics, step::part, vitals::put};
use crate::{schema::Id, simulation::Simulation};
use serde::{Deserialize, Serialize};

const MOST: u8 = 8;
const DRIFT: u8 = 64;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Haze(pub Vec<Dose>);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surroundings {
    #[serde(default, skip_serializing_if = "Haze::is_empty")]
    pub air: Haze,
    #[serde(default, skip_serializing_if = "Haze::is_empty")]
    pub ground: Haze,
}

impl Haze {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn add(&mut self, id: ChemId, level: u8) {
        put(&mut self.0, id, level, MOST);
    }

    fn fade(&mut self, g: &Genetics, steps: u64) {
        for d in &mut self.0 {
            let rate = g.kind_of(d.id).outside;
            for _ in 0..steps {
                if d.level == 0 || rate == 0 {
                    break;
                }
                d.level -= part(d.level, rate);
            }
        }
        self.0.retain(|d| d.level > 0);
    }

    pub(super) fn level(&self, id: ChemId) -> u8 {
        self.0.iter().find(|d| d.id == id).map_or(0, |d| d.level)
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Emitted {
    pub air: Vec<(ChemId, u64)>,
    pub ground: Vec<(ChemId, u64)>,
}

impl Emitted {
    pub(crate) fn add(all: &mut Vec<(ChemId, u64)>, id: ChemId, amount: u64) {
        match all.iter_mut().find(|(held, _)| *held == id) {
            Some((_, n)) => *n = n.saturating_add(amount),
            None => all.push((id, amount)),
        }
    }
}

impl Surroundings {
    pub(super) fn is_empty(&self) -> bool {
        self.air.is_empty() && self.ground.is_empty()
    }

    pub(super) fn pass(&mut self, g: &Genetics, steps: u64, emitted: &Emitted) {
        for (haze, given) in [(&mut self.air, &emitted.air), (&mut self.ground, &emitted.ground)] {
            haze.fade(g, steps);
            for &(id, amount) in given {
                let rate = u64::from(g.kind_of(id).outside);
                let lasting = if rate == 0 { steps } else { steps.min(256 / rate + 1) };
                let each = amount.div_ceil(steps.max(1));
                let level = (each * lasting).div_ceil(u64::from(g.room)).min(255);
                haze.add(id, level as u8);
            }
        }
    }
}

impl Simulation {
    pub(crate) fn air_at(&self, site: Id) -> Haze {
        if self.state.haze.is_empty() {
            return Haze::default();
        }
        let mut air = self.state.haze.get(&site).map(|h| h.air.clone()).unwrap_or_default();
        let routes = self.state.sites.get(&site).map_or(&[][..], |s| &s.routes[..]);
        for near in routes.iter().filter_map(|r| self.state.haze.get(&r.to)) {
            for d in &near.air.0 {
                let drifted = part(d.level, DRIFT);
                let own = air.level(d.id);
                if drifted > own {
                    air.add(d.id, drifted - own);
                }
            }
        }
        air
    }

    pub(crate) fn breathe(&mut self, site: Id, steps: u64, emitted: &Emitted) {
        let genesis = std::sync::Arc::clone(&self.genesis);
        let Some(g) = genesis.rules.genome.as_ref() else { return };
        let had = self.state.haze.get(&site);
        if had.is_none() && emitted.air.is_empty() && emitted.ground.is_empty() {
            return;
        }
        let mut now = had.cloned().unwrap_or_default();
        now.pass(g, steps, emitted);
        if had == Some(&now) {
            return;
        }
        if let Some(j) = &mut self.journal {
            j.haze(site, had);
        }
        if now.is_empty() {
            self.state.haze.remove(&site);
        } else {
            self.state.haze.insert(site, now);
        }
    }
}
