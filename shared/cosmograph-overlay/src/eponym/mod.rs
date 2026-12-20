mod act;
mod actuation;
mod agree;
mod ask;
mod checkpoint;
mod handoff;
mod project;
mod telling;
mod stock;

pub use act::{KnowingAct, PlayerAct, PlayerActKind};
pub use actuation::{ActTarget, Actuation, Motion, TimedAct};
pub use agree::{AgreementAct, Deed, DeedKey, EndReason};
pub use ask::{AgreementHandle, Proposal, Term, TermSide, WorkKey};
pub use checkpoint::{FirstLife, LifeCheckpoint, LifeChoice, StartTime, Succession, Successor};
pub use handoff::{Blow, EponymHandoff};
pub use project::{ProjectAct, ProjectCarry, ProjectConsent, ProjectHandle, ProjectOwner};
pub use telling::{Claim, Manner, Telling};
pub use stock::StockAct;

use serde::{Deserialize, Serialize};

use crate::{EntityHandle, HandoffEnvelope, IntentEnvelope};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EponymIntent {
    Drive(Actuation),
    Ask(Proposal),
    Agree(AgreementAct),
    Deed(Deed),
    Tell(Telling),
    Know(KnowingAct),
    Act(PlayerAct),
    Checkpoint(LifeCheckpoint),
    Creative(CreativeIntent),
    Project(ProjectAct),
    ProjectCarry(ProjectCarry),
    ProjectConsent(ProjectConsent),
    StockAct(StockAct),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreativeIntent {
    TagIn { to: EntityHandle },
    TagOut,
}

impl EponymIntent {
    pub fn is_creative(&self) -> bool {
        matches!(self, Self::Creative(_))
    }
}

pub type EponymIntentEnvelope = IntentEnvelope<EponymIntent>;

pub type EponymHandoffEnvelope = HandoffEnvelope<EponymHandoff>;
