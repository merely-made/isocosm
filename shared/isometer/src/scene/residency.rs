use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ops::Range;

use isometer_core::ground::BRICK;
use isometer_lens::BrickMap;
use isometer_lens::bricks::{AtlasLimits, BrickProjectionRevision};

use super::terrain::{TerrainRefresh, TerrainSource};
use crate::camera::{SlabCamera, SlabWindow};

mod framing;
mod paging;
pub(super) mod body_images;
#[cfg(test)]
mod tests;

pub use framing::{FramedBricks, framed_bricks};
pub use paging::{PagedTerrain, Rebuild, Residency, ResidencySettings, ResidencyStats};

pub const BRICK_BYTES: usize = (BRICK * BRICK * BRICK) as usize;

pub trait BrickSource {
    fn cell_size(&self) -> f32 { 1.0 }
    fn bounds(&self) -> Option<[[i16; 3]; 2]>;

    fn layers(&self, column: [i16; 2]) -> Range<i16>;

    fn fill(&self, key: [i16; 3], out: &mut [u8]);
}
