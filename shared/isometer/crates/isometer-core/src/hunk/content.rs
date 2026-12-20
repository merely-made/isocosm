use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::VolumeRef;
use crate::ground::{AIR, BRICK, Brick, MAX_MATERIAL};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkContent {
    pub size: [u32; 3],
    pub bricks: Vec<Brick>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentError {
    Size,
    Bricks,
    Padding,
    Material,
}

const SIDE: u32 = BRICK as u32;

impl HunkContent {
    pub fn empty(size: [u32; 3]) -> Self {
        let grid = Self::grid_of(size);
        let n = grid.iter().map(|g| *g as usize).product();
        Self {
            size,
            bricks: vec![Brick::empty(); n],
        }
    }

    pub fn from_fn(size: [u32; 3], mut material: impl FnMut([u32; 3]) -> u8) -> Self {
        let grid = Self::grid_of(size);
        let mut bricks = Vec::with_capacity(grid.iter().map(|g| *g as usize).product());
        for by in 0..grid[1] {
            for bz in 0..grid[2] {
                for bx in 0..grid[0] {
                    let mut cells = vec![AIR; (SIDE * SIDE * SIDE) as usize];
                    for ly in 0..SIDE {
                        for lz in 0..SIDE {
                            for lx in 0..SIDE {
                                let v = [bx * SIDE + lx, by * SIDE + ly, bz * SIDE + lz];
                                if (0..3).all(|k| v[k] < size[k]) {
                                    let local = [lx, ly, lz].map(|c| c as i32);
                                    cells[Brick::index(local)] = material(v).min(MAX_MATERIAL);
                                }
                            }
                        }
                    }
                    bricks.push(Brick::from_materials(cells));
                }
            }
        }
        Self { size, bricks }
    }

    fn grid_of(size: [u32; 3]) -> [u32; 3] {
        size.map(|s| s.div_ceil(SIDE))
    }

    pub fn grid(&self) -> [u32; 3] {
        Self::grid_of(self.size)
    }

    pub fn get(&self, v: [u32; 3]) -> u8 {
        if (0..3).any(|k| v[k] >= self.size[k]) {
            return AIR;
        }
        let g = self.grid();
        let b = v.map(|c| c / SIDE);
        let at = ((b[1] * g[2] + b[2]) * g[0] + b[0]) as usize;
        let local = v.map(|c| (c % SIDE) as i32);
        self.bricks.get(at).map_or(AIR, |brick| brick.get(local))
    }

    pub fn solid(&self) -> impl Iterator<Item = ([u32; 3], u8)> + '_ {
        let [sx, sy, sz] = self.size;
        (0..sy).flat_map(move |y| {
            (0..sz).flat_map(move |z| {
                (0..sx).filter_map(move |x| {
                    let m = self.get([x, y, z]);
                    (m != AIR).then_some(([x, y, z], m))
                })
            })
        })
    }

    pub fn check(&self, cap: u32) -> Result<(), ContentError> {
        if self.size.iter().any(|s| *s == 0 || *s > cap) {
            return Err(ContentError::Size);
        }
        let g = self.grid();
        if self.bricks.len() != g.iter().map(|g| *g as usize).product::<usize>() {
            return Err(ContentError::Bricks);
        }
        if self
            .bricks
            .iter()
            .any(|b| b.raw().iter().any(|m| *m > MAX_MATERIAL))
        {
            return Err(ContentError::Material);
        }
        for (i, brick) in self.bricks.iter().enumerate() {
            let i = i as u32;
            let b = [i % g[0], i / (g[0] * g[2]), (i / g[0]) % g[2]];
            if (0..3).all(|k| (b[k] + 1) * SIDE <= self.size[k]) {
                continue;
            }
            for ly in 0..SIDE {
                for lz in 0..SIDE {
                    for lx in 0..SIDE {
                        let v = [b[0] * SIDE + lx, b[1] * SIDE + ly, b[2] * SIDE + lz];
                        let local = [lx, ly, lz].map(|c| c as i32);
                        if (0..3).any(|k| v[k] >= self.size[k]) && brick.get(local) != AIR {
                            return Err(ContentError::Padding);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn volume_ref(&self) -> VolumeRef {
        let mut hash = Sha256::new();
        hash.update(b"isometer.hunk.content.v1");
        for s in self.size {
            hash.update(s.to_le_bytes());
        }
        for brick in &self.bricks {
            hash.update(brick.raw());
        }
        VolumeRef(hash.finalize().into())
    }
}
