//! The board's fixed lattice (case 1308; the destructible volumes brief,
//! §11.1). A battlemap lifted from a site fixes an origin in the site's base
//! cells and a count of base cells per square side; a level is the same
//! count of cells high. An edit never moves the lattice, it changes what a
//! square reads, so distance, reach and templates are arithmetic on squares
//! alone and read nothing of the volume.
//!
//! What a square reads (its standable spots, their headroom and terrain) is
//! filled by the edition's rule in `isocosm-system`; this module holds the
//! shapes those readings take.

use serde::{Deserialize, Serialize};

mod templates;
#[cfg(test)]
mod tests;

pub use templates::{Facing8, burst, cone, emanation, line};

/// The lattice a board's squares are laid on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Lattice {
    /// A square corner and level boundary, in the site's base cells.
    pub origin: [i64; 3],
    /// Base cells per square side, and per level of height.
    pub cells_per_square: u32,
}

/// A square of the lattice: `col` along x, `row` along z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Square {
    pub col: i32,
    pub row: i32,
}

/// A standable surface inside a square's columns; a square may hold several
/// (a bridge over a ravine, a gallery above a hall). `floor` is the base
/// cell a body's feet stand in, the first open cell over the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Spot {
    pub square: Square,
    pub floor: i64,
}

/// The occupancy view's revision a reading was taken at: the store's, the
/// hunk set's and the fluids'.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct OccupancyRevision(pub [u64; 3]);

/// What one square reads at one revision.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SquareReading {
    /// Lowest floor first.
    pub spots: Vec<SpotReading>,
    pub revision: OccupancyRevision,
}

impl SquareReading {
    /// The spot standing on `floor`.
    pub fn spot(&self, floor: i64) -> Option<&SpotReading> {
        self.spots.iter().find(|s| s.floor == floor)
    }

    /// The highest spot whose floor is below `floor`: where a body standing
    /// at `floor` lands when its floor is gone.
    pub fn below(&self, floor: i64) -> Option<&SpotReading> {
        self.spots.iter().rev().find(|s| s.floor < floor)
    }
}

/// One standable surface of a square.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpotReading {
    pub floor: i64,
    /// Cells of clearance above the floor, the lowest over the square's open
    /// columns.
    pub headroom: u32,
    pub terrain: Terrain,
    /// Cover against attackers, filled as attackers ask.
    pub cover_from: CoverMemo,
}

/// What a spot is to a body moving through it. One per spot, the first that
/// holds in this order: blocked, hazard, water, difficult, open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    Open,
    Difficult,
    /// A field channel at the spot (fire, cold, acid), by its key.
    Hazard(String),
    /// Fluid standing over the floor, in cells.
    Water {
        depth: u32,
    },
    Blocked,
}

/// Cover a spot's occupant has against attackers, each by the attacker's
/// spot, as the edition's grade (its own scale: 5e's half and
/// three-quarters, PF2e's lesser, standard and greater). Sorted by spot.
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

/// How an edition counts a diagonal step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Diagonals {
    /// Every diagonal costs one square (5e's default).
    Uniform,
    /// Diagonals alternate one square, then two (PF2e; 5e's variant).
    Alternating,
}

impl Diagonals {
    /// Squares between two offsets on one plane.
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

    /// The square holding a base cell's column, `None` past `i32`.
    pub fn square_of(&self, at: [i64; 3]) -> Option<Square> {
        let s = self.side();
        let col = (at[0] - self.origin[0]).div_euclid(s);
        let row = (at[2] - self.origin[2]).div_euclid(s);
        Some(Square {
            col: i32::try_from(col).ok()?,
            row: i32::try_from(row).ok()?,
        })
    }

    /// The level holding base cell height `y`.
    pub fn level_of(&self, y: i64) -> i64 {
        (y - self.origin[1]).div_euclid(self.side())
    }

    /// A square's base columns, `[x0, x1)` and `[z0, z1)`.
    pub fn columns(&self, s: Square) -> [[i64; 2]; 2] {
        let side = self.side();
        let x0 = self.origin[0] + i64::from(s.col) * side;
        let z0 = self.origin[2] + i64::from(s.row) * side;
        [[x0, x0 + side], [z0, z0 + side]]
    }

    /// Every square whose columns meet the base box `[min, max]` (both
    /// inclusive), in order.
    pub fn squares_meeting(&self, min: [i64; 3], max: [i64; 3]) -> Vec<Square> {
        let (Some(a), Some(b)) = (self.square_of(min), self.square_of(max)) else {
            return Vec::new();
        };
        (a.col..=b.col)
            .flat_map(|col| (a.row..=b.row).map(move |row| Square { col, row }))
            .collect()
    }

    /// Squares between two squares on the board's plane, by the edition's
    /// diagonals. An edit never changes it.
    pub fn distance(a: Square, b: Square, d: Diagonals) -> u64 {
        let dx = i64::from(a.col).abs_diff(i64::from(b.col));
        let dz = i64::from(a.row).abs_diff(i64::from(b.row));
        d.plane(dx, dz)
    }

    /// Squares between two spots counting height in levels: the plane's
    /// distance, then that against the levels climbed or fallen, by the same
    /// diagonals.
    pub fn distance3(&self, a: Spot, b: Spot, d: Diagonals) -> u64 {
        let plane = Self::distance(a.square, b.square, d);
        let up = self.level_of(a.floor).abs_diff(self.level_of(b.floor));
        d.plane(plane, up)
    }
}
