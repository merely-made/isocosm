use isometer::{Cutaway, SlabCamera};
use isocosm_core::{IsoGeometry, MapDocument, TileCoord};

use super::MapTerrain;
use super::terrain::{VOXELS_PER_STEP, VOXELS_PER_TILE};

pub const WORLD_PX: f32 = std::f32::consts::SQRT_2 * 16.0 / VOXELS_PER_TILE as f32;

pub const ELEVATION_PX: f32 = WORLD_PX * VOXELS_PER_STEP as f32 * COS_30;

const COS_30: f32 = 0.866_025_4;

const GROUND_TOP: f32 = VOXELS_PER_STEP as f32;

const CELL_CENTRE: f32 = VOXELS_PER_TILE as f32 / 2.0;

pub fn world_px(geo: &IsoGeometry) -> f32 {
    geo.tile_w * std::f32::consts::SQRT_2 / 2.0 / VOXELS_PER_TILE as f32
}

pub fn elevation_px(geo: &IsoGeometry) -> f32 {
    world_px(geo) * VOXELS_PER_STEP as f32 * COS_30
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardWorld {
    origin: (i32, i32),
    extent: i32,
    ceiling: f32,
}

impl BoardWorld {
    pub fn new(map: &MapDocument) -> Self {
        Self::with_tallest(map, tallest(map))
    }

    pub fn with_tallest(map: &MapDocument, tallest: u8) -> Self {
        let terrain = MapTerrain::new(map);
        let (w, h) = (map.ground.width() as i32, map.ground.height() as i32);
        Self {
            origin: (w / 2, h / 2),
            extent: terrain.extent(),
            ceiling: f32::from(tallest) * VOXELS_PER_STEP as f32 + GROUND_TOP,
        }
    }

    pub fn stand(&self, (col, row): TileCoord, elevation: i32) -> [f32; 3] {
        [
            ((col - self.origin.0) * VOXELS_PER_TILE) as f32 + CELL_CENTRE,
            (elevation * VOXELS_PER_STEP) as f32 + GROUND_TOP,
            ((row - self.origin.1) * VOXELS_PER_TILE) as f32 + CELL_CENTRE,
        ]
    }

    pub fn tile_of_voxel(&self, voxel: [i32; 3]) -> TileCoord {
        (
            voxel[0].div_euclid(VOXELS_PER_TILE) + self.origin.0,
            voxel[2].div_euclid(VOXELS_PER_TILE) + self.origin.1,
        )
    }

    pub fn elevation_of_voxel(&self, voxel: [i32; 3]) -> i32 {
        voxel[1].div_euclid(VOXELS_PER_STEP)
    }

    fn ground_point(&self, geo: &IsoGeometry, (x, y): (f32, f32)) -> [f32; 3] {
        let a = x / (geo.tile_w / 2.0);
        let b = y / (geo.tile_h / 2.0);
        let tile = VOXELS_PER_TILE as f32;
        [
            ((a + b) / 2.0 - self.origin.0 as f32) * tile + CELL_CENTRE,
            GROUND_TOP,
            ((b - a) / 2.0 - self.origin.1 as f32) * tile + CELL_CENTRE,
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
        let half_height = pane.1.max(1.0) / (2.0 * world_px(geo));
        let aspect = pane.0.max(1.0) / pane.1.max(1.0);
        let tile = VOXELS_PER_TILE as f32;
        let depth = 4.0 * (self.extent as f32 + self.ceiling + 8.0 * tile);
        let reach = self.extent as f32 + tile;
        let ceiling = match focus {
            Some(focus) => focus_top(focus) + BODY_HEADROOM,
            None => self.ceiling + 4.0 * tile,
        };
        Some(
            SlabCamera::dimetric_2_1(centre, half_height, aspect, depth)?.with_cutaway(Some(
                Cutaway::Bounds {
                    min: [-reach, -2.0 * tile, -reach],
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

const BODY_HEADROOM: f32 = 3.0 * VOXELS_PER_TILE as f32;
