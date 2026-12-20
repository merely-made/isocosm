use serde::{Deserialize, Serialize};

use crate::tick::Tick;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventTopic(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventRecord {
    pub tick: Tick,
    pub topic: EventTopic,
    pub payload: Vec<u8>,
}
