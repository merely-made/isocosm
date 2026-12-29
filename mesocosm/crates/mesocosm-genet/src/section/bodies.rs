use std::num::NonZeroU64;

use isometer::hybrid::{HybridPolicy, HybridSettings};
use isometer::lens::{BodyLensProjection, BodyPlacement, CritterPose, MAX_ROSTER};
use isometer::{BodyFrameStats, Pose, SceneBody, SubjectKey};

use super::{PlacedBody, SiteScene};

mod materials;
pub(crate) use materials::{body_volumes, skin_parts};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyMode {
    #[default]
    Voxels,
    Hybrid,
}

impl BodyMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "voxels" => Some(Self::Voxels),
            "hybrid" => Some(Self::Hybrid),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Voxels => "voxels",
            Self::Hybrid => "hybrid",
        }
    }

    pub(super) fn hybrid_settings(self) -> Option<HybridSettings> {
        if self != Self::Hybrid {
            return None;
        }
        let policy = HybridPolicy::new(
            [[10.0, 14.0], [18.0, 22.0], [30.0, 42.0]],
            [12, 4, 2].map(|frames| NonZeroU64::new(frames).unwrap()),
        )
        .expect("Mesocosm hybrid bands and periods are ordered");
        Some(HybridSettings::new(policy, 24, 8 * 1024 * 1024, 8))
    }
}

pub(super) fn yaw_radians(yaw: isometer::core::Yaw) -> f32 {
    use isometer::core::Yaw;
    let turns = match yaw {
        Yaw::Zero => 0,
        Yaw::Quarter => 1,
        Yaw::Half => 2,
        Yaw::ThreeQuarter => 3,
    };
    turns as f32 * std::f32::consts::FRAC_PI_2
}

fn rotate_pose(pose: &mut CritterPose, root: [f32; 3], yaw: f32) {
    if yaw == 0.0 {
        return;
    }
    let (sin, cos) = yaw.sin_cos();
    let rotate = |at: [f32; 3]| {
        let [x, y, z] = [0, 1, 2].map(|i| at[i] - root[i]);
        [
            root[0] + x * cos + z * sin,
            root[1] + y,
            root[2] - x * sin + z * cos,
        ]
    };
    for capsule in &mut pose.capsules {
        capsule.a = rotate(capsule.a);
        capsule.b = rotate(capsule.b);
    }
    for eye in &mut pose.eyes {
        let at = rotate([eye[0], eye[1], eye[2]]);
        eye[..3].copy_from_slice(&at);
    }
    pose.bounds_centre = rotate(pose.bounds_centre);
}

pub const DEFAULT_BODY_BUDGET: usize = MAX_ROSTER + 1;

pub const DEFAULT_LIGHT_STEP: f32 = 1.0 / 32.0;

pub(super) struct HostBodies {
    pub scale: f32,
    pub fallback: Vec<CritterPose>,
    pub played_fallback: Option<CritterPose>,
    pub examined: Vec<u64>,
    pub inspecting: Option<u64>,
    pub light_step: f32,
    pub display: isometer::BodyDisplay,
}

impl HostBodies {
    pub fn new() -> Self {
        Self {
            scale: 1.0,
            fallback: Vec::new(),
            played_fallback: None,
            examined: Vec::new(),
            inspecting: None,
            light_step: DEFAULT_LIGHT_STEP,
            display: isometer::BodyDisplay::Srgb,
        }
    }

    pub fn scene_body<'a>(&self, body: &'a PlacedBody, played: Option<u64>) -> SceneBody<'a> {
        SceneBody {
            subject: SubjectKey(body.id),
            document: &body.document,
            pose: Pose {
                position: body.at.map(|v| v as f32),
                yaw_radians: body
                    .physical
                    .as_ref()
                    .map_or(0.0, |p| yaw_radians(p.yaw)),
            },
            scale: self.scale / isometer::SKIN_GRAIN as f32,
            grounded: body.physical.is_none(),
            tint: body.tint.map(|v| 0.9 + 0.1 * v),
            materials: if self.inspecting==Some(body.id) { &body.materials } else { &[] },
            always_visible: Some(body.id) == played,
            damage: &[],
        }
    }

    pub fn add_fallback(&mut self, body: &SceneBody<'_>, stats: &mut BodyFrameStats) {
        let at = body.origin();
        let played = body.always_visible;
        let placement = BodyPlacement {
            ground: [
                at[0],
                at[1] + body.document.aabb().min[1] as f32 * body.scale,
                at[2],
            ],
            scale: body.scale,
            tint: body.tint,
        };
        match BodyLensProjection::project_truncated(body.document, placement) {
            Ok((mut projected, dropped)) if played || self.fallback.len() < MAX_ROSTER => {
                rotate_pose(
                    &mut projected.pose,
                    body.origin(),
                    body.pose.yaw_radians,
                );
                stats.fallback_bodies += 1;
                stats.controlled_drawn |= played;
                stats.fallback_parts_dropped += dropped;
                if played {
                    self.played_fallback = Some(projected.pose);
                } else {
                    stats.fallback_parts_dropped += projected
                        .pose
                        .capsules
                        .len()
                        .saturating_sub(isometer::lens::MAX_ROSTER_CAPSULES);
                    self.fallback.push(projected.pose);
                }
            },
            _ => stats.omitted_bodies += 1,
        }
    }
}

impl super::Section {
    pub fn set_light_step(&mut self, step: f32) {
        self.host_bodies.light_step = step;
    }

    pub fn set_body_display(&mut self, display: isometer::BodyDisplay) {
        self.host_bodies.display = display;
    }

    pub(super) fn register_palettes(&mut self, scene: &SiteScene) {
        let layer = self.scene.bodies_mut();
        for body in &scene.bodies {
            let subject = isometer::SubjectKey(body.id);
            if layer.palette(subject) != Some(body.palette.as_slice()) {
                layer.set_palette(subject, Some(body.palette.clone()));
            }
            let lineage_pat = body
                .parts
                .iter()
                .find_map(|p| (p.pattern_seed != 0).then_some(p.pattern_seed))
                .unwrap_or(0);
            let pat = isometer::derive_pattern_seed(body.id, lineage_pat);
            if layer.pattern_seed(subject) != (pat != 0).then_some(pat) {
                layer.set_pattern_seed(subject, (pat != 0).then_some(pat));
            }
            let lineage_motion = body
                .parts
                .iter()
                .find_map(|p| (p.motion_seed != 0).then_some(p.motion_seed))
                .unwrap_or(0);
            let motion_seed = if lineage_motion != 0 {
                lineage_motion ^ body.id.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            } else {
                body.id
            };
            if layer.motion_seed(subject) != (motion_seed != 0).then_some(motion_seed) {
                layer.set_motion_seed(subject, (motion_seed != 0).then_some(motion_seed));
            }
            let (walk_phase, walk_amplitude) = match body.walks.last() {
                Some(walk) => {
                    let phase = walk.stride.as_ref().map_or(0.25, |s| {
                        (s.stages.len() as f32 * 0.25).fract()
                    });
                    (Some(phase), 1.0)
                }
                None => (None, 0.0),
            };
            layer.set_body_motion(
                subject,
                Some(isometer::BodyMotion {
                    motion_seed,
                    time_seconds: 0.0,
                    walk_phase,
                    walk_amplitude,
                }),
            );
        }
    }

    pub(super) fn scene_bodies<'a>(&self, scene: &'a SiteScene) -> Vec<SceneBody<'a>> {
        scene
            .bodies
            .iter()
            .map(|body| {
                let mut body = self.host_bodies.scene_body(body, scene.played);
                if self.body_mode == BodyMode::Hybrid {
                    body.tint = body.tint.map(|channel| channel * self.body_light);
                }
                body
            })
            .collect()
    }
}
