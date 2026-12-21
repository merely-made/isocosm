use crate::{EntityHandle, EventHandle, PlaceHandle};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartyIntent {
    pub party: String,
    pub member: EntityHandle,
    pub action: PartyAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartyAction {
    Join,
    Leave,
    Disclose { sites: Vec<PlaceHandle>, events: Vec<EventHandle> },
    ObserveStatement { source_note: String },
    Tell { hearer: EntityHandle, held_note: String },
    DiscloseDetails { sites: Vec<PlaceHandle>, events: Vec<EventHandle>, held: Vec<String> },
    ObserveTerrain { name: String, site: PlaceHandle, min: [i64; 3], max: [i64; 3] },
    SelectRoute { record: Option<String> },
}
