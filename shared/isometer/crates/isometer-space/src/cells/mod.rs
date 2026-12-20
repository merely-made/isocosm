use serde::{Deserialize, Serialize};

mod basin;
mod fluid;
mod heat;
#[cfg(test)]
mod tests;

pub use basin::basin;
pub use fluid::{fall, level, order};
pub use heat::{EMIT_ZERO, ignition_draw, spread};

pub const SIDE: i64 = 8;
pub const BRICK: usize = 512;

pub const OPEN: u8 = 0;
pub const SOLID: u8 = 1;
pub const HELD: u8 = 2;

pub fn brick_of(cell: [i64; 3]) -> ([i64; 3], usize) {
    let b = cell.map(|c| c.div_euclid(SIDE));
    let l = cell.map(|c| c.rem_euclid(SIDE) as usize);
    (b, l[0] + 8 * l[1] + 64 * l[2])
}

pub fn cell_of(brick: [i64; 3], index: usize) -> [i64; 3] {
    let l = [index & 7, (index >> 3) & 7, index >> 6];
    [0, 1, 2].map(|k| brick[k] * SIDE + l[k] as i64)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellRules {
    pub full: Vec<u32>,
    pub gas: Vec<bool>,
    pub ignition: Vec<Option<u8>>,
    pub burn_heat: Vec<u8>,
    pub held: u8,
    pub cooling: u8,
}

impl CellRules {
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub bricks: Vec<[i64; 3]>,
    pub neighbours: Vec<[i32; 6]>,
    pub ground: Vec<u8>,
    pub material: Vec<u8>,
    pub fluid: Vec<u8>,
    pub amount: Vec<u32>,
    pub heat: Vec<u8>,
    pub burning: Vec<u8>,
    pub emit: Vec<u16>,
}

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

    pub fn index(&self, cell: [i64; 3]) -> Option<usize> {
        let (b, i) = brick_of(cell);
        self.bricks
            .iter()
            .position(|x| *x == b)
            .map(|p| p * BRICK + i)
    }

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

    pub fn join(&mut self, other: Moved) {
        for (f, n) in other.credited {
            *self.credited.entry(f).or_default() += n;
        }
        for (a, b) in self.bricks.iter_mut().zip(other.bricks) {
            *a |= b;
        }
    }
}
