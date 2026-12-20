use std::collections::BTreeMap;

use crate::PartId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSkin {
    pub part: PartId,
    pub matter: BTreeMap<String, u64>,
    pub functions: BTreeMap<String, u32>,
    pub capacity: u32,
}

impl PartSkin {
    pub fn new(part: PartId) -> Self {
        Self { part, matter: BTreeMap::new(), functions: BTreeMap::new(), capacity: 0 }
    }
}
