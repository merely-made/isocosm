use super::*;

/// One token's body placement: its recipe's scale, the tile's world stand, and
/// the yaw its facing turns it to.
///
/// Free rather than a method so a caller can hold the token table and the
/// scene at once; every field it reads is borrowed, none is owned.
pub(super) fn pose_of(
    tokens: &TokenBodies,
    map: &MapDocument,
    world: &BoardWorld,
    token: &Token,
) -> (Pose, f32) {
    let scale = tokens.scale(token.id);
    let elevation = *map
        .elevation
        .get(token.at.0.max(0) as u32, token.at.1.max(0) as u32)
        .unwrap_or(&0) as i32;
    let feet = world.stand(token.at, elevation);
    let aabb = tokens.body(token.id).0.document.aabb();
    // `grounded` stands the document's floor on `position[1]`; the horizontal
    // half has no shared spelling, so the volume's own centre comes off the
    // position, as Eponym's source does it.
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

/// A token's subject and the class its style resolves from (1190).
pub(super) fn token_class(token: &Token) -> (SubjectKey, &str) {
    (SubjectKey(u64::from(token.id.0)), token.sprite.as_str())
}

impl BoardSource {
    /// Brings every token's body up to its look in the snapshot.
    pub(super) fn sync_looks(&mut self) {
        let handle = self.view.clone();
        let view = handle.borrow();
        self.tokens.set_library(&view.library);
        for token in &view.map.tokens {
            self.tokens.sync(token.id, &view.look(token));
        }
    }
}
