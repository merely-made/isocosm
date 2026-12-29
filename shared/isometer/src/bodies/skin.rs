use std::collections::{BTreeMap, BTreeSet};

use isometer_core::{BodyDocument, PartId};
use isometer_lens::BrickMap;
use isometer_mesh::{BodyDependencyRevision, BodyMesh};
use isometer_render::live_body::SkinnedPose;
use isometer_render::skinned::{Bone, Skeleton, SkinSettings, SkinnedMesh, is_rigid_shape};

use super::SubjectKey;
use super::motor::{MotorCircuit, MotorInput, MotorState};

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
    pub(super) circuit: MotorCircuit,
}

#[derive(Default)]
pub(super) struct SkinCache {
    pub(super) rigs: BTreeMap<SubjectKey, CachedRig>,
    pub(super) motors: BTreeMap<SubjectKey, MotorState>,
    pub(super) frame_bones: BTreeMap<SubjectKey, Vec<Bone>>,
    pub(super) enabled: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct MotorFrameCounts {
    pub posed_joints: usize,
    pub foot_contacts: usize,
    pub planted_contacts: usize,
    pub swinging_contacts: usize,
}

impl SkinCache {
    pub(super) fn new() -> Self {
        Self {
            rigs: BTreeMap::new(),
            motors: BTreeMap::new(),
            frame_bones: BTreeMap::new(),
            enabled: true,
        }
    }

    pub(super) fn clear(&mut self) {
        self.rigs.clear();
        self.motors.clear();
        self.frame_bones.clear();
    }

    pub(super) fn clear_frame(&mut self) {
        self.frame_bones.clear();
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
            let circuit = MotorCircuit::of(doc, &skeleton);
            self.rigs.insert(
                subject,
                CachedRig {
                    revision,
                    rigid_mask,
                    skeleton,
                    mesh,
                    circuit,
                },
            );
        }
        self.rigs.get(&subject)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_body(
        &mut self,
        subject: SubjectKey,
        revision: BodyDependencyRevision,
        doc: &BodyDocument,
        body_mesh: &BodyMesh,
        origin: [f32; 3],
        scale: f32,
        yaw_radians: f32,
        motion: BodyMotion,
        terrain: Option<(&BrickMap, f32)>,
    ) -> MotorFrameCounts {
        let active_motion =
            motion.motion_seed != 0 || motion.time_seconds != 0.0 || motion.walk_phase.is_some() || motion.walk_amplitude > 0.0;
        if !active_motion {
            return MotorFrameCounts::default();
        }
        if self.prepare(subject, revision, doc, body_mesh, None).is_none() {
            return MotorFrameCounts::default();
        }
        let Some(rig) = self.rigs.get(&subject) else {
            return MotorFrameCounts::default();
        };
        let motor = self.motors.entry(subject).or_default();
        let Some(bones) = motor.evaluate(
            &rig.circuit,
            &rig.skeleton,
            revision.0,
            MotorInput {
                origin,
                scale,
                yaw_radians,
                motion_seed: motion.motion_seed,
                time_seconds: motion.time_seconds,
                walk_phase: motion.walk_phase,
                walk_amplitude: motion.walk_amplitude,
            },
            terrain,
        ) else {
            return MotorFrameCounts::default();
        };
        let mut counts = MotorFrameCounts {
            posed_joints: bones.len(),
            ..Default::default()
        };
        for c in motor.contacts() {
            counts.foot_contacts += 1;
            if c.planted {
                counts.planted_contacts += 1;
            } else {
                counts.swinging_contacts += 1;
            }
        }
        self.frame_bones.insert(subject, bones);
        counts
    }

    pub(super) fn skin_pose(&self, subject: SubjectKey) -> Option<SkinnedPose<'_>> {
        let rig = self.rigs.get(&subject)?;
        let bones = self.frame_bones.get(&subject)?;
        Some(SkinnedPose {
            mesh: &rig.mesh,
            bones,
        })
    }
}
