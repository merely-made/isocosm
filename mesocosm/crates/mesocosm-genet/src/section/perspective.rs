use isometer::core::PartId;
use isometer::{PerspectivePolicy, SceneVolumes, SlabCamera, View};

use super::SiteScene;
use super::bodies::HostBodies;

#[derive(Clone, Debug, PartialEq)]
pub struct Looking {
    pub view: View,
    pub sensing: Option<PartId>,
    pub heading: [f32; 3],
    pub height: f32,
}

impl Looking {
    pub fn overview() -> Self {
        Self { view: View::Overview, sensing: None, heading: [0.0, 0.0, 1.0], height: isometer::REFERENCE_BODY_HEIGHT }
    }
}

pub fn eye(scene: &SiteScene, sensing: Option<PartId>) -> Option<[f32; 3]> {
    let body = scene.body(scene.played?)?;
    let drawn = HostBodies::new().scene_body(body, &scene.window, scene.played);
    isometer::eye_of(&drawn, SceneVolumes::DeclaredSolid(&scene.volumes), sensing).ok().flatten()
}

pub fn seen(scene: &SiteScene, looking: &Looking) -> (SiteScene, Option<[f32; 3]>) {
    let mut seen = scene.clone();
    let eye = (looking.view != View::Overview).then(|| eye(scene, looking.sensing)).flatten();
    if looking.view == View::FirstPerson && eye.is_some()
        && let Some(id) = scene.played
        && let Some(body) = seen.bodies.iter_mut().find(|b| b.id == id)
    {
        body.document = isometer::below_the_eye(&body.document, looking.sensing);
    }

    (seen, eye)
}

pub fn facing(yaw: isometer::core::Yaw) -> [f32; 3] {
    let (sin, cos) = super::capsules::yaw_radians(yaw).sin_cos();
    [sin, 0.0, cos]
}

pub fn camera(looking: &Looking, eye: [f32; 3], aspect: f32) -> Option<SlabCamera> {
    PerspectivePolicy::default().for_body(looking.height).camera(looking.view, eye, looking.heading, aspect)
}
