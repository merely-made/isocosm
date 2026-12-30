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

pub const SHAPES: [&str; 8] = [
    "part-shape:lump",
    "part-shape:rod",
    "part-shape:sheet",
    "part-shape:point",
    "part-shape:tube",
    "part-shape:branch",
    "part-shape:shell",
    "part-shape:joint",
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
        ("contract", grown(&["rod"])),
        ("intake", grown(&["lump", "tube"])),
        ("sense", grown(&["point"])),
        ("fix", grown(&["sheet"])),
        ("secrete", function(&["sheet"], Seeding::Acquired)),
        ("support", grown(&["rod", "shell", "joint", "branch"])),
        ("conduct", grown(&["tube", "branch"])),
        ("gate", grown(&["joint", "tube"])),
        ("store", grown(&["lump"])),
        ("circulate", grown(&["tube", "lump"])),
        ("respire", grown(&["sheet", "branch"])),
        ("excrete", grown(&["tube"])),
        ("reproduce", grown(&["lump"])),
        ("grip", grown(&["rod", "branch", "joint"])),
        ("adhesion", grown(&["sheet", "point"])),
    ]
    .into_iter()
    .map(|(name, f)| (format!("function:{name}"), f))
    .collect()
}

pub const DEFAULT_LIMB_BEARING_VOXELS_PER_AREA: u64 = 125;
pub const DEFAULT_PAD_BEARING_VOXELS_PER_CELL: u64 = 180;
pub const DEFAULT_CONDUCT_CELLS_PER_MEMORY: u32 = 2;
pub const DEFAULT_CONDUCT_CELLS_PER_READY: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyRules {
    pub reference_mass_mg: u64,
    pub reference_segment_voxels: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limb_bearing_voxels_per_area: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_bearing_voxels_per_cell: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conduct_cells_per_memory: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conduct_cells_per_ready: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResponseCapacity {
    pub remembered: u32,
    pub ready: u32,
    pub reachable_sense_cells: u32,
    pub reachable_conduct_cells: u32,
    pub reachable_gate_cells: u32,
    pub slow_signaling: bool,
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
            limb_bearing_voxels_per_area: None,
            pad_bearing_voxels_per_cell: None,
            conduct_cells_per_memory: None,
            conduct_cells_per_ready: None,
        }
    }
}

impl BodyRules {
    #[must_use]
    pub fn limb_bearing_voxels_per_area(self) -> u64 {
        self.limb_bearing_voxels_per_area
            .unwrap_or(DEFAULT_LIMB_BEARING_VOXELS_PER_AREA)
    }

    #[must_use]
    pub fn pad_bearing_voxels_per_cell(self) -> u64 {
        self.pad_bearing_voxels_per_cell
            .unwrap_or(DEFAULT_PAD_BEARING_VOXELS_PER_CELL)
    }

    #[must_use]
    pub fn conduct_cells_per_memory(self) -> u32 {
        self.conduct_cells_per_memory
            .unwrap_or(DEFAULT_CONDUCT_CELLS_PER_MEMORY)
            .max(1)
    }

    #[must_use]
    pub fn conduct_cells_per_ready(self) -> u32 {
        self.conduct_cells_per_ready
            .unwrap_or(DEFAULT_CONDUCT_CELLS_PER_READY)
            .max(1)
    }

    #[must_use]
    pub fn mass_for_voxels(self, voxels: u128) -> u128 {
        voxels * u128::from(self.reference_mass_mg)
            / u128::from(self.reference_segment_voxels.max(1))
    }
}

#[must_use]
pub fn response_capacity(e: &Entity, rules: &Rules) -> ResponseCapacity {
    let open = |id: PartId| {
        if !e.lives(id) {
            return false;
        }
        let Some(part) = e.parts.get(&id) else {
            return false;
        };
        if rules.carriage.is_some() {
            crate::systems::capacity(e.extent(id), part, rules) > 0
        } else {
            crate::anatomy::living_cells(e.extent(id), part) > 0
        }
    };
    let mut reached = BTreeSet::new();
    let mut queue = Vec::new();
    for (id, part) in e.living() {
        if part.cells.get("function:sense").copied().unwrap_or(0) > 0
            && open(id)
            && reached.insert(id)
        {
            queue.push(id);
        }
    }
    while let Some(at) = queue.pop() {
        for next in e.parent_of(at).into_iter().chain(e.children_of(at)) {
            if open(next) && reached.insert(next) {
                queue.push(next);
            }
        }
    }
    let mut reachable_sense_cells = 0u32;
    let mut reachable_conduct_cells = 0u32;
    let mut reachable_gate_cells = 0u32;
    for id in reached {
        let part = &e.parts[&id];
        reachable_sense_cells = reachable_sense_cells
            .saturating_add(part.cells.get("function:sense").copied().unwrap_or(0));
        reachable_conduct_cells = reachable_conduct_cells
            .saturating_add(part.cells.get("function:conduct").copied().unwrap_or(0));
        reachable_gate_cells = reachable_gate_cells
            .saturating_add(part.cells.get("function:gate").copied().unwrap_or(0));
    }
    if reachable_sense_cells == 0 {
        return ResponseCapacity::default();
    }
    let b = rules.body();
    let pool = reachable_conduct_cells.saturating_add(reachable_gate_cells);
    let remembered = pool / b.conduct_cells_per_memory();
    if remembered == 0 {
        return ResponseCapacity {
            remembered: 0,
            ready: 0,
            reachable_sense_cells,
            reachable_conduct_cells,
            reachable_gate_cells,
            slow_signaling: false,
        };
    }
    let slow_signaling = reachable_conduct_cells == 0;
    let raw_ready = 1u32
        .saturating_add(reachable_gate_cells)
        .saturating_add(reachable_conduct_cells / b.conduct_cells_per_ready());
    let scaled_ready = if slow_signaling {
        (raw_ready / 2).max(1)
    } else {
        raw_ready
    };
    ResponseCapacity {
        remembered,
        ready: remembered.min(scaled_ready),
        reachable_sense_cells,
        reachable_conduct_cells,
        reachable_gate_cells,
        slow_signaling,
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
