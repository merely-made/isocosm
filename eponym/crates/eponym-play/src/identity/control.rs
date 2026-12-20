use serde::{Deserialize, Serialize};

use crate::identity::{IdentityError, SubjectId, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlIntent {
    Begin { subject: SubjectId, at: Tick },
    TagIn { to: SubjectId, at: Tick },
    TagOut { at: Tick },
    Succeed { to: SubjectId, at: Tick },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Control {
    home: SubjectId,
    played: SubjectId,
    log: Vec<ControlIntent>,
}

impl Control {
    pub fn begin(subject: SubjectId, at: Tick) -> Self {
        Self {
            home: subject,
            played: subject,
            log: vec![ControlIntent::Begin { subject, at }],
        }
    }

    pub fn played(&self) -> SubjectId {
        self.played
    }

    pub fn home(&self) -> SubjectId {
        self.home
    }

    pub fn tagged_in(&self) -> bool {
        self.played != self.home
    }

    pub fn log(&self) -> &[ControlIntent] {
        &self.log
    }

    pub fn apply(&mut self, intent: ControlIntent) -> Result<(), IdentityError> {
        match intent {
            ControlIntent::Begin { .. } => return Err(IdentityError::AlreadyBegun),
            ControlIntent::TagIn { to, .. } => {
                if self.tagged_in() {
                    return Err(IdentityError::AlreadyTaggedIn);
                }
                self.played = to;
            },
            ControlIntent::TagOut { .. } => {
                if !self.tagged_in() {
                    return Err(IdentityError::NotTaggedIn);
                }
                self.played = self.home;
            },
            ControlIntent::Succeed { to, .. } => {
                self.home = to;
                self.played = to;
            },
        }
        self.log.push(intent);
        Ok(())
    }

    pub fn replay(intents: &[ControlIntent]) -> Result<Self, IdentityError> {
        let Some(ControlIntent::Begin { subject, at }) = intents.first().copied() else {
            return Err(IdentityError::NotBegun);
        };
        let mut control = Self::begin(subject, at);
        for intent in &intents[1..] {
            control.apply(*intent)?;
        }
        Ok(control)
    }
}
