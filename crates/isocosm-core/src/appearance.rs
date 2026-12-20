use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TokenAppearance {
    #[serde(default)]
    pub layers: BTreeMap<String, String>,
    #[serde(default)]
    pub palette: BTreeMap<u8, [u8; 3]>,
}

impl TokenAppearance {
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty() && self.palette.is_empty()
    }
}
