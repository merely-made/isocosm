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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footprint: Option<Footprint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<Material>,
    #[serde(
        default,
        skip_serializing_if = "isometer_core::hunk::Settings::is_default"
    )]
    pub hunks: isometer_core::hunk::Settings,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tissues: BTreeMap<Key, u8>,
    #[serde(
        default,
        skip_serializing_if = "crate::lineage::form::FormCatalogue::is_empty"
    )]
    pub forms: crate::lineage::form::FormCatalogue,
    #[serde(default, skip_serializing_if = "super::FieldSchema::is_empty")]
    pub fields: super::FieldSchema,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conversions: Vec<super::fields::Conversion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Material {
    pub key: Key,
    pub lineage: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<Key>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<super::Flow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burn: Option<super::Burn>,
}
