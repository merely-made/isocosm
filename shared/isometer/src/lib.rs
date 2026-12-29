mod anchors;
mod bodies;
mod camera;
mod capture;
mod glyphs;
pub mod hybrid;
pub mod occlusion;
mod producer;
mod query;
mod scene;
mod skin;
#[cfg(test)]
mod test_gpu;
mod tokens;
mod volumes;

pub use anchors::{GlyphAnchor, MAX_GLYPH_ANCHORS};
pub use bodies::{
    Ambient, BodyDisplay, BodyFrameStats, BodyGeometry, BodyLayer, BodyMotion, FootContact,
    GaitRow, LightBlock, LightError, MarchSettings, MaterialPalette, MotorCircuit, MotorInput,
    MotorState, PaletteColour, PartAddress, PartDamage, PointLight, Pose, SceneBody, SceneVolumes,
    SubjectKey, Sun, below_the_eye, eye_of, motor, sample_terrain_height,
};
pub use camera::{Cutaway, Frustum, PerspectivePolicy, Projection, REFERENCE_BODY_HEIGHT, SightlineCut, SlabCamera, SlabWindow, View};
pub use glyphs::{GlyphOrientation, MAX_SPATIAL_GLYPHS, SpatialGlyph, Stroke};
pub use producer::{
    BodySignature, FrameRequest, SCENE_ALPHA, SCENE_ENCODING, SceneProducer, SceneSignature,
    SceneSource,
};
pub use query::{BodyPick, BodyPickError, Pick, QuerySnapshot, QuerySnapshotStats, TerrainHit};
pub use scene::{
    BRICK_BYTES, BrickSource, CapsuleFrame, ColumnTerrain, FramedBricks, GroundBacking,
    GroundTerrain, HorizonBacking, HorizonBand, HorizonKey, HorizonResidency, HorizonShortfall,
    HorizonStats, HostTerrain, PagedTerrain, Rebuild, Residency, ResidencySettings, ResidencyStats,
    Scene, SceneFrame, SceneHost, SceneStats, TerrainRefresh, TerrainSource, VolumeBacking,
    framed_bricks,
};
pub use tokens::{
    MissingLayer, Silhouette, TokenBody, material_colours, mesh_silhouette, scene_volumes,
};
pub use skin::{PartSkin, Skin, SkinBody, SkinRules, derive_pattern_seed, function_marks, skin};
pub use volumes::DeclaredExtentVolumes;

pub use isometer_core::VolumeRef;
pub use isometer_mesh::{Volume, VolumeMap, VolumeSource};

pub use isometer_core as core;
pub use isometer_lens as lens;
pub use isometer_mesh as mesh;
pub use isometer_render as render;
pub use isometer_space as space;
