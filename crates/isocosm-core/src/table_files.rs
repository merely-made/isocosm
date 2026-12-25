use crate::table_map::Cell;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

pub const FILE_VALUE: &str = "File";
pub const SAVE: &str = "vtt.file-save";
pub const BRING: &str = "vtt.file-bring";
pub const FILE_LIMIT: usize = 16 * 1024 * 1024;
pub const AREA_SIDE: i64 = 512;
pub const WORLD_FILE: &str = "cosm";
pub const EARLIER_WORLD_FILE: &str = "family";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub site: u64,
    pub min: Cell,
    pub max: Cell,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Save {
    Character { body: u64 },
    Creature { body: u64 },
    Items { body: u64 },
    Journal,
    Vox { area: Area },
    Map { area: Area },
    RegionVox { site: u64 },
    RegionMap { site: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Existing {
    Update,
    Copy,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bring {
    pub name: String,
    pub data: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing: Option<Existing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Cell>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onto: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileNotice {
    Ready {
        serial: u64,
        name: String,
        data: String,
    },
    Already {
        serial: u64,
        who: String,
    },
    Done {
        serial: u64,
        words: String,
    },
}

impl FileNotice {
    pub fn serial(&self) -> u64 {
        match self {
            Self::Ready { serial, .. }
            | Self::Already { serial, .. }
            | Self::Done { serial, .. } => *serial,
        }
    }
}

pub fn file_stem(name: &str) -> String {
    let kept: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '\''))
        .take(48)
        .collect();
    match kept.trim() {
        "" => "Untitled".into(),
        kept => kept.to_owned(),
    }
}

pub fn pack(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

pub fn unpack(text: &str) -> Option<Vec<u8>> {
    STANDARD.decode(text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_of_every_length_survive_packing() {
        let bytes: Vec<u8> = (0..=255).collect();
        for length in 0..bytes.len() {
            let text = pack(&bytes[..length]);
            assert_eq!(unpack(&text).as_deref(), Some(&bytes[..length]), "{text}");
        }
        assert_eq!(pack(b"Ma"), "TWE=");
        assert_eq!(unpack("T!E="), None);
        assert_eq!(unpack("TWE"), None);
    }
}
