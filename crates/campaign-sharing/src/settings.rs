use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cosmograph_host::file_save;
use serde::{Deserialize, Serialize};

use crate::told;

/// What this device remembers about sharing, beside the campaigns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    pub on: bool,
    pub device: String,
    /// The identity the campaigns are shared under.
    pub persona: Option<String>,
    /// Campaigns to share that Djinn has not taken yet.
    pub waiting: BTreeSet<String>,
    pub named: BTreeMap<String, Named>,
}

/// The name a campaign last had in common, and the name of its file here,
/// which differs when another campaign already used that one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Named {
    pub name: String,
    pub here: String,
    pub away: bool,
}

impl Settings {
    pub fn read(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            let ids = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()];
            return Ok(Self {
                on: false,
                device: ids.map(|id| id.simple().to_string()).concat(),
                persona: None,
                waiting: BTreeSet::new(),
                named: BTreeMap::new(),
            });
        }
        serde_json::from_slice(&std::fs::read(path).map_err(told)?).map_err(told)
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(told)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(told)?;
        file_save::replace(path, &bytes).map_err(told)
    }
}
