use super::{Key, Tick};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Learned {
    pub settled: Tick,
    pub weights: BTreeMap<u32, i32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub acts: BTreeMap<Key, i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Pending>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fresh_weights: BTreeMap<u32, i32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fresh_acts: BTreeMap<Key, i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Pending {
    pub act: Key,
    pub since: Tick,
}

impl Learned {
    pub fn is_empty(&self) -> bool {
        self.weights.is_empty() && self.acts.is_empty() && self.pending.is_none() && !self.has_fresh()
    }

    pub(crate) fn has_fresh(&self) -> bool {
        !self.fresh_weights.is_empty() || !self.fresh_acts.is_empty()
    }
}
