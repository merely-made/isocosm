use bytemuck::{Pod, Zeroable};

use super::ClipSlab;
use crate::light::LIGHT_LEN;

pub use isometer_core::BodyDisplay;

pub(super) fn lane(display: BodyDisplay) -> f32 {
    match display {
        BodyDisplay::Srgb => 0.0,
        BodyDisplay::NeutralGamma22 => 1.0,
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct FrameUniform {
    clip_from_world: [[f32; 4]; 4],
    slab_normal_min: [f32; 4],
    slab_max_enabled: [f32; 4],
    bounds_min: [f32; 4],
    bounds_max: [f32; 4],
    light: [[f32; 4]; LIGHT_LEN],
}

impl FrameUniform {
    pub(super) fn new(
        clip_from_world: [[f32; 4]; 4],
        clip_slab: Option<ClipSlab>,
        light: Option<&[[f32; 4]; LIGHT_LEN]>,
    ) -> Self {
        let slab = clip_slab.unwrap_or(ClipSlab::new([0.0; 3], 0.0, 0.0));
        Self {
            clip_from_world,
            bounds_min: slab
                .bounds
                .map_or([0.0; 4], |(min, _)| [min[0], min[1], min[2], 1.0]),
            bounds_max: slab
                .bounds
                .map_or([0.0; 4], |(_, max)| [max[0], max[1], max[2], 0.0]),
            slab_normal_min: [slab.normal[0], slab.normal[1], slab.normal[2], slab.min],
            slab_max_enabled: [
                slab.max,
                if light.is_some() { 1.0 } else { 0.0 },
                0.0,
                if clip_slab.is_some() { 1.0 } else { 0.0 },
            ],
            light: light.copied().unwrap_or([[0.0; 4]; LIGHT_LEN]),
        }
    }
}
