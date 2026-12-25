use isometer_lens::CritterPose;

use crate::bodies::{BodyFrameStats, BodyLayer, SceneBody};
use crate::camera::SlabCamera;

pub trait SceneHost {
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

    fn hybrid_settings(&self) -> Option<crate::hybrid::HybridSettings> {
        None
    }

    fn hybrid_examined(&self, _subject: crate::SubjectKey) -> bool {
        false
    }

    fn hybrid_held(&self, _subject: crate::SubjectKey) -> crate::hybrid::BodyDetail {
        crate::hybrid::BodyDetail::Live
    }

    fn body_light(&self) -> Option<crate::LightBlock> {
        None
    }

    /// A placement preview can receive light without blocking it.
    fn body_casts_shadow(&self, _subject: crate::SubjectKey) -> bool {
        true
    }

    fn body_display(&self, _subject: crate::SubjectKey) -> crate::BodyDisplay {
        crate::BodyDisplay::Srgb
    }

    fn begin(&mut self) {}

    fn fallback(&mut self, _body: &SceneBody<'_>, _stats: &mut BodyFrameStats) {}

    fn prepared(&mut self, _bodies: &mut BodyLayer) {}

    fn roster(&self) -> &[CritterPose] {
        &[]
    }

    fn played(&self) -> Option<&CritterPose> {
        None
    }
}
