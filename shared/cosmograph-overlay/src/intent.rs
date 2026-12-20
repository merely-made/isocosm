use serde::{Deserialize, Serialize};

use crate::attention::AttentionChange;
use crate::handle::ParticipantHandle;
use crate::tick::Tick;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentEnvelope<I> {
    pub tick: Tick,
    pub participant: ParticipantHandle,
    pub intent: Intent<I>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Intent<I> {
    Attention(AttentionChange),
    Game(I),
}
