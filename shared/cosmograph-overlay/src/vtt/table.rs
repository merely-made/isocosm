use serde::{Deserialize, Serialize};

use crate::{ActKey, EntityHandle, PlaceHandle, WorldPoint};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableBatch {
    pub acts: Vec<TableAct>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableAct {
    pub actor: EntityHandle,
    pub kind: TableActKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableActKind {
    Act {
        action: ActKey,
        target: Option<EntityHandle>,
    },
    Move { to: Cell },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub site: PlaceHandle,
    pub at: WorldPoint,
}
