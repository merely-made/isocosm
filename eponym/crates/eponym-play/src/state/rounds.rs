use super::*;

impl GameState {
    pub(super) fn minute(&mut self) -> Result<Vec<GameEvent>, GameError> {
        if !self.world.rounds() {
            return Err(crate::WorldError::Refused.into());
        }
        let subjects: Vec<_> = self.world.subjects().collect();
        let mut handbacks = Vec::new();
        for (subject, entity) in subjects {
            let alive = self.world.sim().state().population.get(entity).is_some_and(|e| e.alive && e.body.is_some());
            let Some(position) = self.movement.position(subject) else { continue };
            if !alive {
                continue;
            }
            let at = crate::walking::to_site(self.world.volume(), position);
            if let Some(h) = self.world.handback(entity, at) {
                handbacks.push(h);
            }
        }
        self.world.minute(&handbacks)?;
        Ok(Vec::new())
    }

    pub(super) fn patched_in_round(&self, entity: cosmograph::schema::Id) -> bool {
        self.world.rounds() && self.world.sim().state().population.get(entity)
            .and_then(|e| e.patch).is_some_and(|p| p.site == self.world.site())
    }
}
