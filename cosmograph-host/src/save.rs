use std::collections::BTreeMap;

use cosmograph::history::Saved as NativeSaved;
use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u32 = 1;

pub trait ImportSave {
    fn into_world_save(self) -> Result<WorldSave, String>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldSave {
    pub format: u32,
    pub native: NativeSaved,
    pub sections: BTreeMap<String, Vec<u8>>,
}

impl WorldSave {
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|why| why.to_string())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(bytes).map_err(|why| why.to_string())
    }
}
