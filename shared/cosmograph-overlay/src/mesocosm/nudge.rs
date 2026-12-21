use serde::{Deserialize, Serialize};

use crate::{ActKey, EntityHandle, PlaceHandle};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nudge {
    pub entity: EntityHandle,
    pub target: NudgeTarget,
    pub meaning: NudgeMeaning,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sighting: Option<Sighting>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sighting {
    pub from: PlaceHandle,
    pub at: PlaceHandle,
    pub living: Option<bool>,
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
