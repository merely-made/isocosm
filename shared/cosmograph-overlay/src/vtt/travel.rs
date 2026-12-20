use serde::{Deserialize, Serialize};

use crate::{FactionHandle, PlaceHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Travel {
    pub party: FactionHandle,
    pub to: PlaceHandle,
    pub pace: Pace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Pace(pub u32);

impl Default for Pace {
    fn default() -> Self {
        Self(100)
    }
}
