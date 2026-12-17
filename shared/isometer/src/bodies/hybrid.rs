// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::hybrid::SpriteRevisions;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Geometry prepared for the current draw and queries. The image cache owns
/// no body/query state and never substitutes old anatomy into this roster.
pub(crate) struct HybridBody<'a> {
    pub subject: SubjectKey,
    pub live: LiveBody<'a>,
    pub bounds: ([f32; 3], [f32; 3]),
    pub examined: bool,
    pub display: BodyDisplay,
    body: &'a PlacedBody,
}

impl HybridBody<'_> {
    pub(crate) fn revisions(&self, camera_facing: u64, lighting: u64) -> SpriteRevisions {
        let mut appearance = DefaultHasher::new();
        self.body.tint.map(f32::to_bits).hash(&mut appearance);
        for material in &self.body.materials {
            material.part.0.hash(&mut appearance);
            material.material.hash(&mut appearance);
            material.fraction.to_bits().hash(&mut appearance);
        }
        self.body.palette.hash(&mut appearance);
        for damage in &self.body.damage {
            (damage.part.0, damage.seed, damage.hidden.to_bits()).hash(&mut appearance);
        }
        self.display.hash(&mut appearance);
        let mut facing = DefaultHasher::new();
        camera_facing.hash(&mut facing);
        self.live.yaw_radians.to_bits().hash(&mut facing);
        SpriteRevisions {
            anatomy: self.body.revision,
            appearance: appearance.finish(),
            facing: facing.finish(),
            lighting,
        }
    }
}

impl BodyLayer {
    /// How later live draws and bakes take each volume.
    pub fn set_geometry(&mut self, geometry: BodyGeometry) {
        self.renderer.set_geometry(geometry);
    }

    /// Rebuilds the march's atlas and pool to `settings`; refused, the old
    /// budgets stand.
    pub fn set_march_settings(&mut self, device: &wgpu::Device, settings: MarchSettings) -> Result<(), String> {
        self.renderer.set_march_settings(device, settings)
    }

    /// Whether the last live draw had one of this subject's contents with no
    /// level resident, so it drew by its mesh: under hybrid settings the
    /// next frames take its sprite.
    pub(crate) fn starved(&self, subject: SubjectKey) -> bool {
        self.starved.contains(&subject)
    }

    pub(super) fn note_starved(&mut self) {
        let unresident: std::collections::BTreeSet<_> = self.renderer.last_unresident().iter().map(|v| v.0).collect();
        self.starved = self
            .placed
            .iter()
            .filter(|body| body.mesh.placements.iter().any(|p| unresident.contains(&p.volume.0)))
            .map(|body| body.subject)
            .collect();
    }

    /// The light later live draws take; `None` keeps the fixed face shade.
    pub(crate) fn set_light(&mut self, light: Option<&LightBlock>) -> Result<(), LightError> {
        self.renderer.set_light(light)
    }

    /// The volume later live draws are shadowed by, in world units.
    pub(crate) fn set_shadows(&mut self, shadows: Option<&wgpu::BindGroup>) {
        self.shadows = shadows.cloned();
        self.renderer.set_shadows(shadows);
    }

    /// The volume a host's own body pass shadows by, when the frame has one:
    /// group [`shadow_wgsl`](isometer_render::shadow::shadow_wgsl) declares.
    pub fn shadows(&self) -> Option<&wgpu::BindGroup> {
        self.shadows.as_ref()
    }

    /// Each subject's presentation style for the next draw (case 1178).
    pub(crate) fn set_styles(&mut self, styles: BTreeMap<SubjectKey, BodyDisplay>) {
        self.styles = styles;
    }

    pub(crate) fn style(&self, subject: SubjectKey) -> BodyDisplay {
        self.styles.get(&subject).copied().unwrap_or_default()
    }

    pub(crate) fn hybrid_bodies(&self) -> impl Iterator<Item = HybridBody<'_>> {
        self.placed.iter().map(|body| HybridBody {
            subject: body.subject,
            live: body.live(),
            bounds: body.bounds,
            display: self.style(body.subject),
            examined: body.always_visible
                || self.focus_subject == Some(body.subject)
                || self
                    .selected
                    .is_some_and(|part| part.subject == body.subject),
            body,
        })
    }
}
