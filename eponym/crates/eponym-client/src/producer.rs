mod handle;
mod policy;
mod source;
mod view;

pub use handle::{Held, SceneHandle, SceneModel};
pub use policy::{Appearance, BODY_MATERIAL, BODY_SCALE, BodyQuality, CameraPolicy, PerspectivePolicy, View};
pub(crate) use policy::BodyPresentation;
pub use source::SceneModelSource;
pub(crate) use source::{scene_pose, BODY_BUDGET, PALETTE};

pub type SceneProducer = isometer::SceneProducer<SceneModelSource>;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod harness;
#[cfg(test)]
mod tests;
