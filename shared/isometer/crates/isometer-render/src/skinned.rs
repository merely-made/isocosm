// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The skinned rung (hunks plan H11; creature lineages brief §7.1; case
//! 1313): one mesh from a body's part tree whose vertices follow up to four
//! joints, a pose as one matrix per joint, clips sampled from the motor on
//! the CPU, and a glTF writer over the same buffers. The live body pass
//! draws it beside rigid parts ([`crate::LiveBody::skin`]).
//!
//! A joint is a placed part. Its frame sits at the part's pivot in body space,
//! turned by the part's quarter yaw, so every bind transform is exact in f32:
//! at rest each bone is the identity, the weights of a vertex sum to one
//! exactly, and the skinned mesh lands where the rigid parts do.

mod clip;
mod export;
mod mesh;
mod skeleton;
#[cfg(test)]
pub(crate) mod tests;

pub use clip::{Bone, Clip, JointPose, Pose};
pub use export::glb;
pub use mesh::{SkinnedMesh, SkinnedVertex};
pub use skeleton::{Joint, Skeleton};

/// The most joints one skinned body may have: the pass binds one uniform
/// slot of this many bones per body, within WebGL2's 16 KiB uniform floor.
pub const MAX_JOINTS: usize = 128;

/// Weights are whole multiples of `1 / WEIGHT_UNIT`, a power of two, so
/// they and every partial sum are exact in f32 and each vertex's weights add
/// to exactly one.
pub const WEIGHT_UNIT: u32 = 1 << 16;

/// How a body's mesh is weighted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinSettings {
    /// How far, in voxels, a part's surface follows a joined part: a vertex
    /// at distance `d` from a neighbour's box takes it at `1 - d / band`
    /// against its own part's 1. Zero keeps every vertex on its own part.
    pub band: f32,
}

impl Default for SkinSettings {
    fn default() -> Self {
        Self { band: 2.0 }
    }
}

/// Why a skeleton, mesh, pose, clip or export was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinError {
    /// More placed parts than [`MAX_JOINTS`].
    TooManyJoints { joints: usize },
    /// A placement names a part the document lacks, twice, or one whose
    /// attachment chain does not end at a root.
    Unplaced { part: isometer_core::PartId },
    /// A placed parent comes after its child in the placements.
    Order { part: isometer_core::PartId },
    /// A placement's volume has no mesh.
    MissingMesh { part: isometer_core::PartId },
    /// The band is negative or not finite.
    Band,
    /// A pose with the wrong number of joints, or a value not finite, a
    /// rotation not of unit length, or a scale not positive.
    Pose,
    /// No sample times, or times not finite and strictly increasing.
    Times,
    /// A mesh built over another skeleton.
    Mismatch,
}
