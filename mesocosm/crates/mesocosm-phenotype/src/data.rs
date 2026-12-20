use std::path::Path;

use serde::de::DeserializeOwned;

pub(crate) fn is_data(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext == "toml" || ext == "json")
}

pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Result<T, ReadError> {
    let bytes = std::fs::read(path).map_err(|error| ReadError::Unreadable(error.to_string()))?;
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("toml") => {
            let text = std::str::from_utf8(&bytes)
                .map_err(|error| ReadError::Malformed(error.to_string()))?;
            toml::from_str(text).map_err(|error| ReadError::Malformed(error.to_string()))
        },
        Some("json") => {
            serde_json::from_slice(&bytes).map_err(|error| ReadError::Malformed(error.to_string()))
        },
        _ => Err(ReadError::Malformed(
            "not a pack data file: expected .toml or .json".to_string(),
        )),
    }
}

pub(crate) enum ReadError {
    Unreadable(String),
    Malformed(String),
}
