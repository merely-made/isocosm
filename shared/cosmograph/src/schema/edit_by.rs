use super::Id;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EditBy {
    #[default]
    Dev,
    Actor(Id),
    Seat(Id),
    Effect { effect: Id, caster: Id },
}

impl EditBy {
    pub fn is_dev(&self) -> bool {
        *self == EditBy::Dev
    }

    pub fn body(&self) -> Option<Id> {
        match self {
            EditBy::Actor(id) | EditBy::Effect { caster: id, .. } => Some(*id),
            EditBy::Dev | EditBy::Seat(_) => None,
        }
    }

    pub fn from_member(by: Option<Id>) -> Self {
        by.map_or(EditBy::Dev, EditBy::Actor)
    }
}

#[derive(Serialize, Deserialize)]
enum Tagged {
    Dev,
    Seat(Id),
    Effect { effect: Id, caster: Id },
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Wire {
    Member(Option<Id>),
    Tagged(Tagged),
}

impl Serialize for EditBy {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match *self {
            EditBy::Dev => Wire::Member(None),
            EditBy::Actor(id) => Wire::Member(Some(id)),
            EditBy::Seat(id) => Wire::Tagged(Tagged::Seat(id)),
            EditBy::Effect { effect, caster } => Wire::Tagged(Tagged::Effect { effect, caster }),
        }
        .serialize(s)
    }
}

impl<'de> Deserialize<'de> for EditBy {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        Ok(match Wire::deserialize(d)? {
            Wire::Member(by) => EditBy::from_member(by),
            Wire::Tagged(Tagged::Dev) => EditBy::Dev,
            Wire::Tagged(Tagged::Seat(id)) => EditBy::Seat(id),
            Wire::Tagged(Tagged::Effect { effect, caster }) => EditBy::Effect { effect, caster },
        })
    }
}
