use serde::{Deserialize, Serialize};

use crate::{EntityHandle, ParticipantHandle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seat {
    Player,
    CreativeObserver,
    Dm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrdinaryAccess {
    pub participant: ParticipantHandle,
    pub seat: Seat,
    pub subject: Option<EntityHandle>,
}
