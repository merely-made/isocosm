pub mod continuation;
pub mod borrowed;
pub mod effect_experiment;
#[cfg(feature = "endpoint")]
pub mod endpoint;
pub mod glyphs;
pub mod microbe;
pub mod perception;
pub mod readings;
pub mod refuge;
pub mod review;
pub mod runtime;
mod profile;
pub mod succession;
pub mod spatial;
pub use isometer_tactile::tactile;
pub mod terrain;
pub use isometer_tactile::voxel_profile;
pub mod world_rules;

pub use cosmograph_host::drive::{Advance, Button, Clock, Context, InputRefusal, Named, Pick, Pointed, Press};
pub use runtime::author_spread;
pub use readings::{FlowWindows, JUDGEMENT_TICKS, RETENTION_TICKS, Trend};
pub use review::{Authored, Offer, Proposed, Reading, Review};
pub use mesocosm_phenotype::{StyleRole, StyleSheet, StyleSubject, TermTable};
pub use runtime::{
    DEFAULT_MAX_STEPS_PER_ADVANCE, Need, Passing, Stops, Envelope, Founded, GameSave, Receipt, Refusal, Replayed, Runtime,
};
pub use succession::{Birth, Boundary, Checkpoint, Loss, Occasion};
pub use tactile::{TactileCapsule, TactileError, TactileHit, TactilePick, TactileWorld};

pub fn parse_rings(value: &str) -> Result<Vec<cosmograph::population::dynamics::Ring>, String> {
    use cosmograph::population::dynamics::Ring;
    if value.trim().is_empty() || value.trim() == "none" {
        return Ok(Vec::new());
    }
    value.split(',').map(|pair| {
        pair.trim().split_once(':').and_then(|(reach, step)| {
            Some(Ring { hops: reach.trim().parse().ok()?, step: step.trim().parse().ok()? })
        }).ok_or_else(|| "Use reach:minutes for each ring, such as 1:15, 3:60, or none.".to_string())
    }).collect()
}
