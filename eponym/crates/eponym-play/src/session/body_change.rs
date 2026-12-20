use crate::identity::SubjectId;

use crate::{GameEvent, GameIntent};

use super::{Session, SessionError};

impl Session {
    pub fn fall(&mut self, distance: i32) -> Result<Vec<GameEvent>, SessionError> {
        self.apply_body_change(|session, subject| GameIntent::Fall {
            tick: session.game.next_tick(),
            subject,
            distance,
        })
    }

    pub fn rest(&mut self) -> Result<Vec<GameEvent>, SessionError> {
        self.apply_body_change(|session, subject| GameIntent::Rest {
            tick: session.game.next_tick(),
            subject,
        })
    }

    fn apply_body_change(
        &mut self,
        make_intent: impl FnOnce(&Session, SubjectId) -> GameIntent,
    ) -> Result<Vec<GameEvent>, SessionError> {
        let mut candidate = self.clone();
        let subject = candidate.control.played();
        let before = candidate.game.current_anatomy(subject)?.revision;
        let intent = make_intent(&candidate, subject);
        let mut events = candidate.apply_game(intent)?;
        let body = candidate
            .game
            .bodies()
            .get(subject)
            .expect("current anatomy proved the controlled body exists");

        if body.alive() && body.revision != before {
            let revision = body.revision;
            events.extend(candidate.apply_game(GameIntent::ReconcileAnatomy {
                tick: candidate.game.next_tick(),
                subject,
                from_revision: before,
                revision,
                severed_parts: Vec::new(),
            })?);
        }
        *self = candidate;
        Ok(events)
    }
}
