use serde::{Deserialize, Serialize};

use crate::handle::EntityHandle;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAct {
    pub entity: EntityHandle,
    pub kind: PlayerActKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerActKind {
    Speciate { name: String },
}
