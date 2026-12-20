use serde::{Deserialize, Serialize};
use cosmograph_overlay::{ParticipantHandle, Tick};
use crate::runtime::Envelope;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Input { Envelope(Envelope), Game(GameInput), Graft(crate::runtime::graft::GraftInput), Loop(crate::continuation::LoopInput) }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameInput {
    pub participant: ParticipantHandle,
    pub tick: Tick,
    pub envelope: Option<Envelope>,
    pub advance: bool,
}
