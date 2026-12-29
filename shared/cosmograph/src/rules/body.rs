use super::Rules;
use crate::schema::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Seeding {
    Grown,
    Acquired,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Function {
    pub shapes: BTreeSet<Key>,
    pub seeding: Seeding,
}

pub const SHAPES: [&str; 16] = [
    "part-shape:lump",
    "part-shape:rod",
    "part-shape:sheet",
    "part-shape:point",
    "part-shape:tube",
    "part-shape:branch",
    "part-shape:shell",
    "part-shape:joint",
    "part-shape:snout",
    "part-shape:jaw",
    "part-shape:ear",
    "part-shape:horn",
    "part-shape:wing",
    "part-shape:fin",
    "part-shape:crest",
    "part-shape:pincer",
];

pub fn default_shapes() -> BTreeSet<Key> {
    SHAPES.iter().map(|s| s.to_string()).collect()
}

pub fn default_functions() -> BTreeMap<Key, Function> {
    let function = |shapes: &[&str], seeding| Function {
        shapes: shapes.iter().map(|s| format!("part-shape:{s}")).collect(),
        seeding,
    };
    let grown = |shapes: &[&str]| function(shapes, Seeding::Grown);
    [
        ("contract", grown(&["rod", "jaw", "fin", "wing", "pincer"])),
        ("intake", grown(&["lump", "tube", "snout", "jaw"])),
        ("sense", grown(&["point", "ear", "snout"])),
        ("fix", grown(&["sheet"])),
        ("secrete", function(&["sheet"], Seeding::Acquired)),
        ("support", grown(&["horn", "crest", "rod", "shell", "joint", "branch"])),
        ("conduct", grown(&["tube", "branch"])),
        ("gate", grown(&["joint", "tube"])),
        ("store", grown(&["lump"])),
        ("circulate", grown(&["tube", "lump"])),
        ("respire", grown(&["sheet", "branch"])),
        ("excrete", grown(&["tube"])),
        ("reproduce", grown(&["lump"])),
        ("grip", grown(&["pincer", "jaw", "rod", "branch", "joint"])),
        ("adhesion", grown(&["sheet", "point"])),
    ]
    .into_iter()
    .map(|(name, f)| (format!("function:{name}"), f))
    .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyRules {
    pub reference_mass_mg: u64,
    pub reference_segment_voxels: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootStore {
    pub identity: Key,
    pub exposed: u64,
    pub stored: u64,
    pub seed: u64,
    pub ground_y: i32,
}

impl Default for BodyRules {
    fn default() -> Self {
        Self {
            reference_mass_mg: 100,
            reference_segment_voxels: 125,
        }
    }
}

impl Rules {
    pub fn fits(&self, shape: &str, function: &str) -> bool {
        self.functions
            .get(function)
            .is_some_and(|f| f.shapes.contains(shape))
    }

    pub fn grown(&self, shape: &str) -> BTreeSet<Key> {
        let grown = self
            .functions
            .iter()
            .filter(|(_, f)| f.seeding == Seeding::Grown && f.shapes.contains(shape));
        grown.map(|(k, _)| k.clone()).collect()
    }

    pub fn body(&self) -> BodyRules {
        self.body.unwrap_or_default()
    }
}

pub(crate) fn expressing(e: &Entity, function: &str) -> Option<PartId> {
    e.living()
        .find(|(_, p)| p.functions.contains(function))
        .map(|(id, _)| id)
}
