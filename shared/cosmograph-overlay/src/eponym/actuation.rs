use serde::{Deserialize, Serialize};

use crate::{ActKey, EntityHandle, PlaceHandle, WorldPoint};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actuation {
    pub body: EntityHandle,
    pub motion: Option<Motion>,
    pub acts: Vec<TimedAct>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Motion {
    pub at: PlaceHandle,
    pub position: WorldPoint,
    pub fell: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedAct {
    pub act: ActKey,
    pub target: Option<ActTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActTarget {
    Thing(EntityHandle),
    Place(PlaceHandle),
    Region { centre: WorldPoint, radius: u32 },
}
