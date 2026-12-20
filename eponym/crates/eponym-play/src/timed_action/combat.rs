use super::*;

impl TimedActionSession {
    pub fn release_against(
        &mut self,
        target: SubjectId,
        action_tick: Tick,
        rules: crate::CombatRules,
    ) -> Result<Vec<GameEvent>, TimedActionError> {
        let mut candidate = self.clone();
        let strikes = candidate.release_inner(action_tick)?;
        if strikes.is_empty() {
            *self = candidate;
            return Ok(Vec::new());
        }
        let actor = candidate.session.control().played();
        let tick = candidate.session.game().next_tick();
        let events = candidate.session.apply_game(GameIntent::ResolveVolley {
            tick,
            actor,
            target,
            strikes,
            rules,
        })?;
        *self = candidate;
        Ok(events)
    }
}
