mod clip;
mod export;
mod mesh;
mod skeleton;
#[cfg(test)]
pub(crate) mod tests;

pub use clip::{Bone, Clip, JointPose, Pose};
pub use export::{glb, glb_coloured};
pub use mesh::{SkinnedMesh, SkinnedVertex, is_rigid_shape};
pub use skeleton::{Joint, Skeleton};

pub const MAX_JOINTS: usize = 128;

pub const WEIGHT_UNIT: u32 = 1 << 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinSettings {
    pub band: f32,
}

impl Default for SkinSettings {
    fn default() -> Self {
        Self { band: 2.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinError {
    TooManyJoints { joints: usize },
    Unplaced { part: isometer_core::PartId },
    Order { part: isometer_core::PartId },
    MissingMesh { part: isometer_core::PartId },
    Band,
    Pose,
    Times,
    Mismatch,
}
