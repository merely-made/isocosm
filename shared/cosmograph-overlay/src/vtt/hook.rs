use serde::{Deserialize, Serialize};

use crate::EventHandle;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookIntent {
    TakeUp {
        arc: EventHandle,
    },
    Drop {
        arc: EventHandle,
    },
    Reshape {
        arc: EventHandle,
        note: String,
    },
    TakeUpGoal {
        arc: EventHandle,
        goal: String,
    },
    DropGoal {
        arc: EventHandle,
        goal: String,
    },
    ReshapeGoal {
        arc: EventHandle,
        goal: String,
        note: String,
    },
}
