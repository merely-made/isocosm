pub mod anatomy;
pub mod body;
#[cfg(feature = "fixtures")]
pub mod fixtures;
pub mod figure;
pub mod form;
pub mod ground;
pub mod guarded;
pub mod hunk;
pub mod legs;
pub mod plan;
pub mod skin;
pub mod snapshot;
pub mod style;
pub mod tree;
pub mod wire;

pub use body::{Aabb, AttachError, Attachment, BodyDocument, Part, PartId, VolumeRef, Yaw};
pub use ground::{AIR, BRICK, Brick, Cavity, Ground, ROCK, SOIL, SURFACE_BAND, Terrain};
pub use plan::{BodyPlan, Facing, Role, Symmetry, classify};
pub use skin::PartSkin;
pub use style::{BodyDisplay, Style, StyleTable, UnknownStyle};
pub use wire::{WireError, frame, unframe};

pub const LIGHT_POINTS: usize = 16;

pub use wing_formats::PartOrigin;
