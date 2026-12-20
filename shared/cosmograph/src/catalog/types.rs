use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Site {
    Contact,
    Eaten,
    Death,
    Soil,
    Eating,
}

impl Site {
    pub const ALL: [Site; 5] = [Site::Contact, Site::Eaten, Site::Death, Site::Soil, Site::Eating];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    Competition,
    Defence,
    PredatorPrey,
    Detritus,
    Mutualism,
    Parasite,
    Succession,
}

impl Model {
    pub const ALL: [Model; 7] = [
        Model::Competition,
        Model::Defence,
        Model::PredatorPrey,
        Model::Detritus,
        Model::Mutualism,
        Model::Parasite,
        Model::Succession,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Structure,
    Chemistry,
    Metabolism,
    Behaviour,
    Lifehistory,
    Symbiosis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    Harm,
    Nourish,
    Resource,
    Signal,
    Shelter,
    Transport,
    Structure,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Expressible { via: Vec<String> },
    NeedsRule { mechanic: String },
    Proposed { process: String },
}

impl Status {
    pub fn word(&self) -> &'static str {
        match self {
            Status::Expressible { .. } => "expressible",
            Status::NeedsRule { .. } => "needs_rule",
            Status::Proposed { .. } => "proposed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    Authored,
    Generated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Affected {
    Eater,
    Host,
    Prey,
    Toucher,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub affected: Affected,
    pub requires: String,
    #[serde(default)]
    pub inverted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stacking {
    Stack,
    Refresh,
    Strongest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timing {
    pub onset: u32,
    pub intensity: u32,
    pub duration: u32,
    pub decay: u32,
    pub stacking: Stacking,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Crush,
    Pierce,
    Inject,
    Toxin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Attack,
    Defend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strength {
    pub kind: Kind,
    pub role: Role,
    pub amount: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TraitRow {
    pub key: String,
    pub summary: String,
    pub category: Category,
    pub process: String,
    pub shape: String,
    pub kingdoms: Vec<String>,
    pub models: Vec<Model>,
    pub sites: Vec<Site>,
    #[serde(default)]
    pub admits: Vec<String>,
    #[serde(default)]
    pub emits: Vec<String>,
    pub cost_mg: u32,
    #[serde(default)]
    pub reads: Vec<String>,
    pub analogue: String,
    #[serde(default)]
    pub via: Vec<String>,
    #[serde(default)]
    pub needs: Option<String>,
    #[serde(default)]
    pub unlocks: Vec<String>,
    #[serde(default)]
    pub strengths: Vec<Strength>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light_response: Option<crate::process::LightResponse>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EffectRow {
    pub key: String,
    pub summary: String,
    pub site: Site,
    pub class: Class,
    pub models: Vec<Model>,
    pub accepts: Vec<Category>,
    #[serde(default)]
    pub processes: Vec<String>,
    #[serde(default)]
    pub only: Vec<String>,
    #[serde(default)]
    pub kingdoms: Vec<String>,
    #[serde(default)]
    pub admits: Vec<String>,
    #[serde(default)]
    pub emits: Vec<String>,
    pub cost_mg: u32,
    pub analogue: String,
    #[serde(default)]
    pub via: Vec<String>,
    #[serde(default)]
    pub needs: Option<String>,
    #[serde(default)]
    pub gates: Vec<Gate>,
    #[serde(default)]
    pub timing: Option<Timing>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PartRow {
    pub key: String,
    pub kingdom: String,
    pub process: String,
    pub shape: String,
    pub traits: Vec<String>,
    #[serde(default)]
    pub effects: BTreeMap<Site, Vec<String>>,
    #[serde(default)]
    pub admits: Vec<String>,
    #[serde(default)]
    pub emits: Vec<String>,
    #[serde(default)]
    pub cost_mg: Option<u32>,
    pub models: Vec<Model>,
    pub analogue: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mechanic {
    pub key: String,
    pub summary: String,
    #[serde(default)]
    pub cites: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Good {
    pub key: String,
    pub carried: crate::process::Carried,
    pub summary: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub key: String,
    pub weight: i64,
    pub when: crate::rules::Query,
    pub summary: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kingdom {
    pub key: String,
    pub living: std::collections::BTreeMap<String, u32>,
    pub rules: [u8; 2],
    pub operators: std::collections::BTreeMap<String, u32>,
    #[serde(default)]
    pub bounds: std::collections::BTreeMap<String, [u16; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposedProcess {
    pub key: String,
    pub summary: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trait {
    pub key: String,
    pub summary: String,
    pub category: Category,
    pub process: String,
    pub shape: String,
    pub kingdoms: Vec<String>,
    pub models: Vec<Model>,
    pub sites: Vec<Site>,
    pub admits: Vec<String>,
    pub emits: Vec<String>,
    pub cost_mg: u32,
    pub reads: Vec<String>,
    pub analogue: String,
    pub via: Vec<String>,
    pub needs: Option<String>,
    pub unlocks: Vec<String>,
    pub strengths: Vec<Strength>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light_response: Option<crate::process::LightResponse>,
    pub status: Status,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Effect {
    pub key: String,
    pub summary: String,
    pub site: Site,
    pub class: Class,
    pub models: Vec<Model>,
    pub accepts: Vec<Category>,
    pub processes: Vec<String>,
    pub only: Vec<String>,
    pub kingdoms: Vec<String>,
    pub admits: Vec<String>,
    pub emits: Vec<String>,
    pub cost_mg: u32,
    pub analogue: String,
    pub via: Vec<String>,
    pub needs: Option<String>,
    pub gates: Vec<Gate>,
    pub timing: Option<Timing>,
    pub status: Status,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub key: String,
    pub kingdom: String,
    pub process: String,
    pub shape: String,
    pub traits: Vec<String>,
    pub effects: BTreeMap<Site, Vec<String>>,
    pub admits: Vec<String>,
    pub emits: Vec<String>,
    pub cost_mg: u32,
    pub models: Vec<Model>,
    pub analogue: String,
    pub status: Status,
    pub waits_on: Vec<String>,
    pub origin: Origin,
}

impl Part {
    pub fn fingerprint(&self) -> String {
        let mut traits = self.traits.clone();
        traits.sort();
        let effects: Vec<String> = self
            .effects
            .iter()
            .map(|(site, keys)| {
                let mut keys = keys.clone();
                keys.sort();
                format!("{site:?}={}", keys.join(","))
            })
            .collect();
        let mut admits = self.admits.clone();
        admits.sort();
        let mut emits = self.emits.clone();
        emits.sort();
        format!(
            "{}|{}|{}|{}|{}>{}",
            self.kingdom,
            self.process,
            traits.join(","),
            effects.join(";"),
            admits.join(","),
            emits.join(",")
        )
    }

    pub fn effect_keys(&self) -> impl Iterator<Item = &String> {
        self.effects.values().flatten()
    }
}
