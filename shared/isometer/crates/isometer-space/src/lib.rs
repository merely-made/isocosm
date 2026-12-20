pub mod board;
pub mod border;
pub mod cells;
pub mod edit;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixture;
pub mod hunks;
pub mod lift;
pub mod places;
pub mod store;
pub mod table;
pub mod volume;

use serde::{Deserialize, Serialize};

pub use edit::{Edit, Op, Shape};
pub use lift::{CHUNK, Chunk, CornerKey, EdgeProfile, Lattice, Materials, SPANS, fading};

pub type SiteId = u64;

pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footprint {
    pub sides: u8,
    pub side: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Border {
    pub side: u8,
    pub enters: u8,
    pub flipped: bool,
}

pub trait Atlas {
    fn seed(&self) -> u64;
    fn footprint(&self) -> Footprint;
    fn sites(&self) -> Vec<SiteId>;
    fn terrain_seed(&self, site: SiteId) -> Result<u64>;
    fn elevation(&self, site: SiteId) -> Result<i64>;
    fn relief(&self, site: SiteId) -> Result<i64>;
    fn water(&self, site: SiteId) -> Result<i64>;
    fn border(&self, site: SiteId, side: u8) -> Option<(SiteId, Border)>;
    fn materials(&self) -> Result<Materials>;

    fn content(&self, _at: isometer_core::VolumeRef) -> Option<&isometer_core::hunk::HunkContent> {
        None
    }

    fn hunks(&self, _site: SiteId) -> Result<Vec<isometer_core::hunk::Hunk>> {
        Ok(Vec::new())
    }

    fn corner_class(&self, site: SiteId, corner: u8) -> Vec<CornerKey> {
        lift::corner_class(self, site, corner)
    }

    fn corner_height(&self, site: SiteId, corner: u8) -> Result<i64> {
        lift::corner_height(self, site, corner)
    }

    fn edge_profile(&self, site: SiteId, side: u8) -> Result<EdgeProfile> {
        lift::edge_profile(self, site, side)
    }

    fn border_height(&self, site: SiteId, side: u8, t: u64) -> Result<i64> {
        lift::border_height(self, site, side, t)
    }

    fn lattice(&self, site: SiteId) -> Result<Lattice> {
        lift::lattice_with(self, site, fading, true)
    }

    fn lattice_with(
        &self,
        site: SiteId,
        window: impl Fn(u32) -> i64,
        corrected: bool,
    ) -> Result<Lattice>
    where
        Self: Sized,
    {
        lift::lattice_with(self, site, window, corrected)
    }

    fn chunks(&self, level: u8) -> u32 {
        lift::chunks(self, level)
    }

    fn lift(&self, site: SiteId, level: u8, at: [u32; 2]) -> Result<Chunk> {
        lift::chunk(self, site, level, at)
    }

    fn spans(&self, site: SiteId, side: u8, climb: places::Climb) -> Result<Vec<border::Span>> {
        border::spans(self, site, side, climb)
    }

    fn lift_edited(
        &self,
        site: SiteId,
        level: u8,
        at: [u32; 2],
        edits: &[(SiteId, Edit)],
    ) -> Result<Chunk>
    where
        Self: Sized,
    {
        edit::lift_edited(self, site, level, at, edits)
    }
}

pub fn draw(seed: u64, domain: &str, values: &[u64]) -> u64 {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(seed.to_le_bytes());
    hash.update((domain.len() as u64).to_le_bytes());
    hash.update(domain.as_bytes());
    for value in values {
        hash.update(value.to_le_bytes());
    }
    u64::from_le_bytes(hash.finalize()[..8].try_into().unwrap())
}
