// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A world's traits and its voxel materials.

use super::{Footprint, Key, Magic};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldTraits {
    pub shape: Key,
    pub scale: Key,
    pub base_unit_micrometres: u64,
    pub static_traits: BTreeSet<Key>,
    pub magic: BTreeMap<Key, Magic>,
    pub canon: wing_glyphs::CanonSpec,
    pub parent_world: Option<Key>,
    pub neighbours: BTreeMap<Key, Key>,
    /// Every site's outline, on worlds with geometry. Absent worlds serialize
    /// and hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footprint: Option<Footprint>,
    /// What a voxel's material id names, by position (ruling 403). Empty in
    /// worlds without terrain, which serialize and hash as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<Material>,
    /// The hunk and site store settings (destructible volumes brief §16).
    /// Absent while every one is its default, so such worlds serialize and
    /// hash as before.
    #[serde(
        default,
        skip_serializing_if = "isometer_core::hunk::Settings::is_default"
    )]
    pub hunks: isometer_core::hunk::Settings,
    /// The material a severed part's voxels take, by the dead class its
    /// tissue is (`crate::hunks::TISSUES`; destructible volumes brief §8).
    /// Empty, a severed part lies as no hunk, and the world serializes and
    /// hashes as before.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tissues: BTreeMap<Key, u8>,
    /// The world's form schemas and its budget of shapes (creature
    /// lineages brief §5.1, §11.2). Empty, no lineage holds a form genome,
    /// and the world serializes and hashes as before.
    #[serde(
        default,
        skip_serializing_if = "crate::lineage::form::FormCatalogue::is_empty"
    )]
    pub forms: crate::lineage::form::FormCatalogue,
    /// The world's declared fields (field substrate brief §6). Empty, it
    /// runs none, and serializes and hashes as before.
    #[serde(default, skip_serializing_if = "super::FieldSchema::is_empty")]
    pub fields: super::FieldSchema,
    /// Where fluids meet what they convert (destructible volumes brief
    /// §11.5). Empty in worlds with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conversions: Vec<super::fields::Conversion>,
}

/// A voxel material: the nis it is, by key, and the lineage it is nis of.
/// A founder may give it a density, the amount one base-unit cell holds,
/// and the matter account that amount moves through (rulings 412 and
/// 739); until both are set, only the dev source edits it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Material {
    pub key: Key,
    pub lineage: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<Key>,
    /// How it flows as cell amounts, if it does (brief §11.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<super::Flow>,
    /// How it burns, if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burn: Option<super::Burn>,
}
