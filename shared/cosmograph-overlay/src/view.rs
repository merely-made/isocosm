use serde::{Deserialize, Serialize};

use crate::tick::Tick;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ViewHandle {
    pub tick: Tick,
    pub generation: u64,
}
