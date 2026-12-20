use serde::{Deserialize, Serialize};

use crate::handle::{CandidateHandle, EntityHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointAnswer {
    pub entity: EntityHandle,
    pub kind: CheckpointAnswerKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckpointAnswerKind {
    Birth(BirthAnswer),
    Death(DeathAnswer),
    EpochReview(RevisionAnswer),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BirthAnswer {
    KeepParent,
    TakeOffspring,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeathAnswer {
    pub next: EntityHandle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionAnswer {
    pub revision: CandidateHandle,
}
