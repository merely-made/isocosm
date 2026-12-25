use isometer::{Cutaway, SlabCamera};
use isocosm_core::{IsoGeometry, MapDocument, TileCoord};

use super::{MapTerrain, SiteCells};
use super::terrain::{VOXELS_PER_STEP, VOXELS_PER_TILE};

pub const WORLD_PX: f32 = std::f32::consts::SQRT_2 * 16.0 / VOXELS_PER_TILE as f32;

pub const ELEVATION_PX: f32 = WORLD_PX * VOXELS_PER_STEP as f32 * COS_30;

const COS_30: f32 = 0.866_025_4;

const GROUND_TOP: f32 = VOXELS_PER_STEP as f32;

pub fn world_px(geo: &IsoGeometry) -> f32 {
    px_of(geo, VOXELS_PER_TILE)
}

fn px_of(geo: &IsoGeometry, tile: i32) -> f32 {
    geo.tile_w * std::f32::consts::SQRT_2 / 2.0 / tile as f32
}

pub fn elevation_px(geo: &IsoGeometry) -> f32 {
    world_px(geo) * VOXELS_PER_STEP as f32 * COS_30
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardWorld {
    corner: (i32, i32),
    tile: i32,
    step: i32,
    base: i32,
    floor: f32,
    extent: i32,
    ceiling: f32,
}

impl BoardWorld {
    pub fn new(map: &MapDocument) -> Self {
        Self::with_tallest(map, tallest(map))
    }

    pub fn with_tallest(map: &MapDocument, tallest: u8) -> Self {
        let terrain = MapTerrain::new(map);
        Self {
            corner: terrain.column(0, 0),
            tile: VOXELS_PER_TILE,
            step: VOXELS_PER_STEP,
            base: VOXELS_PER_STEP,
            floor: -2.0 * VOXELS_PER_TILE as f32,
            extent: terrain.extent(),
            ceiling: f32::from(tallest) * VOXELS_PER_STEP as f32 + GROUND_TOP,
        }
    }

    pub fn of_site(cells: &SiteCells) -> Self {
        let ([x, z], [columns, rows], tile) = (cells.corner(), cells.size(), cells.tile());
        Self {
            corner: (x, z),
            tile,
            step: cells.step(),
            base: cells.base(),
            floor: cells.bottom() as f32,
            extent: [x, z, x + columns * tile, z + rows * tile].into_iter().map(i32::abs).max().unwrap_or(tile),
            ceiling: cells.ceiling() as f32,
        }
    }

    pub fn tile(&self) -> i32 {
        self.tile
    }

    pub fn stand(&self, (col, row): TileCoord, elevation: i32) -> [f32; 3] {
        let centre = self.tile as f32 / 2.0;
        [
            (self.corner.0 + col * self.tile) as f32 + centre,
            (self.base + elevation * self.step) as f32,
            (self.corner.1 + row * self.tile) as f32 + centre,
        ]
    }

    pub fn tile_of_voxel(&self, voxel: [i32; 3]) -> TileCoord {
        (
            (voxel[0] - self.corner.0).div_euclid(self.tile),
            (voxel[2] - self.corner.1).div_euclid(self.tile),
        )
    }

    pub fn elevation_of_voxel(&self, voxel: [i32; 3]) -> i32 {
        (voxel[1] + self.step - self.base).div_euclid(self.step)
    }

    fn ground_point(&self, geo: &IsoGeometry, (x, y): (f32, f32)) -> [f32; 3] {
        let a = x / (geo.tile_w / 2.0);
        let b = y / (geo.tile_h / 2.0);
        let tile = self.tile as f32;
        [
            (a + b) / 2.0 * tile + self.corner.0 as f32 + tile / 2.0,
            self.base as f32,
            (b - a) / 2.0 * tile + self.corner.1 as f32 + tile / 2.0,
        ]
    }

    pub fn camera(
        &self,
        geo: &IsoGeometry,
        camera: (f32, f32),
        pane: (f32, f32),
        focus: Option<i32>,
    ) -> Option<SlabCamera> {
        let centre = self.ground_point(geo, (pane.0 / 2.0 - camera.0, pane.1 / 2.0 - camera.1));
        let half_height = pane.1.max(1.0) / (2.0 * px_of(geo, self.tile));
        let aspect = pane.0.max(1.0) / pane.1.max(1.0);
        let tile = self.tile as f32;
        let depth = 4.0 * (self.extent as f32 + self.ceiling + 8.0 * tile);
        let reach = self.extent as f32 + tile;
        let ceiling = match focus {
            Some(focus) => (self.base + focus * self.step) as f32 + BODY_HEADROOM * tile,
            None => self.ceiling + 4.0 * tile,
        };
        Some(
            SlabCamera::dimetric_2_1(centre, half_height, aspect, depth)?.with_cutaway(Some(
                Cutaway::Bounds {
                    min: [-reach, self.floor, -reach],
                    max: [reach, ceiling, reach],
                },
            )),
        )
    }
}

pub fn tallest(map: &MapDocument) -> u8 {
    map.elevation.iter().map(|(_, _, e)| *e).max().unwrap_or(0)
}

pub fn focus_top(elevation: i32) -> f32 {
    (elevation * VOXELS_PER_STEP) as f32 + GROUND_TOP
}

const BODY_HEADROOM: f32 = 3.0;
