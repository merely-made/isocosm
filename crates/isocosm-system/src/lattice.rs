//! The destructible board's rules side (case 1308; the destructible volumes
//! brief, §11.1): what each square of a fixed [`Lattice`] reads from the
//! occupancy view under an edition's rule, cover and line of effect drawn
//! the edition's way through the view, height by the edition's climbing,
//! jumping and falling, and moves planned at an older revision.
//!
//! Distance, reach and templates are `isocosm_core::lattice` arithmetic on
//! squares and read nothing here, so an edit never changes them.

use isocosm_core::lattice::{Diagonals, Lattice, OccupancyRevision};
use isometer_core::hunk::Settings;
use isometer_space::hunks::Occupancy;
use isometer_space::volume::Volume;

mod cover;
mod height;
mod moves;
mod read;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cover;
#[cfg(test)]
mod tests_moves;

pub use cover::{BodySpace, Cover5e, CoverPf2e, cover};
pub use height::{Damage, Fall, Jump, Jumper, Step, fall, jump, step};
pub use moves::{PlannedMove, Stop, Walked, drop, walk};
pub use read::{Readings, read_square};

/// The game edition whose rule a board reads by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edition {
    /// The 5e SRD pack.
    Srd5e,
    /// Pathfinder Second Edition, Player Core.
    Pf2e,
}

/// A creature's size, the six both editions share.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Size {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gargantuan,
}

impl Size {
    /// A size by the name the packs write (`"Medium"`), any case.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "tiny" => Size::Tiny,
            "small" => Size::Small,
            "medium" => Size::Medium,
            "large" => Size::Large,
            "huge" => Size::Huge,
            "gargantuan" => Size::Gargantuan,
            _ => return None,
        })
    }

    /// Squares a side of the space it controls. A Tiny creature's space is
    /// a whole square on the lattice, shared with others.
    pub fn squares(self) -> u32 {
        match self {
            Size::Tiny | Size::Small | Size::Medium => 1,
            Size::Large => 2,
            Size::Huge => 3,
            Size::Gargantuan => 4,
        }
    }

    /// Levels of height its body takes: a Tiny body half of one.
    fn levels_halved(self) -> u32 {
        match self {
            Size::Tiny => 1,
            Size::Small | Size::Medium => 2,
            Size::Large => 4,
            Size::Huge => 6,
            Size::Gargantuan => 8,
        }
    }
}

/// A fraction `num / den` a share is held against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Share {
    pub num: u32,
    pub den: u32,
}

impl Share {
    /// Whether `part` of `whole` is at or over the share.
    pub fn reached(self, part: u64, whole: u64) -> bool {
        whole > 0
            && u128::from(part) * u128::from(self.den) >= u128::from(whole) * u128::from(self.num)
    }
}

/// What a square is read against: the body-height band a body of one size
/// stands in and the shares that block or slow it. World settings (brief
/// §16); each edition may override them by size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReadingRule {
    /// Cells of the body-height band over a floor.
    pub band: u32,
    /// Blocked at or over this share of the band's cells solid.
    pub blocked: Share,
    /// Difficult at or over this share of the floor covered.
    pub difficult: Share,
    /// Cells a body steps up or down without climbing or falling.
    pub step: u32,
}

impl Edition {
    /// The edition of a bundled pack, by its id (`5e-srd`, `pf2e-srd`).
    pub fn from_pack(pack: &str) -> Option<Edition> {
        match pack {
            "5e-srd" => Some(Edition::Srd5e),
            crate::pf2e::SYSTEM => Some(Edition::Pf2e),
            _ => None,
        }
    }

    pub fn diagonals(self) -> Diagonals {
        match self {
            Edition::Srd5e => Diagonals::Uniform,
            Edition::Pf2e => Diagonals::Alternating,
        }
    }

    /// A cone's sideways reach against its forward reach: 5e's is as wide
    /// at its end as it is long, PF2e's a quarter circle.
    pub fn cone_spread(self) -> (u32, u32) {
        match self {
            Edition::Srd5e => (1, 2),
            Edition::Pf2e => (1, 1),
        }
    }

    /// Feet a square side measures, in both editions.
    pub fn feet_per_square(self) -> u32 {
        5
    }

    /// The body-height band of `size` on a lattice of `cells_per_square`:
    /// the size's height in cells.
    pub fn band(self, size: Size, cells_per_square: u32) -> u32 {
        (size.levels_halved() * cells_per_square.max(1))
            .div_ceil(2)
            .max(1)
    }

    /// The reading rule for a body of `size` on a lattice of
    /// `cells_per_square` in a world of `settings`: the world's blocked and
    /// difficult shares (brief §16), a band of the size's height, a step of
    /// half a level. No edition pack overrides a share by size yet.
    pub fn rule(self, size: Size, cells_per_square: u32, settings: &Settings) -> ReadingRule {
        let share = |[num, den]: [u32; 2]| Share { num, den };
        ReadingRule {
            band: self.band(size, cells_per_square),
            blocked: share(settings.square_blocked),
            difficult: share(settings.square_difficult),
            step: (cells_per_square.max(1) / 2).max(1),
        }
    }
}

/// What a base cell of the view holds, as the board reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Solid,
    Open,
    /// Water or a fluid cell: stood in, seen through, not stood on.
    Fluid,
}

/// The occupancy view as the board reads it.
pub trait BoardView {
    /// What `at` holds. Below the view's span is solid; above it, open;
    /// beside its columns, solid.
    fn cell(&self, at: [i64; 3]) -> Cell;
    /// The base heights the view holds, `[low, high)`.
    fn span(&self) -> [i64; 2];
    fn revision(&self) -> OccupancyRevision;
    /// A field channel's hazard at a cell, by key (fire, cold, acid).
    fn hazard(&self, _at: [i64; 3]) -> Option<String> {
        None
    }
}

fn volume_cell(v: &Volume, at: [i64; 3]) -> Cell {
    if at[1] < v.datum {
        return Cell::Solid;
    }
    if at[1] >= v.ceiling() {
        return if v.holds(at[0], at[2]) {
            Cell::Open
        } else {
            Cell::Solid
        };
    }
    let m = v.materials;
    match v.material(at) {
        Some(x) if x == m.air => Cell::Open,
        Some(x) if x == m.water => Cell::Fluid,
        _ => Cell::Solid,
    }
}

impl BoardView for Volume {
    fn cell(&self, at: [i64; 3]) -> Cell {
        volume_cell(self, at)
    }

    fn span(&self) -> [i64; 2] {
        [self.datum, self.ceiling()]
    }

    fn revision(&self) -> OccupancyRevision {
        OccupancyRevision([Volume::revision(self), 0, 0])
    }
}

impl BoardView for Occupancy {
    fn cell(&self, at: [i64; 3]) -> Cell {
        if self.fluid_at(at).is_some() {
            return Cell::Fluid;
        }
        volume_cell(self.volume(), at)
    }

    fn span(&self) -> [i64; 2] {
        self.volume().span()
    }

    fn revision(&self) -> OccupancyRevision {
        OccupancyRevision(Occupancy::revision(self))
    }
}

/// The base box of a body of `size` standing at `spot`, `band` cells tall:
/// `[lo, hi)`.
pub fn body_box(
    lattice: &Lattice,
    band: u32,
    spot: isocosm_core::lattice::Spot,
    size: Size,
) -> [[i64; 3]; 2] {
    let [[x0, _], [z0, _]] = lattice.columns(spot.square);
    let side = i64::from(size.squares()) * i64::from(lattice.cells_per_square.max(1));
    [
        [x0, spot.floor, z0],
        [x0 + side, spot.floor + i64::from(band), z0 + side],
    ]
}
