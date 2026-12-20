use crate::{AttentionChange, EntityHandle, ParticipantHandle, PlaceHandle, Pointable, Tick};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct WindowHandle(pub u64);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowAttention {
    pub pinned: BTreeSet<Pointable>,
    pub examined: Option<PlaceHandle>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAttention {
    pub participant: ParticipantHandle,
    pub played: BTreeSet<EntityHandle>,
    pub pinned: BTreeSet<Pointable>,
    pub examined: BTreeSet<PlaceHandle>,
    pub care: BTreeSet<Pointable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowAttentionEnvelope {
    pub tick: Tick,
    pub participant: ParticipantHandle,
    pub window: WindowHandle,
    pub change: AttentionChange,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseWindowEnvelope {
    pub tick: Tick,
    pub participant: ParticipantHandle,
    pub window: WindowHandle,
}
