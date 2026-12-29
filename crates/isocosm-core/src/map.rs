use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::grid::TileGrid;
use crate::iso::TileCoord;
use crate::sheet::{FieldValue, SheetData};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TileKindId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TokenId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facing {
    #[default]
    South,
    North,
    East,
    West,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    pub id: TokenId,
    pub at: TileCoord,
    pub facing: Facing,
    pub sprite: String,
    pub owner: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapDocument {
    pub name: String,
    pub tile_kinds: Vec<String>,
    pub ground: TileGrid<TileKindId>,
    pub props: TileGrid<TileKindId>,
    pub elevation: TileGrid<u8>,
    pub tokens: Vec<Token>,
    #[serde(flatten)]
    pub rules: RuleRecords,
}

// Sheet rules are also applied in worlds with their own spatial authority.
// The tile editor retains the same serialized fields as before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RuleRecords {
    #[serde(default)]
    pub sheets: BTreeMap<TokenId, SheetData>,
    #[serde(default)]
    pub defeated: BTreeSet<TokenId>,
    #[serde(default)]
    pub conditions: BTreeMap<TokenId, BTreeMap<String, i64>>,
    #[serde(default)]
    pub mobility: BTreeMap<TokenId, (u32, u32)>,
    #[serde(default)]
    pub turn_counters: BTreeMap<TokenId, BTreeMap<String, i64>>,
    #[serde(default)]
    pub system_data: BTreeMap<String, FieldValue>,
}

impl MapDocument {
    pub fn new(name: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            name: name.into(),
            tile_kinds: vec!["empty".to_owned()],
            ground: TileGrid::new(width, height, TileKindId(0)),
            props: TileGrid::new(width, height, TileKindId(0)),
            elevation: TileGrid::new(width, height, 0),
            tokens: Vec::new(),
            rules: RuleRecords::default(),
        }
    }
}

impl std::ops::Deref for MapDocument {
    type Target = RuleRecords;
    fn deref(&self) -> &RuleRecords { &self.rules }
}
impl std::ops::DerefMut for MapDocument {
    fn deref_mut(&mut self) -> &mut RuleRecords { &mut self.rules }
}

impl RuleRecords {
    pub fn has_condition(&self, id: TokenId, name: &str) -> bool {
        self.conditions
            .get(&id)
            .is_some_and(|c| c.contains_key(name))
    }

    pub fn condition_value(&self, id: TokenId, name: &str) -> i64 {
        self.conditions
            .get(&id)
            .and_then(|c| c.get(name))
            .copied()
            .unwrap_or(0)
    }

    pub fn set_condition(&mut self, id: TokenId, name: &str, value: i64) {
        if value > 0 {
            self.conditions
                .entry(id)
                .or_default()
                .insert(name.to_owned(), value);
        } else if let Some(c) = self.conditions.get_mut(&id) {
            c.remove(name);
            if c.is_empty() {
                self.conditions.remove(&id);
            }
        }
    }

    pub fn is_defeated(&self, id: TokenId) -> bool {
        self.defeated.contains(&id)
    }

    pub fn sheet(&self, id: TokenId) -> Option<&SheetData> {
        self.sheets.get(&id)
    }

    pub fn set_sheet(&mut self, id: TokenId, sheet: SheetData) {
        self.sheets.insert(id, sheet);
    }

}

impl MapDocument {
    pub fn intern_tile_kind(&mut self, name: &str) -> TileKindId {
        if let Some(i) = self.tile_kinds.iter().position(|k| k == name) {
            TileKindId(i as u16)
        } else {
            self.tile_kinds.push(name.to_owned());
            TileKindId((self.tile_kinds.len() - 1) as u16)
        }
    }

    pub fn token(&self, id: TokenId) -> Option<&Token> {
        self.tokens.iter().find(|t| t.id == id)
    }

    pub fn token_mut(&mut self, id: TokenId) -> Option<&mut Token> {
        self.tokens.iter_mut().find(|t| t.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_carry_a_magnitude() {
        let mut m = MapDocument::new("t", 4, 4);
        let a = TokenId(1);
        assert_eq!(m.condition_value(a, "frightened"), 0, "absent reads zero");
        assert!(!m.has_condition(a, "frightened"));

        m.set_condition(a, "prone", 1);
        m.set_condition(a, "frightened", 2);
        assert!(m.has_condition(a, "prone"));
        assert_eq!(m.condition_value(a, "frightened"), 2);
        assert_eq!(m.condition_value(a, "prone"), 1);

        m.set_condition(a, "prone", 0);
        assert!(!m.has_condition(a, "prone"));
        m.set_condition(a, "frightened", 0);
        assert!(m.conditions.get(&a).is_none());
    }

    #[test]
    fn intern_reuses_existing_kinds() {
        let mut m = MapDocument::new("t", 4, 4);
        let grass = m.intern_tile_kind("grass");
        let tree = m.intern_tile_kind("tree");
        assert_eq!(m.intern_tile_kind("grass"), grass);
        assert_ne!(grass, tree);
        assert_eq!(m.tile_kinds[0], "empty");
    }

    #[test]
    fn serde_round_trip() {
        let mut m = MapDocument::new("skirmish", 8, 8);
        let grass = m.intern_tile_kind("grass");
        m.ground.set(2, 3, grass);
        m.elevation.set(2, 3, 2);
        m.tokens.push(Token {
            id: TokenId(1),
            at: (2, 3),
            facing: Facing::East,
            sprite: "knight".to_owned(),
            owner: Some("mark".to_owned()),
        });
        let json = serde_json::to_string(&m).unwrap();
        let back: MapDocument = serde_json::from_str(&json).unwrap();
        assert_eq!(back, m);
    }
}
