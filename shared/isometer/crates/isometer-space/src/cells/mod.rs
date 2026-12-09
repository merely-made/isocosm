// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The cell grain (destructible volumes brief §11.5; cases 1311, 1315,
//! 1316): heat and the burning flag (`Stored`) and fluid amounts (in the
//! ledger's own unit) per voxel cell, held in active bricks only.
//!
//! This is the CPU reference the device kernels equal bit for bit. A tick
//! runs on a [`Window`], the active bricks of a site laid out densely with
//! their face neighbours: liquids fall, gases rise, both level sideways
//! with integer splits, then heat spreads and flammable solids ignite by a
//! keyed draw. Every pass is a gather: a cell's next value is a function of
//! the window as it stood, so the order cells are visited never matters.
//! The sim reads the outputs as state transitions (what burns, what
//! settles, what the ground credits).

use serde::{Deserialize, Serialize};

mod basin;
mod fluid;
mod heat;
#[cfg(test)]
mod tests;

pub use basin::basin;
pub use fluid::{fall, level, order};
pub use heat::{EMIT_ZERO, ignition_draw, spread};

/// Cells a brick's side.
pub const SIDE: i64 = 8;
/// Cells a brick.
pub const BRICK: usize = 512;

/// A window cell's ground: what the store and the baseline make it.
pub const OPEN: u8 = 0;
pub const SOLID: u8 = 1;
/// Baseline water (case 1316): always full, never in the cell state.
pub const HELD: u8 = 2;

/// The brick holding a site cell, and the cell's index in it
/// (`x + 8 y + 64 z`).
pub fn brick_of(cell: [i64; 3]) -> ([i64; 3], usize) {
    let b = cell.map(|c| c.div_euclid(SIDE));
    let l = cell.map(|c| c.rem_euclid(SIDE) as usize);
    (b, l[0] + 8 * l[1] + 64 * l[2])
}

/// A cell's site coordinates from its brick and index.
pub fn cell_of(brick: [i64; 3], index: usize) -> [i64; 3] {
    let l = [index & 7, (index >> 3) & 7, index >> 6];
    [0, 1, 2].map(|k| brick[k] * SIDE + l[k] as i64)
}

/// The fluid and fire properties the passes read, by material id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellRules {
    /// A fluid's full amount a cell, in its ledger unit (its density); zero
    /// for a material that is no fluid.
    pub full: Vec<u32>,
    /// Whether a fluid rises (a gas) rather than falls.
    pub gas: Vec<bool>,
    /// The heat at which a solid may ignite; `None` for one that never does.
    pub ignition: Vec<Option<u8>>,
    /// Heat a burning cell adds to itself each tick.
    pub burn_heat: Vec<u8>,
    /// The fluid baseline water is (case 1316).
    pub held: u8,
    /// Heat every cell loses a tick.
    pub cooling: u8,
}

impl CellRules {
    /// Rules with no fluid and nothing that burns.
    pub fn inert(held: u8) -> Self {
        Self {
            full: vec![0; 256],
            gas: vec![false; 256],
            ignition: vec![None; 256],
            burn_heat: vec![0; 256],
            held,
            cooling: 1,
        }
    }

    pub(crate) fn full(&self, m: u8) -> u32 {
        self.full.get(usize::from(m)).copied().unwrap_or(0)
    }

    pub(crate) fn rises(&self, m: u8) -> bool {
        self.gas.get(usize::from(m)).copied().unwrap_or(false)
    }
}

/// A site's active bricks, dense, with what the passes read and write. Index
/// `b * BRICK + i` is cell `i` of brick `b`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub bricks: Vec<[i64; 3]>,
    /// Each brick's face neighbours in the window (−x, +x, −y, +y, −z, +z),
    /// `-1` past it: a cell past the window reads solid and cold.
    pub neighbours: Vec<[i32; 6]>,
    pub ground: Vec<u8>,
    /// A solid cell's material (for burning); a held cell's fluid.
    pub material: Vec<u8>,
    pub fluid: Vec<u8>,
    pub amount: Vec<u32>,
    pub heat: Vec<u8>,
    pub burning: Vec<u8>,
    /// Heat emitters add this tick, offset by [`EMIT_ZERO`].
    pub emit: Vec<u16>,
}

/// A cell's neighbour across direction `d` (0..6 as `Window::neighbours`),
/// `None` past the window.
pub(crate) fn step(w: &Window, at: usize, d: usize) -> Option<usize> {
    let (b, i) = (at / BRICK, at % BRICK);
    let l = [i & 7, (i >> 3) & 7, i >> 6];
    let k = d / 2;
    let up = d % 2 == 1;
    let mut n = l;
    let mut brick = b;
    if up && l[k] == 7 {
        n[k] = 0;
        brick = usize::try_from(w.neighbours[b][d]).ok()?;
    } else if !up && l[k] == 0 {
        n[k] = 7;
        brick = usize::try_from(w.neighbours[b][d]).ok()?;
    } else if up {
        n[k] += 1;
    } else {
        n[k] -= 1;
    }
    Some(brick * BRICK + n[0] + 8 * n[1] + 64 * n[2])
}

impl Window {
    /// A window over `bricks`, every cell open, empty and cold.
    pub fn open(bricks: Vec<[i64; 3]>) -> Self {
        let index: std::collections::BTreeMap<[i64; 3], i32> = bricks
            .iter()
            .enumerate()
            .map(|(i, b)| (*b, i32::try_from(i).unwrap_or(-1)))
            .collect();
        let neighbours = bricks
            .iter()
            .map(|b| {
                let mut n = [-1; 6];
                for (d, slot) in n.iter_mut().enumerate() {
                    let mut o = *b;
                    o[d / 2] += if d % 2 == 1 { 1 } else { -1 };
                    *slot = index.get(&o).copied().unwrap_or(-1);
                }
                n
            })
            .collect();
        let n = bricks.len() * BRICK;
        Self {
            bricks,
            neighbours,
            ground: vec![OPEN; n],
            material: vec![0; n],
            fluid: vec![0; n],
            amount: vec![0; n],
            heat: vec![0; n],
            burning: vec![0; n],
            emit: vec![EMIT_ZERO; n],
        }
    }

    /// The window index of a site cell, if its brick is in the window.
    pub fn index(&self, cell: [i64; 3]) -> Option<usize> {
        let (b, i) = brick_of(cell);
        self.bricks
            .iter()
            .position(|x| *x == b)
            .map(|p| p * BRICK + i)
    }

    /// Fluid amounts in the cell state (held cells are none of it), by
    /// fluid.
    pub fn totals(&self) -> std::collections::BTreeMap<u8, u64> {
        let mut out = std::collections::BTreeMap::new();
        for c in 0..self.amount.len() {
            if self.ground[c] != HELD && self.amount[c] > 0 {
                *out.entry(self.fluid[c]).or_default() += u64::from(self.amount[c]);
            }
        }
        out
    }
}

/// What a fluid pass moved: amounts credited from the ground by held water,
/// by fluid, and the bricks any transfer touched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub credited: std::collections::BTreeMap<u8, u64>,
    pub bricks: Vec<bool>,
}

impl Moved {
    pub(crate) fn new(bricks: usize) -> Self {
        Self {
            credited: std::collections::BTreeMap::new(),
            bricks: vec![false; bricks],
        }
    }

    /// Joins a later pass's account into this one.
    pub fn join(&mut self, other: Moved) {
        for (f, n) in other.credited {
            *self.credited.entry(f).or_default() += n;
        }
        for (a, b) in self.bricks.iter_mut().zip(other.bricks) {
            *a |= b;
        }
    }
}
