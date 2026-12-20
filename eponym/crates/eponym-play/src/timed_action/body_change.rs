use super::*;

impl TimedActionSession {
    pub fn fall(&mut self, distance: i32) -> Result<Vec<GameEvent>, TimedActionError> {
        self.body_change(|session| session.fall(distance))
    }

    pub fn rest(&mut self) -> Result<Vec<GameEvent>, TimedActionError> {
        self.body_change(Session::rest)
    }

    fn body_change(
        &mut self,
        change: impl FnOnce(&mut Session) -> Result<Vec<GameEvent>, SessionError>,
    ) -> Result<Vec<GameEvent>, TimedActionError> {
        let mut candidate = self.clone();
        let events = change(&mut candidate.session)?;
        candidate.reconcile_action()?;
        *self = candidate;
        Ok(events)
    }
}
