use serde::{Deserialize, Serialize};

use crate::handle::EntityHandle;
use crate::tick::Tick;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffEnvelope<O> {
    pub tick: Tick,
    pub subject: EntityHandle,
    pub outcome: O,
}
