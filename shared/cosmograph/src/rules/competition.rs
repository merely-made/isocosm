use super::Query;
use crate::schema::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Competitor {
    pub identity: Key,
    pub body: Key,
    pub hungry: Query,
    pub eat: Key,
    pub share: Key,
    pub spend: Key,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Competition {
    pub ration: u64,
    pub contest: Key,
    pub margin: u64,
    pub cost: u64,
    pub round: Key,
    pub upset: u32,
    pub advantage: u64,
    pub kinds: Vec<Competitor>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Similitude {
    pub default_bound: u32,
    pub bounds: BTreeMap<Key, u32>,
}

impl Similitude {
    pub fn bound(&self, reading: &str) -> u32 {
        self.bounds
            .get(reading)
            .copied()
            .unwrap_or(self.default_bound)
    }
}
