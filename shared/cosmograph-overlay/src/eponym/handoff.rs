use serde::{Deserialize, Serialize};

use crate::{ActKey, EntityHandle, Harm};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EponymHandoff {
    Blow(Blow),
    Hurt(Harm),
    Dropped(Vec<EntityHandle>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blow {
    pub by: EntityHandle,
    pub target: EntityHandle,
    pub act: ActKey,
    pub harm: Harm,
}
