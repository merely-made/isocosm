use super::HybridPolicy;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HybridSettings {
    pub policy: HybridPolicy,
    pub resolution: u32,
    pub max_resident_bytes: u64,
    pub max_refreshes: u32,
    pub transition_frames: u32,
    pub light_step: f32,
    pub starved_frames: u32,
}

impl HybridSettings {
    pub const fn new(
        policy: HybridPolicy,
        resolution: u32,
        max_resident_bytes: u64,
        max_refreshes: u32,
    ) -> Self {
        Self {
            policy,
            resolution,
            max_resident_bytes,
            max_refreshes,
            transition_frames: 8,
            light_step: 0.0,
            starved_frames: 60,
        }
    }

    pub const fn with_transition_frames(mut self, frames: u32) -> Self {
        self.transition_frames = frames;
        self
    }

    pub const fn with_light_step(mut self, step: f32) -> Self {
        self.light_step = step;
        self
    }

    pub const fn with_starved_frames(mut self, frames: u32) -> Self {
        self.starved_frames = frames;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HybridStats {
    pub retained_bytes: u64,
    pub capacity: u32,
    pub resident_slots: u32,
    pub hits: u32,
    pub misses: u32,
    pub refreshes: u32,
    pub bake_upload_bytes: u64,
    pub sprite_instance_upload_bytes: u64,
    pub sprite_instance_buffer_bytes: u64,
    pub bake_mesh_bytes: u64,
    pub evictions: u32,
    pub sprite_bodies: u32,
    pub transition_bodies: u32,
    pub live_fallbacks: u32,
    pub retiring_bytes: u64,
    pub light_stamp: u64,
    pub starved_bodies: u32,
}
