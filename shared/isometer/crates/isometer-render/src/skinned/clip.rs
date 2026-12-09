// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Poses and clips. A pose moves each joint away from its rest frame; the
//! bones a pass draws by are each joint's posed frame after its inverse bind.
//! A clip is the motor sampled on the CPU at times the caller picks, read
//! between samples the way glTF's linear sampler reads it.

use glam::{Mat3, Mat4, Quat, Vec3};

use super::skeleton::rigid_inverse;
use super::{Skeleton, SkinError};

/// One joint's motion away from rest, inside its rest frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointPose {
    pub translation: [f32; 3],
    /// A unit quaternion: x, y, z, w.
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl JointPose {
    pub const REST: Self = Self {
        translation: [0.0; 3],
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [1.0; 3],
    };

    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            Vec3::from_array(self.scale),
            Quat::from_array(self.rotation),
            Vec3::from_array(self.translation),
        )
    }

    fn valid(&self) -> bool {
        let finite = self
            .translation
            .iter()
            .chain(&self.rotation)
            .chain(&self.scale)
            .all(|v| v.is_finite());
        finite
            && (Quat::from_array(self.rotation).length() - 1.0).abs() < 1e-3
            && self.scale.iter().all(|s| *s > 0.0)
    }

    fn of(matrix: Mat4) -> Self {
        let (scale, rotation, translation) = matrix.to_scale_rotation_translation();
        Self {
            translation: translation.to_array(),
            rotation: rotation.normalize().to_array(),
            scale: scale.to_array(),
        }
    }
}

/// One joint's skinning matrix: three rows of an affine map from body space
/// at rest to body space posed.
pub type Bone = [[f32; 4]; 3];

fn rows(m: Mat4) -> Bone {
    [0, 1, 2].map(|r| [m.x_axis[r], m.y_axis[r], m.z_axis[r], m.w_axis[r]])
}

/// Every joint's motion, in joint order.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub joints: Vec<JointPose>,
}

impl Pose {
    pub fn rest(skeleton: &Skeleton) -> Self {
        Self {
            joints: vec![JointPose::REST; skeleton.len()],
        }
    }

    fn check(&self, skeleton: &Skeleton) -> Result<(), SkinError> {
        if self.joints.len() != skeleton.len() || !self.joints.iter().all(JointPose::valid) {
            return Err(SkinError::Pose);
        }
        Ok(())
    }

    /// Each joint's posed frame in body space: its parent's frame, then its
    /// rest offset, then this pose.
    pub fn frames(&self, skeleton: &Skeleton) -> Result<Vec<Mat4>, SkinError> {
        self.check(skeleton)?;
        let mut out: Vec<Mat4> = Vec::with_capacity(skeleton.len());
        for (joint, pose) in skeleton.joints.iter().zip(&self.joints) {
            let local = joint.rest * pose.matrix();
            out.push(match joint.parent {
                Some(p) => out[p] * local,
                None => local,
            });
        }
        Ok(out)
    }

    /// The bones the pass draws by; each is exactly the identity at rest.
    pub fn bones(&self, skeleton: &Skeleton) -> Result<Vec<Bone>, SkinError> {
        Ok(self
            .frames(skeleton)?
            .into_iter()
            .zip(&skeleton.joints)
            .map(|(frame, joint)| rows(frame * rigid_inverse(joint.bind)))
            .collect())
    }

    /// The pose that puts each joint's frame at `frames` in body space, as a
    /// solve such as the legs' places parts. A sheared frame takes its
    /// nearest scale, rotation and translation.
    pub fn from_frames(skeleton: &Skeleton, frames: &[Mat4]) -> Result<Self, SkinError> {
        if frames.len() != skeleton.len() || !frames.iter().all(|f| f.is_finite()) {
            return Err(SkinError::Pose);
        }
        let joints = skeleton
            .joints
            .iter()
            .zip(frames)
            .map(|(joint, frame)| {
                let parent = joint.parent.map_or(Mat4::IDENTITY, |p| frames[p]);
                JointPose::of(rigid_inverse(joint.rest) * parent.inverse() * *frame)
            })
            .collect();
        let pose = Self { joints };
        pose.check(skeleton)?;
        Ok(pose)
    }

    /// Each joint's node transform as glTF holds it: the rest offset, then
    /// this pose, as one translation, rotation and scale.
    pub(super) fn nodes(&self, skeleton: &Skeleton) -> Vec<JointPose> {
        skeleton
            .joints
            .iter()
            .zip(&self.joints)
            .map(|(joint, pose)| {
                let turn = Mat3::from_mat4(joint.rest);
                let at = joint.rest.w_axis.truncate() + turn * Vec3::from_array(pose.translation);
                JointPose {
                    translation: at.to_array(),
                    rotation: (Quat::from_mat3(&turn) * Quat::from_array(pose.rotation))
                        .normalize()
                        .to_array(),
                    scale: pose.scale,
                }
            })
            .collect()
    }
}

/// The motor sampled at chosen times.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// Seconds, finite and strictly increasing.
    pub times: Vec<f32>,
    /// One pose per time, rotations normalized.
    pub poses: Vec<Pose>,
}

impl Clip {
    /// Samples `motor` at each of `times`.
    pub fn sample(
        skeleton: &Skeleton,
        times: &[f32],
        mut motor: impl FnMut(f32) -> Pose,
    ) -> Result<Self, SkinError> {
        if times.is_empty()
            || !times.iter().all(|t| t.is_finite())
            || times.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(SkinError::Times);
        }
        let mut poses = Vec::with_capacity(times.len());
        for &t in times {
            let mut pose = motor(t);
            pose.check(skeleton)?;
            for joint in &mut pose.joints {
                joint.rotation = Quat::from_array(joint.rotation).normalize().to_array();
            }
            poses.push(pose);
        }
        Ok(Self {
            times: times.to_vec(),
            poses,
        })
    }

    /// The pose at `t` seconds: translation and scale linear between
    /// samples, rotation spherical, each held past the first and last time.
    pub fn at(&self, t: f32) -> Pose {
        let last = self.times.len() - 1;
        let k = self.times.partition_point(|&s| s <= t);
        if k == 0 {
            return self.poses[0].clone();
        }
        if k > last {
            return self.poses[last].clone();
        }
        if t == self.times[k - 1] {
            return self.poses[k - 1].clone();
        }
        let (a, b) = (&self.poses[k - 1], &self.poses[k]);
        let f = (t - self.times[k - 1]) / (self.times[k] - self.times[k - 1]);
        let lerp = |x: [f32; 3], y: [f32; 3]| {
            (Vec3::from_array(x).lerp(Vec3::from_array(y), f)).to_array()
        };
        Pose {
            joints: a
                .joints
                .iter()
                .zip(&b.joints)
                .map(|(x, y)| JointPose {
                    translation: lerp(x.translation, y.translation),
                    rotation: Quat::from_array(x.rotation)
                        .slerp(Quat::from_array(y.rotation), f)
                        .to_array(),
                    scale: lerp(x.scale, y.scale),
                })
                .collect(),
        }
    }
}
