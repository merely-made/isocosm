use serde::{Deserialize, Serialize};

use crate::{EntityHandle, PlaceHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DevIntent {
    EndEpoch,
    ForceBirth { organism: EntityHandle },
    Kill { organism: EntityHandle },
    PlaceMatter { site: PlaceHandle, mass_mg: u64 },
}
