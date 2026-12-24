use super::*;
use crate::appearance::PROP_CLASS;
use crate::scene::terrain::VOXELS_PER_TILE;
use crate::scene::view::BoardView;

const PROP_SPREAD: f32 = 1.6;

pub(super) fn pose_of(
    tokens: &TokenBodies,
    view: &BoardView,
    world: &BoardWorld,
    token: &Token,
) -> (Pose, f32) {
    let spread = if token.sprite.starts_with(PROP_CLASS) { PROP_SPREAD } else { 1.0 };
    let scale = tokens.scale(token.id) * spread * world.tile() as f32 / VOXELS_PER_TILE as f32;
    let elevation = *view.map
        .elevation
        .get(token.at.0.max(0) as u32, token.at.1.max(0) as u32)
        .unwrap_or(&0) as i32;
    let mut feet = world.stand(token.at, elevation);
    if let Some(floor) = view.site.as_ref().and_then(|cells| cells.feet(&view.map, token.at)) {
        feet[1] = floor as f32;
    }
    let aabb = tokens.body(token.id).0.document.aabb();
    let centred = |axis: usize| feet[axis] - (aabb.min[axis] + aabb.max[axis]) as f32 * 0.5 * scale;
    (
        Pose {
            position: [centred(0), feet[1], centred(2)],
            yaw_radians: yaw_of(token.facing),
        },
        scale,
    )
}

pub(super) fn token_subject(token: Option<TokenId>) -> Option<SubjectKey> {
    token.map(|id| SubjectKey(u64::from(id.0)))
}

pub(super) fn token_class(token: &Token) -> (SubjectKey, &str) {
    (SubjectKey(u64::from(token.id.0)), token.sprite.as_str())
}

impl BoardSource {
    pub(super) fn sync_looks(&mut self) {
        let handle = self.view.clone();
        let view = handle.borrow();
        self.tokens.set_library(&view.library);
        for token in view.drawn() {
            self.tokens.sync(token.id, &view.look(token));
        }
    }
}
