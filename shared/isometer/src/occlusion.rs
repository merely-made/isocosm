// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The occlusion volume (destructible volumes brief §10, hunks plan H10):
//! one bit a cell over the examined ring, 64 bytes a brick, which shadow and
//! ambient-occlusion rays march. A cell's bit is the occupancy view's solid
//! bit, or-ed with every mover over it: a moving or held hunk's voxels, or a
//! posed part's box. No rule reads it (§11.1), and it lives in this
//! presentation crate, which no crate of the sim depends on, so none can
//! name it.
//!
//! **Definition.** [`Packed::compose`], on the CPU, brick by dirty brick. It
//! is integer arithmetic throughout (positions in 1/[`SUB`] cell, turns in
//! 1/[`TURN`]), so a kernel taking the same steps gives the same bits: the
//! CubeCL kernel behind the `cubecl` feature ([`kernel`]) is the volume's
//! cache where compute exists, and its draw holds it to this bit for bit.
//!
//! **Ring.** Bricks are kept from the ring's `min` up to its `max`
//! (exclusive), at most [`RING`] a side; packed inputs are relative to `min`,
//! which keeps every product within `i32`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use isometer_core::hunk::{Hunk, HunkContent, MOTION_SCALE, Rest};

#[cfg(feature = "cubecl")]
pub mod kernel;
#[cfg(test)]
mod tests;

/// Cells a brick side: the terrain's brick.
pub const BRICK: i64 = 8;
/// Words of one brick's bits: 512 cells, x fastest, then y, then z.
pub const WORDS: usize = 16;
/// One brick's bits.
pub type Bits = [u32; WORDS];
/// Sub-cell units of a mover's origin and extent.
pub const SUB: i32 = 16;
/// Units of 1.0 in a mover's turn.
pub const TURN: i32 = 1 << 14;
/// The most cells a mover spans on a local axis.
pub const SPAN: i32 = 256;
/// The most bricks the ring spans on an axis.
pub const RING: i64 = 1 << 12;
/// `i32`s of one packed mover: turn rows (9), origin (3), size (3), the
/// cells it may reach, low (3) and high (3) inclusive, the word its cells
/// start at or −1 for a box (1), and padding (2).
pub const RECORD: usize = 24;
/// `log2(SUB · TURN)`: a local position's shift to its cell.
const CELL_SHIFT: i32 = 18;

/// Why the volume refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcclusionError {
    /// An empty ring, or one over [`RING`] bricks a side.
    Ring,
    /// A mover over [`SPAN`] cells a side, with an empty side, or with
    /// content that does not fill its size.
    Mover,
}

impl fmt::Display for OcclusionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ring => "an occlusion ring that is empty or too wide",
            Self::Mover => "an occlusion mover that is empty, too wide or short of content",
        })
    }
}

impl std::error::Error for OcclusionError {}

/// Something over the ground this frame. Its local frame takes a world
/// cell's centre `c` (in 1/[`SUB`]) to `rotation · (c − origin)` (in
/// 1/(SUB·TURN)); the cell is covered when that lies in `[0, size)` on every
/// axis and, with content, the local cell it falls in is solid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mover {
    /// The local axes as rows, in 1/[`TURN`].
    pub rotation: [[i32; 3]; 3],
    /// Where local zero lies, in the volume's cells at 1/[`SUB`].
    pub origin: [i64; 3],
    /// The local extent at 1/[`SUB`]; whole cells with content.
    pub size: [i32; 3],
    /// With content, one bit a local cell, x fastest; `None` covers the box.
    pub cells: Option<Vec<u32>>,
}

impl Mover {
    /// A hunk that is moving or held: its voxels where its placement puts
    /// them. `None` for a resting hunk, which the occupancy view holds.
    pub fn hunk(hunk: &Hunk, content: &HunkContent) -> Option<Self> {
        if matches!(hunk.rest, Rest::Resting { .. }) {
            return None;
        }
        let matrix = hunk.placement.orientation.quat().matrix();
        // Local from world is the transpose; Q30 rounds to Q14.
        let rotation = std::array::from_fn(|row| {
            std::array::from_fn(|col| ((matrix[col][row] + (1 << 15)) >> 16) as i32)
        });
        let turned = hunk.placement.orientation.rotate(hunk.pivot)?;
        let scale = MOTION_SCALE / i64::from(SUB);
        let origin = std::array::from_fn(|k| {
            (hunk.placement.at[k] - turned[k] + scale / 2).div_euclid(scale)
        });
        let size = content.size;
        if size.iter().any(|s| *s > SPAN as u32) {
            return None;
        }
        let mut cells = vec![0u32; (size.iter().product::<u32>() as usize).div_ceil(32)];
        for (v, _) in content.solid() {
            let i = (v[0] + size[0] * (v[1] + size[1] * v[2])) as usize;
            cells[i >> 5] |= 1 << (i & 31);
        }
        Some(Self {
            rotation,
            origin,
            size: size.map(|s| s as i32 * SUB),
            cells: Some(cells),
        })
    }

    /// A posed part's box: `world_from_box` (column-major, in the volume's
    /// cells, rotation and uniform scale) takes `[0, size)` to the world.
    /// `None` for a matrix that is not finite or a degenerate axis.
    pub fn part(world_from_box: [[f32; 4]; 4], size: [f32; 3]) -> Option<Self> {
        let axis = |k: usize| [0, 1, 2].map(|r| world_from_box[k][r]);
        let mut rotation = [[0; 3]; 3];
        let mut extent = [0; 3];
        for k in 0..3 {
            let a = axis(k);
            let length = a.iter().map(|v| v * v).sum::<f32>().sqrt();
            if !(length.is_finite() && length > 0.0) {
                return None;
            }
            rotation[k] = a.map(|v| (v / length * TURN as f32).round() as i32);
            let side = size[k] * length * SUB as f32;
            if !side.is_finite() || side > (SPAN * SUB) as f32 {
                return None;
            }
            extent[k] = side.round() as i32;
        }
        let origin = [0, 1, 2].map(|r| world_from_box[3][r] * SUB as f32);
        origin
            .iter()
            .all(|v| v.is_finite() && v.abs() < 1e15)
            .then(|| Self {
                rotation,
                origin: origin.map(|v| v.round() as i64),
                size: extent,
                cells: None,
            })
    }

    fn check(&self) -> Result<(), OcclusionError> {
        let sides = self.size.iter().all(|s| (1..=SPAN * SUB).contains(s));
        // A turn row rounds from Q30 and may pass 1.0 by a unit; twice it
        // still keeps three products of an offset in reach under 2^31.
        let turns = self.rotation.iter().flatten().all(|r| r.abs() <= 2 * TURN);
        let filled = match &self.cells {
            None => true,
            Some(cells) => {
                let whole = self.size.iter().all(|s| s % SUB == 0);
                let n = self
                    .size
                    .iter()
                    .map(|s| (s / SUB) as usize)
                    .product::<usize>();
                whole && cells.len() >= n.div_ceil(32)
            },
        };
        (sides && turns && filled)
            .then_some(())
            .ok_or(OcclusionError::Mover)
    }

    /// The cells the mover may reach, `[low, high]`: its origin's cell
    /// widened by the sum of its sides and a cell.
    fn reach(&self) -> ([i64; 3], [i64; 3]) {
        let sum = i64::from(self.size.iter().sum::<i32>());
        let sub = i64::from(SUB);
        let low = self.origin.map(|o| (o - sum).div_euclid(sub) - 1);
        let high = self.origin.map(|o| (o + sum).div_euclid(sub) + 1);
        (low, high)
    }
}

/// One compose's inputs, laid out as the kernel reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packed {
    /// Each brick relative to the ring's low corner, w unused.
    pub bricks: Vec<[i32; 4]>,
    /// [`WORDS`] of ground bits a brick.
    pub ground: Vec<u32>,
    /// [`RECORD`] `i32`s a mover, relative to the ring.
    pub movers: Vec<i32>,
    /// Every mover's content bits, one word at least.
    pub cells: Vec<u32>,
}

impl Packed {
    /// The definition: [`WORDS`] composed words a brick, in brick order.
    pub fn compose(&self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.bricks.len() * WORDS);
        for (b, brick) in self.bricks.iter().enumerate() {
            // Only a mover that may reach the brick can set a bit of it.
            let near: Vec<i32> = self
                .movers
                .chunks_exact(RECORD)
                .filter(|m| {
                    (0..3).all(|k| {
                        let low = brick[k] * BRICK as i32;
                        m[15 + k] < low + BRICK as i32 && m[18 + k] >= low
                    })
                })
                .flatten()
                .copied()
                .collect();
            out.extend((0..WORDS).map(|w| word(self, &near, b, w)));
        }
        out
    }
}

/// Word `w` of brick `b`: the ground's bits or-ed with each mover's, one
/// cell at a time, in the steps the kernel takes.
fn word(packed: &Packed, movers: &[i32], b: usize, w: usize) -> u32 {
    let brick = packed.bricks[b];
    let mut bits = packed.ground[b * WORDS + w];
    for m in movers.chunks_exact(RECORD) {
        for bit in 0..32 {
            let index = (w * 32 + bit) as i32;
            let local = [index & 7, (index >> 3) & 7, index >> 6];
            let cell: [i32; 3] = std::array::from_fn(|k| brick[k] * BRICK as i32 + local[k]);
            if (0..3).any(|k| cell[k] < m[15 + k] || cell[k] > m[18 + k]) {
                continue;
            }
            let d: [i32; 3] = std::array::from_fn(|k| cell[k] * SUB + SUB / 2 - m[9 + k]);
            let l: [i32; 3] = std::array::from_fn(|i| {
                m[3 * i] * d[0] + m[3 * i + 1] * d[1] + m[3 * i + 2] * d[2]
            });
            if (0..3).any(|i| l[i] < 0 || l[i] >= m[12 + i] * TURN) {
                continue;
            }
            let covered = if m[21] < 0 {
                true
            } else {
                let s = [m[12] / SUB, m[13] / SUB];
                let k = l.map(|v| v >> CELL_SHIFT);
                let i = k[0] + s[0] * (k[1] + s[1] * k[2]);
                (packed.cells[(m[21] + (i >> 5)) as usize] >> (i & 31)) & 1 == 1
            };
            if covered {
                bits |= 1 << bit;
            }
        }
    }
    bits
}

/// The bit index of a cell within its brick.
fn index(cell: [i64; 3]) -> usize {
    let l = cell.map(|v| v.rem_euclid(BRICK) as usize);
    l[0] + 8 * (l[1] + 8 * l[2])
}

fn brick_of(cell: [i64; 3]) -> [i64; 3] {
    cell.map(|v| v.div_euclid(BRICK))
}

/// The occlusion volume over one ring.
#[derive(Clone, Debug)]
pub struct Occlusion {
    min: [i64; 3],
    max: [i64; 3],
    /// The occupancy view's solid bits; an absent brick is clear.
    ground: BTreeMap<[i64; 3], Bits>,
    /// Ground and movers composed; an absent brick is clear.
    bricks: BTreeMap<[i64; 3], Bits>,
    /// Bricks laid since the last compose.
    laid: BTreeSet<[i64; 3]>,
    /// Bricks the last compose's movers could reach.
    touched: BTreeSet<[i64; 3]>,
}

impl Occlusion {
    /// An empty volume over bricks `min..max`.
    pub fn new(min: [i64; 3], max: [i64; 3]) -> Result<Self, OcclusionError> {
        let mut volume = Self {
            min,
            max,
            ground: BTreeMap::new(),
            bricks: BTreeMap::new(),
            laid: BTreeSet::new(),
            touched: BTreeSet::new(),
        };
        volume.set_ring(min, max)?;
        Ok(volume)
    }

    /// The ring in bricks, `min..max`.
    pub fn ring(&self) -> ([i64; 3], [i64; 3]) {
        (self.min, self.max)
    }

    /// Moves the ring. Bricks leaving it are dropped; bricks entering it
    /// read clear until laid.
    pub fn set_ring(&mut self, min: [i64; 3], max: [i64; 3]) -> Result<(), OcclusionError> {
        if (0..3).any(|k| max[k] <= min[k] || max[k] - min[k] > RING) {
            return Err(OcclusionError::Ring);
        }
        (self.min, self.max) = (min, max);
        let inside = |b: &[i64; 3]| (0..3).all(|k| (min[k]..max[k]).contains(&b[k]));
        self.ground.retain(|b, _| inside(b));
        self.bricks.retain(|b, _| inside(b));
        self.laid.retain(inside);
        self.touched.retain(inside);
        Ok(())
    }

    fn holds(&self, brick: [i64; 3]) -> bool {
        (0..3).all(|k| (self.min[k]..self.max[k]).contains(&brick[k]))
    }

    /// Lays the ground of every ringed brick meeting cells `[lo, hi)`, an
    /// occupancy view's dirty box, from its solid bit.
    pub fn lay(&mut self, [lo, hi]: [[i64; 3]; 2], solid: impl Fn([i64; 3]) -> bool) {
        if (0..3).any(|k| hi[k] <= lo[k]) {
            return;
        }
        let (a, b) = (brick_of(lo), brick_of(hi.map(|v| v - 1)));
        for x in a[0].max(self.min[0])..=b[0].min(self.max[0] - 1) {
            for y in a[1].max(self.min[1])..=b[1].min(self.max[1] - 1) {
                for z in a[2].max(self.min[2])..=b[2].min(self.max[2] - 1) {
                    let brick = [x, y, z];
                    let mut bits = [0; WORDS];
                    for i in 0..512_i64 {
                        let cell = [
                            x * BRICK + (i & 7),
                            y * BRICK + ((i >> 3) & 7),
                            z * BRICK + (i >> 6),
                        ];
                        if solid(cell) {
                            bits[(i >> 5) as usize] |= 1 << (i & 31);
                        }
                    }
                    if bits == [0; WORDS] {
                        self.ground.remove(&brick);
                    } else {
                        self.ground.insert(brick, bits);
                    }
                    self.laid.insert(brick);
                }
            }
        }
    }

    /// The ringed bricks `movers` may reach.
    fn reached(&self, movers: &[Mover]) -> BTreeSet<[i64; 3]> {
        let mut out = BTreeSet::new();
        for mover in movers {
            let (low, high) = mover.reach();
            let (a, b) = (brick_of(low), brick_of(high));
            for x in a[0].max(self.min[0])..=b[0].min(self.max[0] - 1) {
                for y in a[1].max(self.min[1])..=b[1].min(self.max[1] - 1) {
                    for z in a[2].max(self.min[2])..=b[2].min(self.max[2] - 1) {
                        out.insert([x, y, z]);
                    }
                }
            }
        }
        out
    }

    /// The bricks the next compose under `movers` rebuilds: those laid
    /// since the last, and those the last movers or these may reach.
    pub fn dirty(&self, movers: &[Mover]) -> Vec<[i64; 3]> {
        let mut out = self.reached(movers);
        out.extend(self.laid.iter().chain(&self.touched).copied());
        out.into_iter().filter(|b| self.holds(*b)).collect()
    }

    /// The inputs that compose `bricks` under `movers`: each brick's ground
    /// and every mover that may reach the ring, relative to its low corner.
    pub fn packed(&self, bricks: &[[i64; 3]], movers: &[Mover]) -> Result<Packed, OcclusionError> {
        let corner = self.min.map(|b| b * BRICK);
        let mut packed = Packed {
            cells: vec![0],
            ..Packed::default()
        };
        for brick in bricks {
            if !self.holds(*brick) {
                return Err(OcclusionError::Ring);
            }
            let rel = [0, 1, 2].map(|k| (brick[k] - self.min[k]) as i32);
            packed.bricks.push([rel[0], rel[1], rel[2], 0]);
            packed
                .ground
                .extend(self.ground.get(brick).unwrap_or(&[0; WORDS]));
        }
        let ring = (corner, self.max.map(|b| b * BRICK - 1));
        for mover in movers {
            mover.check()?;
            let (low, high) = mover.reach();
            if (0..3).any(|k| high[k] < ring.0[k] || low[k] > ring.1[k]) {
                continue;
            }
            let rel = |v: i64, k: usize| (v - corner[k]).clamp(-1, RING * BRICK + 1) as i32;
            let mut record = [0; RECORD];
            for (i, r) in mover.rotation.iter().flatten().enumerate() {
                record[i] = *r;
            }
            for k in 0..3 {
                record[9 + k] = (mover.origin[k] - corner[k] * i64::from(SUB)) as i32;
                record[12 + k] = mover.size[k];
                record[15 + k] = rel(low[k], k);
                record[18 + k] = rel(high[k], k);
            }
            record[21] = match &mover.cells {
                None => -1,
                Some(cells) => {
                    let at = packed.cells.len() as i32;
                    packed.cells.extend(cells);
                    at
                },
            };
            packed.movers.extend(record);
        }
        Ok(packed)
    }

    /// Composes `movers` over the ground, rebuilding the dirty bricks by the
    /// definition; returns them in order, with the inputs a kernel cache
    /// takes to rebuild the same.
    pub fn compose(&mut self, movers: &[Mover]) -> Result<(Vec<[i64; 3]>, Packed), OcclusionError> {
        let dirty = self.dirty(movers);
        let packed = self.packed(&dirty, movers)?;
        let words = packed.compose();
        for (brick, bits) in dirty.iter().zip(words.chunks_exact(WORDS)) {
            let bits: Bits = bits.try_into().expect("a brick's words");
            if bits == [0; WORDS] {
                self.bricks.remove(brick);
            } else {
                self.bricks.insert(*brick, bits);
            }
        }
        self.touched = self.reached(movers);
        self.laid.clear();
        Ok((dirty, packed))
    }

    /// Whether ground has been laid since the last compose.
    pub fn unsettled(&self) -> bool {
        !self.laid.is_empty()
    }

    /// Every brick with anything in it, in order.
    pub fn held(&self) -> Vec<[i64; 3]> {
        self.bricks.keys().copied().collect()
    }

    /// A brick's ground bits alone; clear where [`Self::brick`] is.
    pub fn ground(&self, brick: [i64; 3]) -> Bits {
        self.ground.get(&brick).copied().unwrap_or([0; WORDS])
    }

    /// A brick's composed bits; clear outside the ring or where nothing is.
    pub fn brick(&self, brick: [i64; 3]) -> Bits {
        self.bricks.get(&brick).copied().unwrap_or([0; WORDS])
    }

    /// Whether a cell occludes.
    pub fn get(&self, cell: [i64; 3]) -> bool {
        let i = index(cell);
        (self.brick(brick_of(cell))[i >> 5] >> (i & 31)) & 1 == 1
    }

    /// Bytes the composed bricks hold.
    pub fn bytes(&self) -> usize {
        self.bricks.len() * WORDS * 4
    }
}
