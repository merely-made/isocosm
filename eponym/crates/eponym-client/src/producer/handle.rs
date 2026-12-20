use std::{cell::RefCell, rc::Rc};

use eponym_play::identity::SubjectId;
use eponym_play::timed_action::{TimedActionError, TimedActionSession};
use eponym_play::{GameError, GameEvent, GameIntent, GameState, Session};

use super::policy::{Appearance, CameraPolicy};

#[derive(Clone)]
pub enum Held {
    Plain(Session),
    Timed(Box<TimedActionSession>),
}

impl Held {
    pub fn session(&self) -> &Session {
        match self {
            Self::Plain(session) => session,
            Self::Timed(action) => action.session(),
        }
    }

    pub fn apply_batch(&mut self, intents: &[GameIntent]) -> Result<Vec<GameEvent>, TimedActionError> {
        match self {
            Self::Plain(session) => {
                let mut events = Vec::new();
                for intent in intents {
                    events.extend(session.apply_game(intent.clone())?);
                }
                Ok(events)
            },
            Self::Timed(action) => action.apply_game_batch(intents),
        }
    }
}

pub struct SceneModel {
    pub(crate) held: Held,
    played: SubjectId,
    pub motion_rules: Option<eponym_play::MotionRules>,
    pub camera: CameraPolicy,
    pub view: super::policy::View,
    pub perspective: super::policy::PerspectivePolicy,
    pub aim: [f32; 3],
    pub appearance: Appearance,
    pub(super) body_presentation: super::BodyPresentation,
    pub terrain: bool,
    pub(super) scene: Option<isometer::Scene>,
    pub(super) scene_size: [u32; 2],
    #[cfg(feature = "r1-proof")]
    pub(super) terrain_residency: Option<crate::residency::StableResidency>,
    pub(super) terrain_generation: u64,
    pub(crate) round: Option<crate::round::Round>,
}

impl SceneModel {
    pub fn new(session: Session, played: SubjectId) -> Self {
        Self::held(Held::Plain(session), played)
    }

    pub fn timed(action: TimedActionSession, played: SubjectId) -> Self {
        Self::held(Held::Timed(Box::new(action)), played)
    }

    fn held(held: Held, played: SubjectId) -> Self {
        Self {
            held,
            played,
            motion_rules: None,
            camera: CameraPolicy::default(),
            view: Default::default(),
            perspective: Default::default(),
            aim: [1.0, 0.0, 0.0],
            appearance: Appearance::default(),
            body_presentation: Default::default(),
            terrain: true,
            scene: None,
            scene_size: [0; 2],
            #[cfg(feature = "r1-proof")]
            terrain_residency: None,
            terrain_generation: 0,
            round: None,
        }
    }

    pub fn into_handle(self) -> SceneHandle {
        Rc::new(RefCell::new(self))
    }

    pub fn session(&self) -> &Session {
        self.held.session()
    }

    pub fn action(&self) -> Option<&TimedActionSession> {
        match &self.held {
            Held::Timed(action) => Some(action),
            Held::Plain(_) => None,
        }
    }

    pub fn action_mut(&mut self) -> Option<&mut TimedActionSession> {
        match &mut self.held {
            Held::Timed(action) => Some(action),
            Held::Plain(_) => None,
        }
    }

    pub fn game(&self) -> &GameState {
        self.session().game()
    }

    pub fn played(&self) -> SubjectId {
        self.played
    }

    pub fn body_quality(&self) -> super::BodyQuality {
        self.body_presentation.quality
    }

    pub fn set_body_quality(&mut self, quality: super::BodyQuality) {
        self.body_presentation.quality = quality;
    }

    pub fn set_examined_subject(&mut self, subject: Option<SubjectId>) {
        self.body_presentation.examined = subject.map(|subject| isometer::SubjectKey(subject.0));
    }

    pub fn hybrid_needs_frame(&self) -> bool {
        self.scene.as_ref().is_some_and(isometer::Scene::hybrid_needs_frame)
    }

    pub fn set_played(&mut self, subject: SubjectId) {
        self.played = subject;
    }

    pub fn apply(&mut self, intent: GameIntent) -> Result<Vec<GameEvent>, TimedActionError> {
        self.apply_batch(&[intent])
    }

    pub fn apply_batch(
        &mut self,
        intents: &[GameIntent],
    ) -> Result<Vec<GameEvent>, TimedActionError> {
        if self.minute_pending() {
            let _ = self.drain_round();
        }
        self.held.apply_batch(intents)
    }

    pub fn set_session(&mut self, session: Session) {
        if self.minute_pending() {
            let _ = self.drain_round();
        }
        self.replace_held(Held::Plain(session));
        self.set_examined_subject(None);
        self.forget_drawn();
    }

    pub fn set_action(&mut self, action: TimedActionSession) {
        if self.minute_pending() {
            let _ = self.drain_round();
        }
        self.replace_held(Held::Timed(Box::new(action)));
        self.set_examined_subject(None);
        self.forget_drawn();
    }

    fn replace_held(&mut self, held: Held) {
        if self.game().world().ground() != held.session().game().world().ground() {
            self.terrain_generation += 1;
            self.scene = None;
            #[cfg(feature = "r1-proof")]
            {
                self.terrain_residency = None;
            }
        }
        self.held = held;
    }

    pub fn follow_centre(&self) -> Result<[f32; 3], GameError> {
        let game = self.game();
        if let Some(pose) = self.drawn_pose(self.played) {
            let scale = eponym_play::MOTION_SCALE as f32;
            return Ok([0, 1, 2].map(|i| pose.position[i] as f32 / scale));
        }
        let at = game
            .movement()
            .position(self.played)
            .ok_or(GameError::Movement(
                eponym_play::MovementError::MissingSubject(self.played),
            ))?;
        Ok(at.map(|v| v as f32))
    }
}

pub type SceneHandle = Rc<RefCell<SceneModel>>;
