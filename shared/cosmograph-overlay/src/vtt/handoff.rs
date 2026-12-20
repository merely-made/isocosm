use serde::{Deserialize, Serialize};

use super::table::Cell;
use crate::{ActKey, EntityHandle, Harm};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VttHandoff {
    Resolved(Resolved),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolved {
    pub request: RequestId,
    pub ruleset: RulesetKey,
    pub actor: EntityHandle,
    pub target: EntityHandle,
    pub action: ActKey,
    pub harm: Harm,
    pub defeated: Vec<EntityHandle>,
    pub dead: Vec<EntityHandle>,
    pub conditions: Vec<Condition>,
    pub displaced: Vec<(EntityHandle, Cell)>,
    pub transferred: Vec<Transfer>,
    pub calibration: Calibration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RequestId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RulesetKey(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub subject: EntityHandle,
    pub condition: String,
    pub magnitude: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
    pub item: EntityHandle,
    pub from: EntityHandle,
    pub to: EntityHandle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Calibration {
    Calibrated,
    Uncalibrated,
}
