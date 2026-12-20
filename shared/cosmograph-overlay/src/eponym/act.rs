use serde::{Deserialize, Serialize};

use crate::{EntityHandle, Pointable};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAct {
    pub subject: EntityHandle,
    pub kind: PlayerActKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowingAct {
    pub subject: EntityHandle,
    pub record: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerActKind {
    Name { of: Pointable, name: String },
    Note {
        about: Option<Pointable>,
        text: String,
    },
}
