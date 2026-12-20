use serde::{Deserialize, Serialize};

mod templates;
#[cfg(test)]
mod tests;

pub use templates::{Facing8, burst, cone, emanation, line};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Lattice {
    pub origin: [i64; 3],
    pub cells_per_square: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Square {
    pub col: i32,
    pub row: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Spot {
    pub square: Square,
    pub floor: i64,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct OccupancyRevision(pub [u64; 3]);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SquareReading {
    pub spots: Vec<SpotReading>,
    pub revision: OccupancyRevision,
}

impl SquareReading {
    pub fn spot(&self, floor: i64) -> Option<&SpotReading> {
        self.spots.iter().find(|s| s.floor == floor)
    }

    pub fn below(&self, floor: i64) -> Option<&SpotReading> {
        self.spots.iter().rev().find(|s| s.floor < floor)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpotReading {
    pub floor: i64,
    pub headroom: u32,
    pub terrain: Terrain,
    pub cover_from: CoverMemo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    Open,
    Difficult,
    Hazard(String),
    Water {
        depth: u32,
    },
    Blocked,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverMemo(pub Vec<(Spot, u8)>);

impl CoverMemo {
    pub fn get(&self, from: Spot) -> Option<u8> {
        self.0
            .binary_search_by(|(s, _)| s.cmp(&from))
            .ok()
            .map(|i| self.0[i].1)
    }

    pub fn put(&mut self, from: Spot, grade: u8) {
        match self.0.binary_search_by(|(s, _)| s.cmp(&from)) {
            Ok(i) => self.0[i].1 = grade,
            Err(i) => self.0.insert(i, (from, grade)),
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Diagonals {
    Uniform,
    Alternating,
}

impl Diagonals {
    pub fn plane(self, a: u64, b: u64) -> u64 {
        let (long, short) = (a.max(b), a.min(b));
        match self {
            Diagonals::Uniform => long,
            Diagonals::Alternating => long + short / 2,
        }
    }
}

impl Lattice {
    fn side(&self) -> i64 {
        i64::from(self.cells_per_square.max(1))
    }

    pub fn square_of(&self, at: [i64; 3]) -> Option<Square> {
        let s = self.side();
        let col = (at[0] - self.origin[0]).div_euclid(s);
        let row = (at[2] - self.origin[2]).div_euclid(s);
        Some(Square {
            col: i32::try_from(col).ok()?,
            row: i32::try_from(row).ok()?,
        })
    }

    pub fn level_of(&self, y: i64) -> i64 {
        (y - self.origin[1]).div_euclid(self.side())
    }

    pub fn columns(&self, s: Square) -> [[i64; 2]; 2] {
        let side = self.side();
        let x0 = self.origin[0] + i64::from(s.col) * side;
        let z0 = self.origin[2] + i64::from(s.row) * side;
        [[x0, x0 + side], [z0, z0 + side]]
    }

    pub fn squares_meeting(&self, min: [i64; 3], max: [i64; 3]) -> Vec<Square> {
        let (Some(a), Some(b)) = (self.square_of(min), self.square_of(max)) else {
            return Vec::new();
        };
        (a.col..=b.col)
            .flat_map(|col| (a.row..=b.row).map(move |row| Square { col, row }))
            .collect()
    }

    pub fn distance(a: Square, b: Square, d: Diagonals) -> u64 {
        let dx = i64::from(a.col).abs_diff(i64::from(b.col));
        let dz = i64::from(a.row).abs_diff(i64::from(b.row));
        d.plane(dx, dz)
    }

    pub fn distance3(&self, a: Spot, b: Spot, d: Diagonals) -> u64 {
        let plane = Self::distance(a.square, b.square, d);
        let up = self.level_of(a.floor).abs_diff(self.level_of(b.floor));
        d.plane(plane, up)
    }
}
