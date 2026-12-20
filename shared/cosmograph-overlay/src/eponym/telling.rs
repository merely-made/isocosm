use serde::{Deserialize, Serialize};

use crate::{EntityHandle, Pointable};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Telling {
    pub from: EntityHandle,
    pub to: EntityHandle,
    pub claim: Claim,
    pub manner: Manner,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub about: Pointable,
    pub as_told: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Manner {
    Plain,
    Intimidate,
    Persuade,
    Deceive,
}
