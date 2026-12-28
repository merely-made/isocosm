use std::collections::BTreeMap;

use crate::PartId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSkin {
    pub part: PartId,
    pub matter: BTreeMap<String, u64>,
    pub functions: BTreeMap<String, u32>,
    pub capacity: u32,
    pub shape: String,
    pub form_genes: Vec<(String, i32)>,
    pub form_seed: u64,
    pub color_seed: u64,
    pub pattern_seed: u64,
    pub motion_seed: u64,
}

impl PartSkin {
    pub fn new(part: PartId) -> Self {
        Self {
            part,
            matter: BTreeMap::new(),
            functions: BTreeMap::new(),
            capacity: 0,
            shape: String::new(),
            form_genes: Vec::new(),
            form_seed: 0,
            color_seed: 0,
            pattern_seed: 0,
            motion_seed: 0,
        }
    }
}
