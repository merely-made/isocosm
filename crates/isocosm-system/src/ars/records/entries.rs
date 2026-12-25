use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    pub id: String,
    pub name: String,
    pub ability: String,
    #[serde(default)]
    pub init: i64,
    #[serde(default)]
    pub attack: i64,
    #[serde(default)]
    pub defense: i64,
    #[serde(default)]
    pub damage: i64,
    #[serde(default)]
    pub strength: i64,
    #[serde(default)]
    pub load: u32,
    #[serde(default)]
    pub cost: String,
    #[serde(default)]
    pub range: i64,
    #[serde(default)]
    pub missile: bool,
    #[serde(default)]
    pub shield: bool,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armor {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub partial_protection: i64,
    #[serde(default)]
    pub partial_load: u32,
    #[serde(default)]
    pub full_protection: i64,
    #[serde(default)]
    pub full_load: u32,
    #[serde(default)]
    pub cost: String,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Chosen {
    pub id: String,
    pub name: String,
    pub target: String,
    pub free: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Scored {
    pub id: String,
    pub name: String,
    pub score: i64,
    pub specialty: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Known {
    pub id: String,
    pub name: String,
    pub level: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub house: Option<String>,
    pub age: u32,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub confidence: u32,
    #[serde(default)]
    pub confidence_points: u32,
    pub characteristics: BTreeMap<String, i64>,
    #[serde(default)]
    pub virtues: Vec<Chosen>,
    #[serde(default)]
    pub personality: Vec<Scored>,
    #[serde(default)]
    pub abilities: Vec<Scored>,
    #[serde(default)]
    pub arts: BTreeMap<String, u32>,
    #[serde(default)]
    pub spells: Vec<Known>,
    #[serde(default)]
    pub equipment: Vec<String>,
    #[serde(default)]
    pub weapons: Vec<String>,
    #[serde(default)]
    pub armor: String,
    #[serde(default)]
    pub full_armor: bool,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Attack {
    pub name: String,
    pub init: i64,
    pub attack: Option<i64>,
    pub defense: Option<i64>,
    pub damage: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Power {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Creature {
    pub id: String,
    pub name: String,
    pub realm: String,
    #[serde(default)]
    pub might: i64,
    #[serde(default)]
    pub might_form: String,
    pub characteristics: BTreeMap<String, i64>,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub confidence: u32,
    #[serde(default)]
    pub confidence_points: u32,
    #[serde(default)]
    pub virtues: String,
    #[serde(default)]
    pub qualities: String,
    #[serde(default)]
    pub personality: Vec<Scored>,
    #[serde(default)]
    pub reputations: String,
    #[serde(default)]
    pub attacks: Vec<Attack>,
    #[serde(default)]
    pub soak: i64,
    #[serde(default)]
    pub fatigue: String,
    #[serde(default)]
    pub wounds: String,
    #[serde(default)]
    pub abilities: Vec<Scored>,
    #[serde(default)]
    pub powers: Vec<Power>,
    #[serde(default)]
    pub vis: String,
    #[serde(default)]
    pub appearance: String,
    #[serde(default)]
    pub source: Option<String>,
}
