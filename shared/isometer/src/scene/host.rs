// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What a host decides for itself, called back from each frame.

use isometer_lens::CritterPose;

use crate::bodies::{BodyFrameStats, BodyLayer, SceneBody};
use crate::camera::SlabCamera;

/// The host policy a frame calls back into.
///
/// Every method here is a seam of this extraction rather than a permanent
/// one: the capsule fallback is Mesocosm's alone — the scene reports that a
/// body would not project and the host decides what the frame shows instead.
pub trait SceneHost {
    /// A host-owned body pass runs after the terrain depth pre-pass.
    fn uses_body_tenant(&self) -> bool {
        false
    }

    fn encode_body_tenant(
        &mut self,
        _encoder: &mut wgpu::CommandEncoder,
        _bodies: &mut BodyLayer,
        _camera: SlabCamera,
    ) -> Result<(), String> {
        Ok(())
    }

    /// Product quality for the shared voxel body pass. The default keeps all
    /// bodies live, as do host-owned body tenants.
    fn hybrid_settings(&self) -> Option<crate::hybrid::HybridSettings> {
        None
    }

    /// Product examination policy, in addition to the body layer's focus,
    /// selected part and controlled specimen.
    fn hybrid_examined(&self, _subject: crate::SubjectKey) -> bool {
        false
    }

    /// The finest rung the product's world holds for a subject (case 1171).
    fn hybrid_held(&self, _subject: crate::SubjectKey) -> crate::hybrid::BodyDetail {
        crate::hybrid::BodyDetail::Live
    }

    /// The light for the shared body pass and its images (cases 472,
    /// 1170), in world units; a host lights bodies as its terrain by giving
    /// the block it gave [`Scene::set_light`](super::Scene::set_light). A
    /// frame takes the points nearest the camera; each bake, those nearest
    /// its body. The default keeps the fixed face shade.
    fn body_light(&self) -> Option<crate::LightBlock> {
        None
    }

    /// A subject's presentation style; the host keys it on whatever class of
    /// thing it chooses (case 1178). The default is the exact-sRGB baseline.
    fn body_display(&self, _subject: crate::SubjectKey) -> crate::BodyDisplay {
        crate::BodyDisplay::Srgb
    }

    /// Before the frame's bodies are projected.
    fn begin(&mut self) {}

    /// One body whose projection or bounds failed, with the frame's counters
    /// so a substitute presentation still spends the frame's budget.
    fn fallback(&mut self, _body: &SceneBody<'_>, _stats: &mut BodyFrameStats) {}

    /// After the projection pass, for counters only the host can read back.
    fn prepared(&mut self, _bodies: &mut BodyLayer) {}

    /// Capsule stand-ins for everything but the always-visible body.
    fn roster(&self) -> &[CritterPose] {
        &[]
    }

    /// The always-visible body's stand-in, at full capsule fidelity.
    fn played(&self) -> Option<&CritterPose> {
        None
    }
}
