use serde::{Deserialize, Serialize};

use isometer_core::Role;
use cosmograph::process::{NATIVE_ABI, Seeding};

pub const SUPPORTED_ABI: u32 = NATIVE_ABI;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub pack: String,
    pub version: String,
    pub abi: u32,
    pub license: String,
    #[serde(default)]
    pub note: String,
    pub processes: Vec<String>,
    #[serde(default)]
    pub expression: Vec<String>,
    #[serde(default)]
    pub fixtures: Vec<String>,
    #[serde(default, skip_serializing_if = "crate::TermTable::is_empty")]
    pub terms: crate::TermTable,
    #[serde(default, skip_serializing_if = "isometer_core::StyleTable::is_empty")]
    pub styles: isometer_core::StyleTable,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub style_rules: Vec<crate::StyleRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affinity: Option<cosmograph::rules::Affinity>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessFile {
    pub namespace: String,
    pub name: String,
    pub expressed_by: Vec<String>,
    pub seeding: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub note: String,
}

pub fn role_of(word: &str) -> Option<Role> {
    match word {
        "mass" => Some(Role::Mass),
        "limb" => Some(Role::Limb),
        "plate" => Some(Role::Plate),
        "sensor" => Some(Role::Sensor),
        _ => None,
    }
}

pub fn seeding_of(word: &str) -> Option<Seeding> {
    match word {
        "geometry" => Some(Seeding::Grown),
        "acquired" => Some(Seeding::Acquired),
        _ => None,
    }
}

impl Manifest {
    pub fn style_sheet(&self) -> crate::StyleSheet {
        crate::StyleSheet {
            styles: self.styles.clone(),
            rules: self.style_rules.clone(),
        }
    }
}
