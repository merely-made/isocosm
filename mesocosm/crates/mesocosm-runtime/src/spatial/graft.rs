use super::{Game, Placement};
use cosmograph::{Session, schema::Id};
use cosmograph_overlay::EntityHandle;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Binding {
    Current(Placement),
    Unbound,
    Unavailable(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyReading { pub entity: EntityHandle, pub binding: Binding }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading { pub actor: BodyReading, pub donor: BodyReading }

pub fn source(session: &Session) -> String { super::profile::native_source(session) }

impl Reading {
    pub fn of(session: &Session, game: &Game, actor: Id, donor: Id) -> Self {
        let body = |id| {
            let binding = match game.members.get(&id) {
                None => Binding::Unbound,
                Some(at) => match at.realized(&session.sim) {
                    Ok(()) => Binding::Current(at.clone()),
                    Err(why) => Binding::Unavailable(why),
                },
            };
            BodyReading { entity: EntityHandle(id), binding }
        };
        Self { actor: body(actor), donor: body(donor) }
    }
}
