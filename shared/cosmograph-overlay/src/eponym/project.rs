use crate::{ActKey, EntityHandle, FactionHandle};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectHandle(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectAct {
    pub subject: EntityHandle,
    pub process: ActKey,
    pub target: Option<EntityHandle>,
    pub project: Option<ProjectHandle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lots: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectCarry {
    pub subject: EntityHandle,
    pub project: ProjectHandle,
    pub carried: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectOwner { Entity(EntityHandle), Polity(FactionHandle) }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConsent {
    pub subject: EntityHandle,
    pub project: ProjectHandle,
    pub owner: ProjectOwner,
    pub worker: EntityHandle,
    pub grant: bool,
    pub process: Option<ActKey>,
}
