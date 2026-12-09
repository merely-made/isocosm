// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The cell grain in the sim (destructible volumes brief §11.5; cases
//! 1311, 1315, 1316): heat, burning and fluid amounts are state, sparse by
//! brick, inside the witness. Each tick the cells stand at runs between the
//! events of that tick and the next ([`Simulation::cells_through`]): the
//! awake bricks are laid into an `isometer_space::cells::Window` with the
//! ground the store, the baseline and the resting hunks make, the CPU
//! reference runs its passes, and what they did becomes state: amounts
//! held water gave, what caught and what burns, conversions, burn-outs as
//! edits with `MatterTo::Products`. A brick unchanged for the settle count
//! sleeps; its full water goes to the store and wakes when it is laid
//! again. The device kernels are a cache that equals these passes.

mod fire;
mod meet;
mod pour;
mod rules;
mod step;
mod window;

#[cfg(test)]
mod tests;

pub(crate) use rules::Physics;

/// An ignition's heat for its one tick: the byte's top, so whatever burns
/// in its shape catches (the cell grain's chance is certain past ignition
/// by seven). The edition's ignite and the table's both emit it.
pub const IGNITES: i64 = 255;

/// A material's id by key.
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

/// A burning cell: the act its region was lit by and the mass it has spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Burning {
    pub by: EditBy,
    pub spent: u64,
}

/// One brick's cells, `x + 8 y + 64 z` within it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellBrick {
    pub fluid: Vec<u8>,
    pub amount: Vec<u32>,
    pub heat: Vec<u8>,
    /// The burning cells, by index.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub burning: BTreeMap<u16, Burning>,
    /// Ticks the brick has stood unchanged; at the settle count it sleeps.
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
    /// Holds nothing the grain keeps.
    pub fn is_bare(&self) -> bool {
        self.burning.is_empty()
            && self.amount.iter().all(|a| *a == 0)
            && self.heat.iter().all(|h| *h == 0)
    }
}

/// One site's bricks, saved as a list since a save's maps take string
/// keys; and a revision that bumps whenever a fluid cell changes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteCells {
    #[serde(with = "pairs")]
    pub bricks: BTreeMap<[i64; 3], CellBrick>,
    #[serde(default)]
    pub revision: u64,
}

impl SiteCells {
    /// The fluid amounts the site's cells hold, by fluid.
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

    /// A cell's fluid and amount.
    pub fn fluid_at(&self, cell: [i64; 3]) -> Option<(u8, u32)> {
        let (b, i) = isometer_space::cells::brick_of(cell);
        let brick = self.bricks.get(&b)?;
        (brick.amount[i] > 0).then(|| (brick.fluid[i], brick.amount[i]))
    }
}

/// The cell grain's state: each site's bricks, and the last tick it stood
/// at. Absent from worlds that never held a cell.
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

/// The sim's fluid cells as the occupancy view reads them: a cell at or
/// over the world's fluid depth reads as its fluid.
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
    /// Each site's cell grain.
    pub fn cells(&self) -> &Cells {
        &self.state.cells
    }

    /// Whether the cell grain has a tick to run: an awake brick, or a heat
    /// emitter standing past `now`.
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

    /// Notes that the grain is about to have work at this tick: an idle
    /// grain stands at the tick before, so this tick's step still runs.
    pub(crate) fn cells_waking(&mut self) {
        let now = self.state.tick.saturating_sub(1);
        if self.state.cells.stepped < now {
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            self.state.cells.stepped = now;
        }
    }

    /// Runs the cell grain's ticks through `through`, each after its tick's
    /// events, while it has work; idle, it only moves its clock.
    pub(crate) fn cells_through(&mut self, through: Tick) -> Result<()> {
        if self.state.cells.stepped >= through {
            return Ok(());
        }
        // An empty grain is outside the witness, so its clock moves
        // unkept; a rollback holds it to the tick it restores.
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
