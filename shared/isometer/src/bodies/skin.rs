use std::collections::{BTreeMap, BTreeSet};

use isometer_core::{BodyDocument, PartId};
use isometer_mesh::{BodyDependencyRevision, BodyMesh};
use isometer_render::live_body::SkinnedPose;
use isometer_render::skinned::{Bone, JointPose, Pose, Skeleton, SkinSettings, SkinnedMesh, is_rigid_shape};

use super::SubjectKey;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyMotion {
    pub motion_seed: u64,
    pub time_seconds: f32,
    pub walk_phase: Option<f32>,
    pub walk_amplitude: f32,
}

pub(super) struct CachedRig {
    pub(super) revision: BodyDependencyRevision,
    pub(super) rigid_mask: u64,
    pub(super) skeleton: Skeleton,
    pub(super) mesh: SkinnedMesh,
}

#[derive(Default)]
pub(super) struct SkinCache {
    pub(super) rigs: BTreeMap<SubjectKey, CachedRig>,
    pub(super) enabled: bool,
}

impl SkinCache {
    pub(super) fn new() -> Self {
        Self {
            rigs: BTreeMap::new(),
            enabled: true,
        }
    }

    pub(super) fn clear(&mut self) {
        self.rigs.clear();
    }

    pub(super) fn prepare(
        &mut self,
        subject: SubjectKey,
        revision: BodyDependencyRevision,
        doc: &BodyDocument,
        body_mesh: &BodyMesh,
        rigid_override: Option<&BTreeSet<PartId>>,
    ) -> Option<&CachedRig> {
        if !self.enabled || body_mesh.placements.len() < 2 {
            return None;
        }
        let mut rigid = BTreeSet::new();
        for placement in &body_mesh.placements {
            let auto_rigid = doc
                .part(placement.part)
                .is_some_and(|p| is_rigid_shape(&p.shape));
            let explicit = rigid_override.is_some_and(|set| set.contains(&placement.part));
            if auto_rigid || explicit {
                rigid.insert(placement.part);
            }
        }
        let rigid_mask = rigid
            .iter()
            .fold(0u64, |acc, p| acc ^ (1u64 << (p.0 & 63)).wrapping_mul(0x9e37_79b9_7f4a_7c15));

        let valid = self
            .rigs
            .get(&subject)
            .is_some_and(|r| r.revision == revision && r.rigid_mask == rigid_mask);
        if !valid {
            let skeleton = Skeleton::of(doc, body_mesh).ok()?;
            let mesh = SkinnedMesh::build_with_rigid(
                &skeleton,
                body_mesh,
                SkinSettings::default(),
                &rigid,
            )
            .ok()?;
            self.rigs.insert(
                subject,
                CachedRig {
                    revision,
                    rigid_mask,
                    skeleton,
                    mesh,
                },
            );
        }
        self.rigs.get(&subject)
    }

    pub(super) fn pose_bones(rig: &CachedRig, motion: BodyMotion) -> Option<Vec<Bone>> {
        let mut pose = Pose::rest(&rig.skeleton);
        let seed_phase = ((motion.motion_seed >> 8) & 0xffff) as f32 / 65536.0 * std::f32::consts::TAU;
        let cadence = 0.85 + (((motion.motion_seed >> 24) & 0xff) as f32 / 255.0) * 0.45;
        let idle_t = motion.time_seconds * cadence + seed_phase;
        let breath = idle_t.sin() * 0.025;
        let head_sway = (idle_t * 0.47).sin() * 0.04;
        let walk_amp = motion.walk_amplitude.clamp(0.0, 1.0);
        let walk_t = motion.walk_phase.map(|p| p * std::f32::consts::TAU);

        for idx in 0..rig.skeleton.joints.len() {
            if idx == 0 {
                // Root breathing subtly expands torso pitch without moving planted soles or root (case 1300).
                pose.joints[idx] = JointPose {
                    translation: [0.0; 3],
                    rotation: quat_yxz(0.0, breath * 0.6, 0.0),
                    scale: [1.0, 1.0 + breath * 0.4, 1.0],
                };
                continue;
            }
            let pitch = match walk_t {
                Some(t) if walk_amp > 0.0 => {
                    let sign = if idx % 2 == 1 { 1.0 } else { -1.0 };
                    let swing = (t + if idx >= 4 { std::f32::consts::PI } else { 0.0 }).sin();
                    swing * 0.28 * walk_amp * sign
                }
                _ => 0.0,
            };
            let yaw = if idx == 1 {
                head_sway
            } else {
                walk_t.map_or(0.0, |t| (t * 0.5).cos() * 0.04 * walk_amp)
            };
            let roll = if idx == 1 {
                0.0
            } else {
                breath * 0.4 * if idx % 2 == 1 { 1.0 } else { -1.0 }
            };
            pose.joints[idx] = JointPose {
                translation: [0.0; 3],
                rotation: quat_yxz(yaw, pitch, roll),
                scale: [1.0; 3],
            };
        }
        pose.bones(&rig.skeleton).ok()
    }

    pub(super) fn pose_ref<'a>(rig: &'a CachedRig, bones: &'a [Bone]) -> SkinnedPose<'a> {
        SkinnedPose {
            mesh: &rig.mesh,
            bones,
        }
    }
}

fn quat_yxz(yaw: f32, pitch: f32, roll: f32) -> [f32; 4] {
    let (sy, cy) = (yaw * 0.5).sin_cos();
    let (sp, cp) = (pitch * 0.5).sin_cos();
    let (sr, cr) = (roll * 0.5).sin_cos();
    let q = [
        cy * sp * cr + sy * cp * sr,
        sy * cp * cr - cy * sp * sr,
        cy * cp * sr - sy * sp * cr,
        cy * cp * cr + sy * sp * sr,
    ];
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-6);
    q.map(|c| c / len)
}
