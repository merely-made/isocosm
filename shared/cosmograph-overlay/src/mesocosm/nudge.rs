use serde::{Deserialize, Serialize};

use crate::{ActKey, EntityHandle, PlaceHandle};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nudge {
    pub entity: EntityHandle,
    pub target: NudgeTarget,
    pub meaning: NudgeMeaning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NudgeTarget {
    Place(PlaceHandle),
    Thing(EntityHandle),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NudgeMeaning {
    Attend,
    Act(ActKey),
    MoveToward,
    MoveAway,
    StayNear,
    ActHere(ActKey),
}
