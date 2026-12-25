use serde::{Deserialize, Serialize};

pub const BADGE: &str = "encounter-board-v1";
pub const VALUE: &str = "Board";
pub const HUNK_VALUE: &str = "Hunks";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkLayer {
    pub site: u64,
    pub terrain: Vec<TerrainCell>,
    pub hunks: Vec<HunkCell>,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerrainCell {
    pub at: [i64; 3],
    pub material: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkCell {
    pub id: u64,
    pub at: [i64; 3],
    pub material: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<[i64; 3]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncounterBoard {
    pub site: u64,
    pub cells_per_square: u32,
    pub cells: Vec<BoardCell>,
    pub tokens: Vec<BoardToken>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardCell {
    pub at: [i64; 3],
    pub stride: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardToken {
    pub body: u64,
    pub name: String,
    pub at: [i64; 3],
    pub active: bool,
}
