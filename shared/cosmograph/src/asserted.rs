use crate::{Result, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub use crate::schema::Authored;

mod apply;
mod character;
mod fold;
mod held;
pub use fold::{Asserted, Refused};
pub use held::Records;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Assertion {
    Faction(Faction),
    Fact(Fact),
    Place(Place),
    Route(Route),
    Character(Character),
    Law(Law),
    History(HistoryLine),
    Edit(MapEdit),
    Storylet(Applied),
    PackForced(Applied),
    StockOwnership(crate::projects::StockLot),
    SpreadOwnership { identity: crate::spread::Identity, lot: crate::projects::StockLot },
}

impl Assertion {
    pub fn key(&self) -> &str {
        match self {
            Self::Faction(f) => &f.authored.key,
            Self::Fact(f) => &f.key,
            Self::Place(p) => &p.key,
            Self::Route(r) => &r.key,
            Self::Character(c) => &c.key,
            Self::Law(l) => &l.key,
            Self::History(h) => &h.key,
            Self::Edit(m) => &m.key,
            Self::Storylet(a) | Self::PackForced(a) => &a.key,
            Self::StockOwnership(lot) => &lot.key,
            Self::SpreadOwnership { lot, .. } => &lot.key,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MapEdit {
    pub key: Key,
    pub place: Key,
    pub cells: Vec<CellEdit>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellEdit {
    pub at: [i32; 3],
    pub kind: Key,
    pub height: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Applied {
    pub key: Key,
    pub source: Key,
    pub asserts: Vec<Assertion>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Faction {
    pub authored: Authored,
    pub governance: Key,
    pub focus: BTreeSet<Key>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fact {
    pub about: Key,
    pub key: Key,
    pub kind: Key,
    pub text: String,
    pub tags: BTreeSet<Key>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub key: Key,
    pub name: String,
    pub tags: BTreeSet<Key>,
    pub map: Option<Key>,
    pub position: Option<(i32, i32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Route {
    pub key: Key,
    pub from: Key,
    pub to: Key,
    pub tags: BTreeSet<Key>,
    pub weight: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(default)]
pub struct Character {
    pub key: Key,
    pub name: String,
    pub tags: BTreeSet<Key>,
    pub faction: Option<Key>,
    pub place: Option<Key>,
    pub table: Option<CharacterTable>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(default)]
pub struct CharacterTable {
    pub cell: [i32; 3],
    pub owner: Option<Id>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Law {
    pub key: Key,
    pub name: String,
    pub text: String,
    pub tags: BTreeSet<Key>,
    pub parameters: BTreeMap<Key, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryLine {
    pub key: Key,
    pub time: i64,
    pub kind: Key,
    pub text: String,
    pub participants: Vec<Key>,
    pub place: Option<Key>,
    pub tags: BTreeSet<Key>,
}

impl HistoryLine {
    pub fn event_key(&self) -> Key {
        format!("line:{}", self.key)
    }
}

fn cause(key: &str) -> Key {
    format!("assert:{key}")
}

fn held<T: PartialEq>(held: &T, new: &T, what: &str, key: &str) -> Result<bool> {
    match held == new {
        true => Ok(false),
        false => Err(format!("{what} {key} is asserted otherwise")),
    }
}

impl Simulation {
    pub(crate) fn assert(&mut self, assertion: &Assertion) -> Result<String> {
        let at = |kind: &str, id: Id| format!("{kind}:{id}");
        match assertion {
            Assertion::Faction(f) => self.assert_faction(f).map(|id| at("polity", id)),
            Assertion::Fact(f) => self.assert_fact(f).map(|()| format!("fact:{}", f.key)),
            Assertion::Place(p) => self.assert_place(p).map(|id| at("site", id)),
            Assertion::Route(r) => self.assert_route(r).map(|()| format!("route:{}", r.key)),
            Assertion::Character(c) => self.assert_character(c).map(|id| at("entity", id)),
            Assertion::Law(l) => self.assert_law(l).map(|()| format!("law:{}", l.key)),
            Assertion::History(h) => self.assert_line(h),
            Assertion::Edit(m) => self.assert_map(m).map(|()| format!("map:{}", m.key)),
            Assertion::Storylet(a) => self.assert_group(a, false),
            Assertion::PackForced(a) => self.assert_group(a, true),
            Assertion::StockOwnership(lot) => crate::society().and_then(|()| self.assert_stock_ownership(lot)),
            Assertion::SpreadOwnership { identity, lot } =>
                crate::society().and_then(|()| self.assert_spread_ownership(identity, lot)),
        }
    }
}

#[cfg(test)]
mod tests;
