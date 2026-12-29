use std::num::NonZeroU64;

use isometer::hybrid::{HybridPolicy, HybridSettings};
use isometer::lens::{BodyLensProjection, BodyPlacement, CritterPose, MAX_ROSTER};
use isometer::{BodyFrameStats, Pose, SceneBody, SubjectKey};

use super::{PlacedBody, SiteScene};

mod materials;
pub(crate) use materials::{body_volumes, skin_parts};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyMode {
    Smooth,
    Capsules,
    Boxes,
    #[default]
    Voxels,
    Hybrid,
}

impl BodyMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "smooth" => Some(Self::Smooth),
            "capsules" => Some(Self::Capsules),
            "boxes" => Some(Self::Boxes),
            "voxels" => Some(Self::Voxels),
            "hybrid" => Some(Self::Hybrid),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Smooth => "smooth",
            Self::Capsules => "capsules",
            Self::Boxes => "boxes",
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

pub const DEFAULT_BODY_BUDGET: usize = MAX_ROSTER + 1;

pub const DEFAULT_LIGHT_STEP: f32 = 1.0 / 32.0;

pub(super) struct HostBodies {
    pub scale: f32,
    pub fallback: Vec<CritterPose>,
    pub played_fallback: Option<CritterPose>,
    pub examined: Vec<u64>,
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
            light_step: DEFAULT_LIGHT_STEP,
            display: isometer::BodyDisplay::Srgb,
        }
    }

    pub fn scene_body<'a>(
        &self,
        body: &'a PlacedBody,
        window: &isometer::space::volume::Volume,
        played: Option<u64>,
    ) -> SceneBody<'a> {
        let (position, yaw_radians) = match body.walks.last() {
            Some(walk) if walk.fraction_milli.is_some_and(|f| f > 0) => {
                let t = (walk.fraction_milli.unwrap_or(0) as f32 / 1000.0).clamp(0.0, 1.0);
                let from = window.to_ground(walk.poses[0].at).map(|v| v as f32);
                let to = window.to_ground(walk.poses[1].at).map(|v| v as f32);
                let pos = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
                let y0 = super::capsules::yaw_radians(walk.poses[0].yaw);
                let y1 = super::capsules::yaw_radians(walk.poses[1].yaw);
                let dy = (y1 - y0 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                (pos, y0 + dy * t)
            }
            _ => (
                body.at.map(|v| v as f32),
                body.physical
                    .as_ref()
                    .map_or(0.0, |p| super::capsules::yaw_radians(p.yaw)),
            ),
        };
        SceneBody {
            subject: SubjectKey(body.id),
            document: &body.document,
            pose: Pose {
                position,
                yaw_radians,
            },
            scale: self.scale,
            grounded: body.physical.is_none(),
            tint: body.tint,
            materials: &body.materials,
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
                super::capsules::rotate_pose(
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
            let (time_seconds, walk_phase, walk_amplitude) = match body.walks.last() {
                Some(walk) => {
                    let t_sec = walk.step_seconds.unwrap_or(0.0);
                    let phase = match walk.fraction_milli {
                        Some(frac) => {
                            let edge_idx = body.walks.len().saturating_sub(1) as f32;
                            ((edge_idx + frac as f32 / 1000.0) * 0.5).fract()
                        }
                        None => walk.stride.as_ref().map_or(0.25, |s| {
                            (s.stages.len() as f32 * 0.25).fract()
                        }),
                    };
                    (t_sec, Some(phase), 1.0)
                }
                None => (0.0, None, 0.0),
            };
            layer.set_body_motion(
                subject,
                Some(isometer::BodyMotion {
                    motion_seed,
                    time_seconds,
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
                let mut body = self.host_bodies.scene_body(body, &scene.window, scene.played);
                if self.body_mode == BodyMode::Hybrid {
                    body.tint = body.tint.map(|channel| channel * self.body_tenant.light());
                }
                body
            })
            .collect()
    }
}
