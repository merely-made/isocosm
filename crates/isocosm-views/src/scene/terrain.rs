use isometer_core::ground::{Ground, MAX_MATERIAL, Terrain};
use isocosm_core::{MapDocument, TileKindId};

use super::overlay::{BoardPalette, Overlays};

pub const VOXELS_PER_TILE: i32 = 5;

pub const VOXELS_PER_STEP: i32 = 2;

pub const SEA_LEVEL: i32 = -VOXELS_PER_STEP;

pub const VOID_SURFACE: i32 = SEA_LEVEL - VOXELS_PER_STEP;

pub fn surface_of(elevation: i32) -> i32 {
    elevation * VOXELS_PER_STEP + VOXELS_PER_STEP - 1
}

pub struct MapTerrain<'a> {
    map: &'a MapDocument,
    extent: i32,
    origin: (i32, i32),
    overlays: Option<&'a Overlays>,
    palette: BoardPalette,
}

impl<'a> MapTerrain<'a> {
    pub fn new(map: &'a MapDocument) -> Self {
        Self::with_overlays(map, None)
    }

    pub fn with_overlays(map: &'a MapDocument, overlays: Option<&'a Overlays>) -> Self {
        let (w, h) = (map.ground.width() as i32, map.ground.height() as i32);
        let origin = (w / 2, h / 2);
        let span = |n: i32, c: i32| {
            (c * VOXELS_PER_TILE)
                .max((n - c) * VOXELS_PER_TILE - 1)
                .max(0)
        };
        let extent = span(w, origin.0).max(span(h, origin.1));
        Self {
            map,
            extent,
            origin,
            overlays,
            palette: BoardPalette::of(map),
        }
    }

    pub fn extent(&self) -> i32 {
        self.extent
    }

    pub fn size(&self) -> (u32, u32) {
        (self.map.ground.width(), self.map.ground.height())
    }

    pub fn column(&self, col: u32, row: u32) -> (i32, i32) {
        (
            (col as i32 - self.origin.0) * VOXELS_PER_TILE,
            (row as i32 - self.origin.1) * VOXELS_PER_TILE,
        )
    }

    pub fn cell(&self, x: i32, z: i32) -> Option<(u32, u32)> {
        let col = x.div_euclid(VOXELS_PER_TILE) + self.origin.0;
        let row = z.div_euclid(VOXELS_PER_TILE) + self.origin.1;
        self.map
            .ground
            .in_bounds(col, row)
            .then_some((col as u32, row as u32))
    }

    pub fn material(&self, x: i32, z: i32, depth: i32) -> u8 {
        let Some((col, row)) = self.cell(x, z) else {
            return 0;
        };
        let Some(kind) = self.map.ground.get(col, row).copied() else {
            return 0;
        };
        let at = (col as i32, row as i32);
        let mut material = material_of(kind);
        if let Some(overlays) = self.overlays {
            if depth == 0 {
                if let Some(tint) = overlays.tint(at) {
                    material = self.palette.tint_material(tint);
                }
            }
            if overlays.dim.contains(&at) {
                material = self.palette.shrouded_material(material);
            }
        }
        material
    }

    pub fn grow(&self) -> Ground {
        Ground::grow_with(self, self.extent, |x, z, depth| self.material(x, z, depth))
    }

    pub fn prop_count(&self) -> usize {
        self.map
            .props
            .iter()
            .filter(|(_, _, kind)| kind.0 != 0)
            .count()
    }
}

impl Terrain for MapTerrain<'_> {
    fn sea_level(&self, _extent: i32) -> i32 {
        SEA_LEVEL
    }

    fn surface(&self, _extent: i32, x: i32, z: i32) -> i32 {
        match self.cell(x, z) {
            Some((col, row)) if self.map.ground.get(col, row).is_some_and(|k| k.0 != 0) => {
                if self
                    .overlays
                    .is_some_and(|o| o.hidden.contains(&(col as i32, row as i32)))
                {
                    return VOID_SURFACE;
                }
                surface_of(self.map.elevation.get(col, row).copied().unwrap_or(0) as i32)
            },
            _ => VOID_SURFACE,
        }
    }
}

pub fn material_of(kind: TileKindId) -> u8 {
    let material = kind.0 as usize + 1;
    debug_assert!(
        material <= MAX_MATERIAL as usize,
        "tile kind {} is past the palette bound",
        kind.0
    );
    material.min(MAX_MATERIAL as usize) as u8
}
