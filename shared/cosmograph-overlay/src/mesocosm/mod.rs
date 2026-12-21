mod act;
mod checkpoint;
mod dev;
mod handoff;
mod nudge;
mod terrain;

pub use act::{PlayerAct, PlayerActKind};
pub use checkpoint::{
    BirthAnswer, CheckpointAnswer, CheckpointAnswerKind, DeathAnswer, RevisionAnswer,
};
pub use dev::DevIntent;
pub use handoff::MesocosmHandoff;
pub use nudge::{Nudge, NudgeMeaning, NudgeTarget, Sighting};
pub use terrain::{TerrainGeometry, TerrainShape};

use serde::{Deserialize, Serialize};

use crate::{HandoffEnvelope, IntentEnvelope};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MesocosmIntent {
    Nudge(Nudge),
    Act(PlayerAct),
    Checkpoint(CheckpointAnswer),
    Dev(DevIntent),
}

impl MesocosmIntent {
    pub fn is_dev(&self) -> bool {
        matches!(self, Self::Dev(_))
    }
}

pub type MesocosmIntentEnvelope = IntentEnvelope<MesocosmIntent>;

pub type MesocosmHandoffEnvelope = HandoffEnvelope<MesocosmHandoff>;
