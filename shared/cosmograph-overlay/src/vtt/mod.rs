mod assertion;
mod handoff;
mod hook;
mod table;
mod time;
mod travel;
mod party;

pub use assertion::{Assertion, CellEdit, Fact, MapEdit, NewCharacter};
pub use handoff::{Calibration, Condition, RequestId, Resolved, RulesetKey, Transfer, VttHandoff};
pub use hook::HookIntent;
pub use table::{Cell, TableAct, TableActKind, TableBatch};
pub use time::TimeIntent;
pub use travel::{Pace, Travel};
pub use party::{PartyAction, PartyIntent};

use serde::{Deserialize, Serialize};

use crate::{HandoffEnvelope, IntentEnvelope};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VttIntent {
    Table(TableBatch),
    Assert(Assertion),
    Time(TimeIntent),
    Travel(Travel),
    Hook(HookIntent),
    Party(PartyIntent),
}

impl VttIntent {
    pub fn is_assertion(&self) -> bool {
        matches!(self, Self::Assert(_))
    }
}

pub type VttIntentEnvelope = IntentEnvelope<VttIntent>;

pub type VttHandoffEnvelope = HandoffEnvelope<VttHandoff>;
