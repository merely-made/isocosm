use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::appearance::TokenAppearance;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    Ground,
    Prop,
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
    #[serde(default)]
    pub sheets: BTreeMap<TokenId, SheetData>,
    #[serde(default)]
    pub appearances: BTreeMap<TokenId, TokenAppearance>,
    #[serde(default)]
    pub defeated: BTreeSet<TokenId>,
    #[serde(default)]
    pub conditions: BTreeMap<TokenId, BTreeMap<String, i64>>,
    #[serde(default)]
    pub mobility: BTreeMap<TokenId, (u32, u32)>,
    #[serde(default)]
    pub turn_counters: BTreeMap<TokenId, BTreeMap<String, i64>>,
    #[serde(default)]
    pub stances: BTreeMap<TokenId, String>,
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
            sheets: BTreeMap::new(),
            appearances: BTreeMap::new(),
            defeated: BTreeSet::new(),
            conditions: BTreeMap::new(),
            mobility: BTreeMap::new(),
            turn_counters: BTreeMap::new(),
            stances: BTreeMap::new(),
            system_data: BTreeMap::new(),
        }
    }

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

    pub fn set_mobility(&mut self, id: TokenId, mobility: Option<(u32, u32)>) {
        match mobility {
            Some(m) => {
                self.mobility.insert(id, m);
            }
            None => {
                self.mobility.remove(&id);
            }
        }
    }

    pub fn turn_counter(&self, id: TokenId, key: &str) -> i64 {
        self.turn_counters
            .get(&id)
            .and_then(|c| c.get(key))
            .copied()
            .unwrap_or(0)
    }

    pub fn bump_turn_counter(&mut self, id: TokenId, key: &str, delta: i64) {
        let entry = self.turn_counters.entry(id).or_default();
        let v = entry.entry(key.to_owned()).or_insert(0);
        *v += delta;
        if *v == 0 {
            entry.remove(key);
        }
        if entry.is_empty() {
            self.turn_counters.remove(&id);
        }
    }

    pub fn clear_turn_counters(&mut self, id: TokenId) {
        self.turn_counters.remove(&id);
    }

    pub fn stance(&self, id: TokenId) -> Option<&str> {
        self.stances.get(&id).map(String::as_str)
    }

    pub fn set_stance(&mut self, id: TokenId, stance: &str) {
        if stance.is_empty() {
            self.stances.remove(&id);
        } else {
            self.stances.insert(id, stance.to_owned());
        }
    }

    pub fn effective_mobility(&self, id: TokenId, defaults: (u32, u32)) -> (u32, u32) {
        if let Some(&m) = self.mobility.get(&id) {
            return m;
        }
        let sheet = self.sheet(id);
        let read = |key: &str, default: u32| {
            sheet
                .and_then(|s| s.int(key))
                .map(|v| v.max(0) as u32)
                .unwrap_or(default)
        };
        (read("speed", defaults.0), read("sight", defaults.1))
    }

    pub fn is_defeated(&self, id: TokenId) -> bool {
        self.defeated.contains(&id)
    }

    pub fn set_defeated(&mut self, id: TokenId, down: bool) {
        if down {
            self.defeated.insert(id);
        } else {
            self.defeated.remove(&id);
        }
    }

    pub fn sheet(&self, id: TokenId) -> Option<&SheetData> {
        self.sheets.get(&id)
    }

    pub fn set_sheet(&mut self, id: TokenId, sheet: SheetData) {
        self.sheets.insert(id, sheet);
    }

    pub fn set_appearance(
        &mut self,
        id: TokenId,
        sprite: &str,
        appearance: TokenAppearance,
    ) -> Result<(), crate::EventError> {
        let token = self.token_mut(id).ok_or(crate::EventError::UnknownToken(id))?;
        token.sprite = sprite.to_owned();
        if appearance.is_empty() {
            self.appearances.remove(&id);
        } else {
            self.appearances.insert(id, appearance);
        }
        Ok(())
    }

    pub fn apply_delta(&mut self, delta: &crate::sheet::SheetDelta) -> bool {
        match self.sheets.get_mut(&delta.token) {
            Some(sheet) => {
                sheet.add_int(&delta.key, delta.add);
                true
            }
            None => false,
        }
    }

    pub fn intern_tile_kind(&mut self, name: &str) -> TileKindId {
        if let Some(i) = self.tile_kinds.iter().position(|k| k == name) {
            TileKindId(i as u16)
        } else {
            self.tile_kinds.push(name.to_owned());
            TileKindId((self.tile_kinds.len() - 1) as u16)
        }
    }

    pub fn layer_mut(&mut self, layer: Layer) -> &mut TileGrid<TileKindId> {
        match layer {
            Layer::Ground => &mut self.ground,
            Layer::Prop => &mut self.props,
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
    fn turn_counters_bump_read_and_clear() {
        let mut m = MapDocument::new("t", 4, 4);
        let a = TokenId(1);
        assert_eq!(m.turn_counter(a, "actions_spent"), 0, "unset reads zero");

        m.bump_turn_counter(a, "actions_spent", 1);
        m.bump_turn_counter(a, "actions_spent", 1);
        m.bump_turn_counter(a, "strikes", 3);
        assert_eq!(m.turn_counter(a, "actions_spent"), 2);
        assert_eq!(m.turn_counter(a, "strikes"), 3);

        m.bump_turn_counter(a, "actions_spent", -2);
        assert_eq!(m.turn_counter(a, "actions_spent"), 0);
        assert!(m.turn_counters[&a].get("actions_spent").is_none());

        m.clear_turn_counters(a);
        assert_eq!(m.turn_counter(a, "strikes"), 0);
        assert!(m.turn_counters.get(&a).is_none());
    }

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
    fn stance_is_single_valued_and_clears() {
        let mut m = MapDocument::new("t", 4, 4);
        let a = TokenId(1);
        assert_eq!(m.stance(a), None, "no stance by default");
        m.set_stance(a, "scout");
        assert_eq!(m.stance(a), Some("scout"));
        m.set_stance(a, "search");
        assert_eq!(m.stance(a), Some("search"));
        m.set_stance(a, "");
        assert_eq!(m.stance(a), None);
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
    fn a_save_from_before_appearances_loads_and_takes_one() {
        let mut m = MapDocument::new("old", 4, 4);
        m.tokens.push(Token {
            id: TokenId(1),
            at: (1, 1),
            facing: Facing::South,
            sprite: "goblin".to_owned(),
            owner: None,
        });
        let mut json: serde_json::Value = serde_json::to_value(&m).unwrap();
        json.as_object_mut().unwrap().remove("appearances");
        let mut loaded: MapDocument = serde_json::from_value(json).unwrap();
        assert!(loaded.appearances.is_empty());
        assert_eq!(loaded.tokens[0].sprite, "goblin", "the sprite is the class");

        let mut look = TokenAppearance::default();
        look.layers.insert("hair".to_owned(), "hair:long".to_owned());
        loaded.set_appearance(TokenId(1), "knight", look.clone()).unwrap();
        assert_eq!(loaded.tokens[0].sprite, "knight");
        assert_eq!(loaded.appearances.get(&TokenId(1)), Some(&look));
        loaded.set_appearance(TokenId(1), "knight", TokenAppearance::default()).unwrap();
        assert!(loaded.appearances.is_empty());
        assert!(loaded.set_appearance(TokenId(9), "knight", look).is_err());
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
