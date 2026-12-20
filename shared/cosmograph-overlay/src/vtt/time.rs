use serde::{Deserialize, Serialize};

use crate::EventHandle;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeIntent {
    Downtime {
        ticks: u64,
    },
    Consent {
        downtime: EventHandle,
    },
    SimOff,
    SimOn,
    ReleaseHold,
    TakeHold,
    Advance { downtime: EventHandle },
}
