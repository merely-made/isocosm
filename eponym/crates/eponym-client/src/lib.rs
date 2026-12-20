#[cfg(feature = "r1-proof")]
mod brick;
pub mod crossing;
pub mod equipment_store;
pub mod frame_health;
pub mod gpu;
pub mod probe;
pub mod producer;
pub mod borrowed;
#[cfg(feature = "r1-proof")]
pub mod residency;
pub mod room;
pub mod round;
pub mod scene;

pub use probe::{Probe, ProbeError, Save, TICKS, TRACE};
pub use room::{Room, RoomError};
pub use eponym_motion::SOLVER as MOTION_SOLVER;
