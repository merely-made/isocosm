use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use isometer_core::hunk::{Hunk, HunkContent, MOTION_SCALE, Rest};

#[cfg(feature = "cubecl")]
pub mod kernel;
#[cfg(test)]
mod tests;

pub const BRICK: i64 = 8;
pub const WORDS: usize = 16;
pub type Bits = [u32; WORDS];
pub const SUB: i32 = 16;
pub const TURN: i32 = 1 << 14;
pub const SPAN: i32 = 256;
pub const RING: i64 = 1 << 12;
pub const RECORD: usize = 24;
const CELL_SHIFT: i32 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcclusionError {
    Ring,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mover {
    pub rotation: [[i32; 3]; 3],
    pub origin: [i64; 3],
    pub size: [i32; 3],
    pub cells: Option<Vec<u32>>,
}

impl Mover {
    pub fn hunk(hunk: &Hunk, content: &HunkContent) -> Option<Self> {
        if matches!(hunk.rest, Rest::Resting { .. }) {
            return None;
        }
        let matrix = hunk.placement.orientation.quat().matrix();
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

    pub fn part(world_from_box: [[f32; 4]; 4], size: [f32; 3]) -> Option<Self> {
        Self::part_with_cells(world_from_box, size, None)
    }

    pub fn part_voxels(
        world_from_box: [[f32; 4]; 4],
        size: [f32; 3],
        grid: [u32; 3],
        cells: Vec<u32>,
    ) -> Option<Self> {
        if grid.iter().any(|&g| g == 0 || g > SPAN as u32) {
            return None;
        }
        let needed = (grid[0] as usize * grid[1] as usize * grid[2] as usize).div_ceil(32);
        if cells.len() < needed {
            return None;
        }
        Self::part_with_cells(world_from_box, size, Some((grid, cells)))
    }

    fn part_with_cells(
        world_from_box: [[f32; 4]; 4],
        size: [f32; 3],
        voxels: Option<([u32; 3], Vec<u32>)>,
    ) -> Option<Self> {
        let axis = |k: usize| [0, 1, 2].map(|r| world_from_box[k][r]);
        let mut rotation = [[0; 3]; 3];
        let mut extent = [0; 3];
        for k in 0..3 {
            let a = axis(k);
            let length = a.iter().map(|v| v * v).sum::<f32>().sqrt();
            if !(length.is_finite() && length > 0.0) {
                return None;
            }
            let world_side = size[k] * length;
            let side = world_side * SUB as f32;
            if !side.is_finite() || world_side <= 0.0 || side > (SPAN * SUB) as f32 {
                return None;
            }
            if let Some((grid, _)) = &voxels {
                let ratio = grid[k] as f32 / world_side;
                rotation[k] = a.map(|v| {
                    (v / length * ratio * TURN as f32)
                        .round()
                        .clamp((-2 * TURN) as f32, (2 * TURN) as f32) as i32
                });
                extent[k] = (grid[k] as i32) * SUB;
            } else {
                rotation[k] = a.map(|v| (v / length * TURN as f32).round() as i32);
                extent[k] = side.round() as i32;
            }
        }
        let origin = [0, 1, 2].map(|r| world_from_box[3][r] * SUB as f32);
        origin
            .iter()
            .all(|v| v.is_finite() && v.abs() < 1e15)
            .then(|| Self {
                rotation,
                origin: origin.map(|v| v.round() as i64),
                size: extent,
                cells: voxels.map(|(_, c)| c),
            })
    }

    fn check(&self) -> Result<(), OcclusionError> {
        let sides = self.size.iter().all(|s| (1..=SPAN * SUB).contains(s));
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

    fn reach(&self) -> ([i64; 3], [i64; 3]) {
        let sum = i64::from(self.size.iter().sum::<i32>());
        let sub = i64::from(SUB);
        let mut low = self.origin.map(|o| (o - sum).div_euclid(sub) - 1);
        let mut high = self.origin.map(|o| (o + sum).div_euclid(sub) + 1);
        // A grid-aligned local axis constrains just one world coordinate.
        // Use its two ends instead of visiting a cube of radius x + y + z.
        // Keep the conservative interval for oblique axes.
        for (row, side) in self.rotation.iter().zip(self.size) {
            if let Some(k) = row.iter().position(|&r| r == TURN || r == -TURN)
                && row[(k + 1) % 3] == 0 && row[(k + 2) % 3] == 0
            {
                let a = self.origin[k];
                let b = a + i64::from(row[k].signum()) * i64::from(side);
                low[k] = a.min(b).div_euclid(sub);
                high[k] = a.max(b).div_euclid(sub);
            }
        }
        (low, high)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packed {
    pub bricks: Vec<[i32; 4]>,
    pub ground: Vec<u32>,
    pub movers: Vec<i32>,
    pub cells: Vec<u32>,
}

impl Packed {
    pub fn compose(&self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.bricks.len() * WORDS);
        for (b, brick) in self.bricks.iter().enumerate() {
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
            if near.is_empty() {
                out.extend_from_slice(&self.ground[b * WORDS..(b + 1) * WORDS]);
            } else {
                out.extend((0..WORDS).map(|w| word(self, &near, b, w)));
            }
        }
        out
    }
}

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

fn index(cell: [i64; 3]) -> usize {
    let l = cell.map(|v| v.rem_euclid(BRICK) as usize);
    l[0] + 8 * (l[1] + 8 * l[2])
}

fn brick_of(cell: [i64; 3]) -> [i64; 3] {
    cell.map(|v| v.div_euclid(BRICK))
}

#[derive(Clone, Debug)]
pub struct Occlusion {
    min: [i64; 3],
    max: [i64; 3],
    ground: BTreeMap<[i64; 3], Bits>,
    bricks: BTreeMap<[i64; 3], Bits>,
    laid: BTreeSet<[i64; 3]>,
    touched: BTreeSet<[i64; 3]>,
}

impl Occlusion {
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

    pub fn ring(&self) -> ([i64; 3], [i64; 3]) {
        (self.min, self.max)
    }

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
                    self.lay_brick(brick, bits);
                }
            }
        }
    }

    pub(crate) fn lay_brick(&mut self, brick: [i64; 3], bits: Bits) {
        // On a ring shift the old pointer table also reports evictions
        // outside the new window. set_ring has already discarded those.
        if !self.holds(brick) {
            return;
        }
        if bits == [0; WORDS] {
            self.ground.remove(&brick);
        } else {
            self.ground.insert(brick, bits);
        }
        self.laid.insert(brick);
    }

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

    pub fn dirty(&self, movers: &[Mover]) -> Vec<[i64; 3]> {
        let mut out = self.reached(movers);
        out.extend(self.laid.iter().chain(&self.touched).copied());
        out.into_iter().filter(|b| self.holds(*b)).collect()
    }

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

    pub fn compose(&mut self, movers: &[Mover]) -> Result<(Vec<[i64; 3]>, Packed), OcclusionError> {
        let dirty = self.dirty(movers);
        let packed = self.packed(&dirty, movers)?;
        let words = packed.compose();
        self.apply_composed(&dirty, &words, movers);
        Ok((dirty, packed))
    }

    #[cfg(feature = "cubecl")]
    pub fn compose_with_kernel(
        &mut self,
        movers: &[Mover],
        kernel: Option<&kernel::Cache>,
    ) -> Result<(Vec<[i64; 3]>, Packed), OcclusionError> {
        let dirty = self.dirty(movers);
        let packed = self.packed(&dirty, movers)?;
        let words = if let Some(cache) = kernel
            && dirty.len() * WORDS >= kernel::MIN_WORDS_FOR_GPU
            && let Some(handle) = cache.compose(&packed)
        {
            cache.read(handle)
        } else {
            packed.compose()
        };
        self.apply_composed(&dirty, &words, movers);
        Ok((dirty, packed))
    }

    fn apply_composed(&mut self, dirty: &[[i64; 3]], words: &[u32], movers: &[Mover]) {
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
    }

    pub fn unsettled(&self) -> bool {
        !self.laid.is_empty()
    }

    pub fn held(&self) -> Vec<[i64; 3]> {
        self.bricks.keys().copied().collect()
    }

    pub fn ground(&self, brick: [i64; 3]) -> Bits {
        self.ground.get(&brick).copied().unwrap_or([0; WORDS])
    }

    pub fn brick(&self, brick: [i64; 3]) -> Bits {
        self.bricks.get(&brick).copied().unwrap_or([0; WORDS])
    }

    pub fn get(&self, cell: [i64; 3]) -> bool {
        let i = index(cell);
        (self.brick(brick_of(cell))[i >> 5] >> (i & 31)) & 1 == 1
    }

    pub fn bytes(&self) -> usize {
        self.bricks.len() * WORDS * 4
    }
}
