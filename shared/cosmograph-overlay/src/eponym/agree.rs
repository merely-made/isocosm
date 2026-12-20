use serde::{Deserialize, Serialize};

use super::ask::{AgreementHandle, Proposal, Term};
use crate::{EntityHandle, PlaceHandle};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgreementAct {
    Form(Proposal),
    Renegotiate {
        agreement: AgreementHandle,
        by: EntityHandle,
        terms: Vec<Term>,
    },
    End {
        agreement: AgreementHandle,
        by: EntityHandle,
        why: EndReason,
    },
    Home {
        proposal: Proposal,
        dwelling: PlaceHandle,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndReason {
    Withdrawn,
    Resigned,
    WorkDone,
    PremisesChanged,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deed {
    pub doer: EntityHandle,
    pub toward: Option<EntityHandle>,
    pub kind: DeedKey,
    pub under: Option<AgreementHandle>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DeedKey(pub String);
