use glam::{Mat3, Mat4, Quat, Vec3};

use super::skeleton::rigid_inverse;
use super::{Skeleton, SkinError};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointPose {
    pub translation: [f32; 3],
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

pub type Bone = [[f32; 4]; 3];

fn rows(m: Mat4) -> Bone {
    [0, 1, 2].map(|r| [m.x_axis[r], m.y_axis[r], m.z_axis[r], m.w_axis[r]])
}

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

    pub fn bones(&self, skeleton: &Skeleton) -> Result<Vec<Bone>, SkinError> {
        Ok(self
            .frames(skeleton)?
            .into_iter()
            .zip(&skeleton.joints)
            .map(|(frame, joint)| rows(frame * rigid_inverse(joint.bind)))
            .collect())
    }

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

#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub times: Vec<f32>,
    pub poses: Vec<Pose>,
}

impl Clip {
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
