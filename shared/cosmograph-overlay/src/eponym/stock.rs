use crate::{ActKey, EntityHandle};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockAct {
    pub subject: EntityHandle,
    pub process: ActKey,
    pub target: Option<EntityHandle>,
    pub selections: Vec<u8>,
}
