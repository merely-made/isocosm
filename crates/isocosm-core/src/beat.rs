use serde::{Deserialize, Serialize};

use crate::map::TokenId;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    pub token: TokenId,
    pub name: String,
}

impl Beat {
    pub fn new(token: TokenId, name: impl Into<String>) -> Self {
        Self {
            token,
            name: name.into(),
        }
    }
}
