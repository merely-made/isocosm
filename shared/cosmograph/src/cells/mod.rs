mod fire;
mod meet;
mod pour;
mod rules;
mod step;
mod window;

#[cfg(test)]
mod tests;

pub(crate) use rules::Physics;

pub const IGNITES: i64 = 255;

pub(crate) fn rules_id(g: &crate::simulation::Genesis, key: &str) -> Result<u8> {
    g.world
        .materials
        .iter()
        .position(|m| m.key == key)
        .and_then(|i| u8::try_from(i).ok())
        .ok_or_else(|| format!("no material {key}").into())
}

use crate::{Result, schema::*, simulation::Simulation};
use isometer_space::cells::BRICK;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Burning {
    pub by: EditBy,
    pub spent: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellBrick {
    pub fluid: Vec<u8>,
    pub amount: Vec<u32>,
    pub heat: Vec<u8>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub burning: BTreeMap<u16, Burning>,
    #[serde(default)]
    pub still: u32,
}

impl Default for CellBrick {
    fn default() -> Self {
        Self {
            fluid: vec![0; BRICK],
            amount: vec![0; BRICK],
            heat: vec![0; BRICK],
            burning: BTreeMap::new(),
            still: 0,
        }
    }
}

impl CellBrick {
    pub fn is_bare(&self) -> bool {
        self.burning.is_empty()
            && self.amount.iter().all(|a| *a == 0)
            && self.heat.iter().all(|h| *h == 0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteFluids {
    #[serde(with = "pairs")]
    pub bricks: BTreeMap<[i64; 3], CellBrick>,
    #[serde(default)]
    pub revision: u64,
}

pub type SiteCells = isometer_space::store::SitePage<SiteFluids>;

impl SiteFluids {
    pub fn totals(&self) -> BTreeMap<u8, u64> {
        let mut out = BTreeMap::new();
        for b in self.bricks.values() {
            for (f, a) in b.fluid.iter().zip(&b.amount) {
                if *a > 0 {
                    *out.entry(*f).or_default() += u64::from(*a);
                }
            }
        }
        out
    }

    pub fn fluid_at(&self, cell: [i64; 3]) -> Option<(u8, u32)> {
        let (b, i) = isometer_space::cells::brick_of(cell);
        let brick = self.bricks.get(&b)?;
        (brick.amount[i] > 0).then(|| (brick.fluid[i], brick.amount[i]))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cells {
    pub sites: BTreeMap<Id, SiteCells>,
    pub stepped: Tick,
}

impl Cells {
    pub fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }
}

mod pairs {
    use super::CellBrick;
    use serde::{Deserialize, Deserializer, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer>(
        m: &BTreeMap<[i64; 3], CellBrick>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(m.iter())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<[i64; 3], CellBrick>, D::Error> {
        Ok(Vec::<([i64; 3], CellBrick)>::deserialize(d)?
            .into_iter()
            .collect())
    }
}

pub(crate) struct FluidView<'a> {
    pub cells: &'a Cells,
    pub full: &'a [u32],
    pub depth: [u32; 2],
}

impl isometer_space::hunks::Fluids for FluidView<'_> {
    fn revision(&self) -> u64 {
        self.cells
            .sites
            .values()
            .map(|s| s.revision)
            .fold(0, u64::wrapping_add)
    }

    fn cells(&self, site: Id, min: [i64; 2], max: [i64; 2]) -> Vec<([i64; 3], u8, u64)> {
        let Some(s) = self.cells.sites.get(&site) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (b, brick) in &s.bricks {
            for i in 0..BRICK {
                let (f, a) = (brick.fluid[i], brick.amount[i]);
                let full = self.full.get(usize::from(f)).copied().unwrap_or(0);
                let deep = u64::from(a) * u64::from(self.depth[1])
                    >= u64::from(full) * u64::from(self.depth[0]);
                let c = isometer_space::cells::cell_of(*b, i);
                if a > 0
                    && deep
                    && (min[0]..max[0]).contains(&c[0])
                    && (min[1]..max[1]).contains(&c[2])
                {
                    out.push((c, f, u64::from(a)));
                }
            }
        }
        out
    }
}

impl Simulation {
    pub fn cells(&self) -> &Cells {
        &self.state.cells
    }

    pub(crate) fn cells_due(&self, physics: &Physics) -> bool {
        let settle = physics.settle;
        let awake = self
            .state
            .cells
            .sites
            .values()
            .any(|s| s.bricks.values().any(|b| b.still < settle));
        awake
            || physics.heat.as_ref().is_some_and(|k| {
                self.state.emitters.iter().any(|e| {
                    &e.channel == k && e.expires.is_none_or(|t| t > self.state.cells.stepped)
                })
            })
    }

    pub(crate) fn cells_waking(&mut self) {
        let now = self.state.tick.saturating_sub(1);
        if self.state.cells.stepped < now {
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            self.state.cells.stepped = now;
        }
    }

    pub(crate) fn cells_through(&mut self, through: Tick) -> Result<()> {
        if self.state.cells.stepped >= through {
            return Ok(());
        }
        if self.state.cells.is_empty() && self.state.emitters.is_empty() {
            self.state.cells.stepped = through;
            return Ok(());
        }
        let Some(physics) = Physics::of(&self.genesis)? else {
            self.state.cells.stepped = through;
            return Ok(());
        };
        let start = self.state.tick;
        while self.state.cells.stepped < through {
            if !self.cells_due(&physics) {
                if !self.state.cells.is_empty()
                    && let Some(j) = self.journal.as_mut()
                {
                    j.space(&self.state);
                }
                self.state.cells.stepped = through;
                break;
            }
            let t = self.state.cells.stepped + 1;
            self.state.tick = t.max(start);
            self.step_cells(&physics, t)?;
            self.state.cells.stepped = t;
        }
        self.state.tick = self.state.tick.max(start);
        Ok(())
    }
}
