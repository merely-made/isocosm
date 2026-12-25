use serde::{Deserialize, Serialize};

pub const SHEET_VALUE: &str = "Sheet view";
pub const FIGHT_VALUE: &str = "Fight view";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SheetView {
    pub body: u64,
    pub name: String,
    pub summary: String,
    pub health: Option<Meter>,
    pub stats: Vec<SheetLine>,
    pub groups: Vec<SheetGroup>,
    pub notes: Vec<String>,
    pub changes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meter {
    pub label: String,
    pub now: i64,
    pub most: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SheetGroup {
    pub title: String,
    pub lines: Vec<SheetLine>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SheetLine {
    pub label: String,
    pub value: String,
    pub detail: String,
    pub action: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FightView {
    pub round: u32,
    pub turn: Option<u64>,
    pub order: Vec<FightTurn>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FightTurn {
    pub body: u64,
    pub name: String,
    pub score: i64,
    pub left: String,
    pub down: bool,
}
