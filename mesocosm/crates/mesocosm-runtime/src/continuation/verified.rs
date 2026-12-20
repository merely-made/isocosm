use super::*;

pub(crate) struct VerifiedQuestion { continuation: String }
impl VerifiedQuestion {
    pub(super) fn after_validation(game: &Game) -> Option<Self> {
        let saved = game.continuation.as_ref()?;
        if saved.checkpoint.is_none() || saved.world_end.is_some() { return None; }
        Some(Self { continuation: cosmograph::digest(saved) })
    }

    pub(super) fn matches(&self, game: &Game) -> bool {
        game.continuation.as_ref().is_some_and(|saved|
            self.continuation == cosmograph::digest(saved))
    }
}

pub(crate) fn validate_replayed_question(session: &Session, game: &Game)
    -> Result<Option<VerifiedQuestion>, String> {
    game.validate_replay(session)?;
    Ok(VerifiedQuestion::after_validation(game))
}
