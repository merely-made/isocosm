use serde::{Deserialize, Serialize};

use super::table::Cell;
use crate::{FactionHandle, ParticipantHandle, PlaceHandle, Pointable, WorldPoint};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Assertion {
    Fact(Fact),
    Edit(MapEdit),
    Character(NewCharacter),
    Storylet {
        key: String,
        storylet: String,
        asserts: Vec<Assertion>,
    },
    PackForced {
        key: String,
        pack: String,
        asserts: Vec<Assertion>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
    pub key: String,
    pub kind: String,
    pub about: Option<Pointable>,
    pub text: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapEdit {
    pub key: String,
    pub site: PlaceHandle,
    pub cells: Vec<CellEdit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellEdit {
    pub at: WorldPoint,
    pub kind: String,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewCharacter {
    pub key: String,
    pub name: String,
    pub faction: Option<FactionHandle>,
    pub at: Cell,
    pub owner: Option<ParticipantHandle>,
}
