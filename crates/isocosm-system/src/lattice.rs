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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edition {
    Srd5e,
    Pf2e,
}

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

    pub fn squares(self) -> u32 {
        match self {
            Size::Tiny | Size::Small | Size::Medium => 1,
            Size::Large => 2,
            Size::Huge => 3,
            Size::Gargantuan => 4,
        }
    }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Share {
    pub num: u32,
    pub den: u32,
}

impl Share {
    pub fn reached(self, part: u64, whole: u64) -> bool {
        whole > 0
            && u128::from(part) * u128::from(self.den) >= u128::from(whole) * u128::from(self.num)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReadingRule {
    pub band: u32,
    pub blocked: Share,
    pub difficult: Share,
    pub step: u32,
}

impl Edition {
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

    pub fn cone_spread(self) -> (u32, u32) {
        match self {
            Edition::Srd5e => (1, 2),
            Edition::Pf2e => (1, 1),
        }
    }

    pub fn feet_per_square(self) -> u32 {
        5
    }

    pub fn band(self, size: Size, cells_per_square: u32) -> u32 {
        (size.levels_halved() * cells_per_square.max(1))
            .div_ceil(2)
            .max(1)
    }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Solid,
    Open,
    Fluid,
}

pub trait BoardView {
    fn cell(&self, at: [i64; 3]) -> Cell;
    fn span(&self) -> [i64; 2];
    fn revision(&self) -> OccupancyRevision;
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
