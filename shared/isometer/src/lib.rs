// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! The games wing's shared scene: one orthographic slab, one world cut, one
//! depth attachment.
//!
//! What lives here is the geometry every vessel agrees on — where the camera
//! is, how far it reaches, what it culls against, and how a body document's
//! volumes are resolved. What does not live here is any product's world:
//! Mesocosm's `CameraMode` presets, Eponym's `CameraPolicy` and Isocosm's
//! board all stay in their own hosts and hand this crate a forward vector.
//!
//! See `mesocosm/design_docs/2026-09-14_isometer_extraction_plan.md`.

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
    BodyDisplay, BodyFrameStats, BodyGeometry, BodyLayer, LightBlock, LightError, PointLight, Sun, Ambient, MarchSettings, MaterialPalette, PaletteColour, PartAddress, PartDamage, Pose, SceneBody, below_the_eye, eye_of,
    SceneVolumes, SubjectKey,
};
pub use camera::{Cutaway, Frustum, PerspectivePolicy, Projection, REFERENCE_BODY_HEIGHT, SlabCamera, SlabWindow, View};
pub use glyphs::{GlyphOrientation, MAX_SPATIAL_GLYPHS, SpatialGlyph, Stroke};
pub use producer::{
    BodySignature, FrameRequest, SCENE_ALPHA, SCENE_ENCODING, SceneProducer, SceneSignature,
    SceneSource,
};
pub use query::{BodyPick, BodyPickError, Pick, QuerySnapshot, QuerySnapshotStats, TerrainHit};
pub use scene::{
    BRICK_BYTES, BandStats, BrickSource, CapsuleFrame, ColumnTerrain, FramedBricks, GroundTerrain,
    HostTerrain, PagedTerrain, Rebuild, Residency, ResidencySettings, ResidencyStats, Scene,
    SceneFrame, SceneHost, SceneStats, TerrainBands, TerrainRefresh, TerrainSource, framed_bricks,
};
pub use tokens::{
    MissingLayer, Silhouette, TokenBody, material_colours, mesh_silhouette, scene_volumes,
};
pub use skin::{PartSkin, Skin, SkinBody, SkinRules, function_marks, skin};
pub use volumes::DeclaredExtentVolumes;

/// The volume seam, re-exported so a producer needs one crate in scope.
pub use isometer_core::VolumeRef;
pub use isometer_mesh::{Volume, VolumeMap, VolumeSource};

/// The family, reached through the facade: a product takes `isometer` alone
/// and names `isometer::mesh`, `isometer::render`, `isometer::lens` and
/// `isometer::core` rather than four path rows of its own.
pub use isometer_core as core;
pub use isometer_lens as lens;
pub use isometer_mesh as mesh;
pub use isometer_render as render;
pub use isometer_space as space;
