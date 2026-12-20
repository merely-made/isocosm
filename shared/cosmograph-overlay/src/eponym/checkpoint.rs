use serde::{Deserialize, Serialize};

use crate::{EntityHandle, LineageHandle, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeCheckpoint {
    First(FirstLife),
    Death(Succession),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstLife {
    pub start: StartTime,
    pub begins_as: LifeChoice,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StartTime {
    Habitability,
    #[default]
    Society,
    At(Tick),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeChoice {
    Outsider,
    Birth { lineage: LineageHandle },
    Denizen(EntityHandle),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Succession {
    pub of: EntityHandle,
    pub next: Successor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Successor {
    Companion(EntityHandle),
    Another(LifeChoice),
    NewWorld,
}
