use super::{BodyFrameStats, BodyMode, CritterPose, SiteScene, bodies, tenant};

pub(super) fn examined_subjects(
    followed: Option<u64>,
    focus: Option<u64>,
    selected: Option<u64>,
) -> Vec<u64> {
    let mut subjects: Vec<u64> = [followed, focus, selected].into_iter().flatten().collect();
    subjects.sort_unstable();
    subjects.dedup();
    subjects
}

fn examined(played: Option<u64>, examined: &[u64], subject: u64) -> bool {
    played == Some(subject) || examined.contains(&subject)
}

pub(super) struct SectionHost<'a> {
    pub(super) bodies: &'a mut bodies::HostBodies,
    pub(super) scene: &'a SiteScene,
    pub(super) tenant: &'a mut tenant::BodyTenant,
    pub(super) mode: BodyMode,
}

impl isometer::SceneHost for SectionHost<'_> {
    fn uses_body_tenant(&self) -> bool {
        self.mode == BodyMode::Smooth
    }

    fn hybrid_settings(&self) -> Option<isometer::hybrid::HybridSettings> {
        self.mode
            .hybrid_settings()
            .map(|settings| settings.with_light_step(self.bodies.light_step))
    }

    fn hybrid_held(&self, subject: isometer::SubjectKey) -> isometer::hybrid::BodyDetail {
        match self.scene.body(subject.0) {
            Some(body) if body.physical.is_none() => isometer::hybrid::BodyDetail::Sprite,
            _ => isometer::hybrid::BodyDetail::Live,
        }
    }

    fn body_light(&self) -> Option<isometer::LightBlock> {
        Some(super::light::scaled(
            self.tenant.block(),
            self.tenant.light(),
        ))
    }

    fn body_display(&self, subject: isometer::SubjectKey) -> isometer::BodyDisplay {
        self.scene
            .body(subject.0)
            .and_then(|body| body.display)
            .unwrap_or(self.bodies.display)
    }

    fn hybrid_examined(&self, subject: isometer::SubjectKey) -> bool {
        examined(self.scene.played, &self.bodies.examined, subject.0)
    }

    fn encode_body_tenant(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        bodies: &mut isometer::BodyLayer,
        camera: isometer::SlabCamera,
    ) -> Result<(), String> {
        if self.uses_body_tenant() {
            self.tenant.encode(encoder, bodies, camera, self.scene)?;
        }
        Ok(())
    }

    fn begin(&mut self) {
        self.bodies.fallback.clear();
        self.bodies.played_fallback = None;
    }

    fn fallback(&mut self, body: &isometer::SceneBody<'_>, stats: &mut BodyFrameStats) {
        self.bodies.add_fallback(body, stats);
    }

    fn prepared(&mut self, layer: &mut isometer::BodyLayer) {
        layer.stats.body_scale = self.bodies.scale;
        let scene = self.scene;
        layer.stats.carcasses = layer
            .drawn()
            .filter(|subject| scene.body(subject.0).is_some_and(|b| !b.alive))
            .count();
    }

    fn roster(&self) -> &[CritterPose] {
        &self.bodies.fallback
    }

    fn played(&self) -> Option<&CritterPose> {
        self.bodies.played_fallback.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn played_followed_and_dev_focus_each_keep_a_subject_examined() {
        let set = examined_subjects(Some(4), Some(4), Some(9));
        assert_eq!(set, [4, 9]);
        assert!(examined(Some(1), &set, 1), "played");
        assert!(examined(Some(1), &set, 4), "followed or dev focus");
        assert!(examined(Some(1), &set, 9), "selected part's body");
        assert!(!examined(Some(1), &set, 2), "an ordinary subject");
        assert!(!examined(None, &[], 1), "nothing examined");
        assert!(examined(
            Some(1),
            &examined_subjects(Some(7), None, None),
            7
        ));
    }
}
