mod body;
pub mod bricks;
pub mod critter;
mod far_faces;
pub mod maps;
mod page_tracer;
mod renderer;
mod scene;
mod tracer;

#[cfg(test)]
#[path = "tracer_tests/limits.rs"]
mod limits_tests;
#[cfg(test)]
mod netrender_tests;
#[cfg(test)]
#[path = "tracer_tests/terrain.rs"]
mod terrain_tests;
#[cfg(test)]
mod test_gpu;
#[cfg(test)]
mod tracer_tests;

pub use body::{BodyLensProjection, BodyPlacement, BodyProjectionError, BodyRevision, LensPart};
pub use bricks::{
    AtlasLimits, BrickMap, BrickMapError, BrickProjectionRevision, BrickRayError, BrickRayHit,
};
pub use far_faces::FarFacePass;
pub use page_tracer::PageTracer;
pub use renderer::{
    Capture, DirtyRect, FRAME_FORMAT, FrameDiagnostics, FrameInput, Lens, LensError, MapChange,
    MapRevision,
};
pub use scene::{LensScene, SceneCodecError};
pub use tracer::{
    ATLAS_BUDGET_BYTES, AtlasSource, BrickCapture, BrickChange, BrickDiagnostics, BrickFrameInput,
    BrickRevision, BrickTraceError, BrickTracer, LeasedAtlas, LightBlock, LightError, PointLight,
    SightlineCut, SlabWall, TraceCamera, fixed_light,
};
pub use tracer::{Ambient, LIGHT_BLOCK_WGSL, Sun};

pub const MAX_CAPSULES: usize = 256;

pub const MAX_ROSTER: usize = 40;

pub const MAX_ROSTER_CAPSULES: usize = 11;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Grade {
    pub fog: [f32; 3],
    pub fog_start: f32,
    pub palette_len: u32,
    pub dither: f32,
    pub fog_bands: f32,
    pub downscale: u32,
}

pub const MAX_TERRAIN_MATERIALS: usize = 64;

/// Optional, purely visual treatments for a terrain hit. The discriminants
/// occupy the spare lane of each GPU palette entry (see surface.wgsl).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surface {
    #[default]
    Plain = 0,
    Meadow = 1,
    Water = 2,
    Stone = 3,
    Timber = 4,
    Foliage = 5,
    Tile = 6,
    Earth = 7,
    Brick = 8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TerrainPalette {
    colours: Vec<[f32; 3]>,
    #[serde(default)]
    surfaces: Vec<Surface>,
    #[serde(default)]
    origin: [u8; 3],
    #[serde(default)]
    grid: [u32; 3],
}

impl TerrainPalette {
    pub fn new(colours: impl IntoIterator<Item = [f32; 3]>) -> Self {
        let mut colours: Vec<[f32; 3]> = colours.into_iter().collect();
        debug_assert!(
            colours.len() <= MAX_TERRAIN_MATERIALS,
            "a terrain palette holds {MAX_TERRAIN_MATERIALS} colours, not {}",
            colours.len()
        );
        colours.truncate(MAX_TERRAIN_MATERIALS);
        Self { colours, ..Self::default() }
    }

    /// Reduce before converting to floats, including for negative map windows.
    pub fn with_surfaces(mut self, origin: [i64; 3], surfaces: impl IntoIterator<Item = Surface>) -> Self {
        self.origin = origin.map(|v| v.rem_euclid(256) as u8);
        self.surfaces = surfaces.into_iter().take(self.len()).collect();
        self
    }

    /// A tactical checker is a surface cue, not a second material.
    /// Store two squares of phase so moving a window across zero keeps parity.
    pub fn with_grid(mut self, origin:[i64;3], spacing:u32)->Self {
        let period=i64::from(spacing.max(1))*2;
        self.grid=[spacing,origin[0].rem_euclid(period) as u32,origin[2].rem_euclid(period) as u32];
        self
    }

    pub fn grid(&self) -> [u32; 3] { self.grid }

    pub fn with_material(mut self, material: u8, colour: [f32; 3]) -> Self {
        let index = material as usize;
        debug_assert!(
            index < MAX_TERRAIN_MATERIALS,
            "material {material} is past the palette bound"
        );
        if index >= MAX_TERRAIN_MATERIALS {
            return self;
        }
        let unknown = self.colours.first().copied().unwrap_or_default();
        while self.colours.len() <= index {
            self.colours.push(unknown);
        }
        self.colours[index] = colour;
        self
    }

    pub fn len(&self) -> usize {
        self.colours.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colours.is_empty()
    }

    pub fn colours(&self) -> &[[f32; 3]] {
        &self.colours
    }

    pub fn surfaces(&self) -> &[Surface] {
        &self.surfaces
    }

    pub fn surface(&self, material: u8) -> Surface {
        self.surfaces
            .get(material as usize)
            .copied()
            .unwrap_or(Surface::Plain)
    }

    pub fn origin(&self) -> [u8; 3] {
        self.origin
    }

    pub fn has_surfaces(&self) -> bool {
        self.surfaces.iter().any(|&s| s != Surface::Plain)
    }

    pub fn water_mask(&self) -> u64 {
        let mut mask = 0u64;
        for (i, &s) in self.surfaces.iter().enumerate().take(64) {
            if s == Surface::Water {
                mask |= 1u64 << i;
            }
        }
        mask
    }

    pub fn colour(&self, material: u8) -> Option<[f32; 3]> {
        self.colours
            .get(material as usize)
            .or_else(|| self.colours.first())
            .copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TerrainAppearance {
    pub soil: [f32; 3],
    pub rock: [f32; 3],
    pub unknown: [f32; 3],
    pub sky: [f32; 3],
    pub underground: [f32; 3],
    pub section_centre: [f32; 3],
    pub clearing_y: f32,
}

impl Grade {
    pub fn retro(palette_len: u32) -> Self {
        Self {
            fog: [0.66, 0.66, 0.72],
            fog_start: 0.35,
            palette_len,
            dither: 0.10,
            fog_bands: 6.0,
            downscale: 4,
        }
    }

    pub fn clay() -> Self {
        Self {
            fog: [0.72, 0.74, 0.80],
            fog_start: 0.45,
            palette_len: 0,
            dither: 0.0,
            fog_bands: 0.0,
            downscale: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Flight {
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    pub far: f32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CritterPose {
    pub capsules: Vec<critter::Capsule>,
    pub eyes: [[f32; 4]; 2],
    pub bounds_centre: [f32; 3],
    pub bounds_radius: f32,
    pub tint: [f32; 3],
}

impl CritterPose {
    pub fn from_capsules(
        capsules: Vec<critter::Capsule>,
        eyes: [[f32; 4]; 2],
        tint: [f32; 3],
    ) -> Self {
        let mut centre = [0.0f32; 3];
        for capsule in &capsules {
            for (axis, value) in centre.iter_mut().enumerate() {
                *value += (capsule.a[axis] + capsule.b[axis]) * 0.5;
            }
        }
        let n = capsules.len().max(1) as f32;
        for value in &mut centre {
            *value /= n;
        }
        let bounds_radius = capsules
            .iter()
            .flat_map(|c| [(c.a, c.ra), (c.b, c.rb)])
            .map(|(at, r)| {
                let d = [at[0] - centre[0], at[1] - centre[1], at[2] - centre[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() + r
            })
            .fold(0.0, f32::max)
            + 1.0;
        Self {
            capsules,
            eyes,
            bounds_centre: centre,
            bounds_radius,
            tint,
        }
    }

    pub fn from_body(
        body: &critter::Body,
        ground: impl Fn(f32, f32) -> f32,
        tint: [f32; 3],
    ) -> Self {
        let capsules = body.capsules(ground);
        Self::from_capsules(capsules, body.eyes(), tint)
    }
}
