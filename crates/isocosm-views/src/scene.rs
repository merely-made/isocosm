mod board;
mod columns;
mod ground;
mod overlay;
mod pick;
mod site;
mod terrain;
mod tokens;
mod view;
mod world;

#[cfg(test)]
mod band_tests;
#[cfg(test)]
mod columns_tests;
#[cfg(test)]
mod cost_tests;
#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod harness;
#[cfg(test)]
mod paging_tests;
#[cfg(test)]
mod parity_tests;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod terrain_tests;
#[cfg(test)]
mod view_tests;
#[cfg(test)]
mod world_tests;

pub(crate) use board::Leaf;
pub use board::{BOARD_SCENE_LEAF_KEY, BoardBodyQuality, BoardPick, BoardProducer, BoardSource};
pub use columns::{BoardBricks, ColumnChange, TileColumns};
pub use ground::{BoardGround, GroundCost, RESIDENCY_MARGIN};
pub use isometer::hybrid::HybridStats as BoardHybridStats;
pub use isometer::ResidencySettings;
pub use overlay::{BoardPalette, Overlays, Tint, terrain_palette};
pub use pick::ScenePick;
pub use site::{SiteCells, SiteColumns};
pub use terrain::{
    MapTerrain, SEA_LEVEL, VOID_SURFACE, VOXELS_PER_STEP, VOXELS_PER_TILE, material_of, surface_of,
};
pub use tokens::{TokenBodies, owner_tint, yaw_of};
pub use view::{BoardHandle, BoardView};
pub use world::{BoardWorld, ELEVATION_PX, WORLD_PX, elevation_px, focus_top, world_px};
