use super::{GameBindings, map_people::{governs, key_of}};
use cosmograph::{Session, schema::Id};
use cosmograph_overlay::{
    OrdinaryAccess,
    vtt::{Assertion, Fact},
};
use isocosm_core::TokenAppearance;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const PREFIX: &str = "appearance:";
const KIND: &str = "history";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    body: Id,
    by: Id,
    appearance: TokenAppearance,
}

#[derive(Clone, Debug, Default)]
pub struct Appearances {
    held: BTreeMap<Id, TokenAppearance>,
    steps: u64,
}

impl Appearances {
    pub fn read(session: &Session) -> Result<Self, String> {
        let mut held = Self::default();
        for note in &session.sim.state().notes {
            if note.core.kind != KIND || !note.core.object.starts_with(PREFIX) {
                continue;
            }
            let step: Step = serde_json::from_str(&note.djot)
                .map_err(|_| "a saved look cannot be read".to_owned())?;
            held.steps += 1;
            held.apply(step);
        }
        Ok(held)
    }

    fn apply(&mut self, step: Step) {
        match step.appearance.is_empty() {
            true => self.held.remove(&step.body),
            false => self.held.insert(step.body, step.appearance),
        };
    }

    pub fn of(&self, body: Id) -> Option<&TokenAppearance> {
        self.held.get(&body)
    }

    pub fn set(
        &mut self,
        session: &mut Session,
        body: Id,
        by: Id,
        appearance: &TokenAppearance,
    ) -> Result<(), String> {
        appearance.check()?;
        if self.of(body).cloned().unwrap_or_default() == *appearance {
            return Ok(());
        }
        let step = Step { body, by, appearance: appearance.clone() };
        let fact = Assertion::Fact(Fact {
            key: format!("{PREFIX}{}", self.steps + 1),
            kind: KIND.into(),
            about: None,
            text: serde_json::to_string(&step).map_err(|e| e.to_string())?,
            tags: Vec::new(),
        });
        super::submit_contract_assertions(session, &[fact]).map_err(|e| e.to_string())?;
        self.steps += 1;
        self.apply(step);
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterAppearance {
    pub body: Id,
    pub appearance: TokenAppearance,
}

pub fn set_appearance(
    session: &mut Session,
    game: &[u8],
    access: OrdinaryAccess,
    input: &CharacterAppearance,
) -> Result<String, String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(game, access)?;
    let key = key_of(&GameBindings::decode(game)?, input.body)?;
    governs(session, access, input.body)?;
    Appearances::read(session)?.set(session, input.body, access.participant.0, &input.appearance)?;
    Ok(format!("{key} looks different"))
}
