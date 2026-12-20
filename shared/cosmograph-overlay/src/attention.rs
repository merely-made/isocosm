use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::handle::{EntityHandle, EventHandle, FactionHandle, LineageHandle, PlaceHandle};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Pointable {
    Entity(EntityHandle),
    Place(PlaceHandle),
    Lineage(LineageHandle),
    Faction(FactionHandle),
    Event(EventHandle),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttentionSet {
    pub played: BTreeSet<EntityHandle>,
    pub pinned: BTreeSet<Pointable>,
    pub examined: Option<PlaceHandle>,
    pub care: BTreeSet<Pointable>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttentionChange {
    Pin(Pointable),
    Unpin(Pointable),
    Examine(PlaceHandle),
    StopExamining,
}
