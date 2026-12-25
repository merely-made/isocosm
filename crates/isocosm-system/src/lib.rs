use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use isocosm_campaign::{
    CampaignDraft, ContentPackManifest, EncounterAnchor, EntropyTape, GenValue, GenerationRecord,
    GeneratorChoice, GeneratorFixture, GeneratorRequest, Inventory, ItemProposal, LocalMapProposal,
    MapCellProposal, MapPatchProposal, MapPoint, MapTransition, NpcProposal, SpawnZone,
    StoryletProposal, WorldFact,
};
use isocosm_core::{
    Beat, FieldValue, Rng, RollRecord, SheetData, SheetDelta, TileCoord, TokenId, roll,
};
use didgeridoo::{Closure, Executor, IntoValue, Lua, StashedExecutor, Table, Value};

mod bestiary;
pub mod effect_catalogue;
pub mod active_effects;
mod items;
pub mod ars;
pub mod lattice;
pub mod pf2e;
mod spells;
mod sys;
pub mod world_effects;

pub use sys::*;
pub use active_effects::Edition;
pub use bestiary::{srd_bestiary, Monster, MonsterAction};
pub use items::{srd_items, Item};
pub use pf2e::pf2e_srd;
pub use spells::{srd_spells, Spell};

pub struct FieldDef {
    pub key: String,
    pub label: String,
    pub default: FieldValue,
}

pub struct DerivedDef {
    pub key: String,
    pub label: String,
    pub func: String,
}

pub struct ActionDef {
    pub key: String,
    pub label: String,
    pub base: String,
    pub func: String,
    pub target: Option<TargetSpec>,
}

pub struct TargetSpec {
    pub range: u32,
    pub hit_func: String,
    pub damage: String,
    pub damage_func: String,
    pub damage_mult_func: Option<String>,
    pub damage_dice_mult_func: Option<String>,
    pub damage_field: String,
    pub actor_beat: String,
    pub hit_beat: String,
    pub miss_beat: String,
    pub fall_beat: String,
    pub stagger_func: Option<String>,
    pub stagger_beat: String,
    pub push_func: Option<String>,
    pub push_beat: String,
    pub condition_on_hit: Option<String>,
    pub condition_value_func: Option<String>,
    pub recruit_on_hit: bool,
    pub afford_func: Option<String>,
    pub turn_effect: Vec<(String, i64)>,
    pub world_on_hit: Option<String>,
    pub world_func: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionError {
    UnknownAction(String),
    NotTargeted(String),
    SelfTarget,
    OutOfRange { range: u32, distance: u32 },
    AlreadyDefeated,
    CannotAfford(String),
    ScriptFailed(String),
    BadDice(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resolution {
    pub attack: RollRecord,
    pub degree: i64,
    pub hit: bool,
    pub damage: Option<RollRecord>,
    pub deltas: Vec<SheetDelta>,
    pub beats: Vec<Beat>,
    pub defeated: Vec<TokenId>,
    pub push: Option<((i32, i32), u32)>,
    pub conditions: Vec<(TokenId, String, i64)>,
    pub mobility: Vec<(TokenId, Option<(u32, u32)>)>,
    pub recruited: Option<TokenId>,
    pub turn_counters: Vec<(TokenId, String, i64)>,
    pub world: Vec<world_effects::Emission>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TravelResolution {
    pub roll: RollRecord,
    pub ticks: u64,
    pub lost: bool,
    pub exhaustion: i64,
    pub encounter: bool,
    pub forage: i64,
}

pub fn sheet_with_conditions<'a>(
    sheet: &SheetData,
    conditions: impl IntoIterator<Item = (&'a String, &'a i64)>,
) -> SheetData {
    let mut out = sheet.clone();
    for (name, value) in conditions {
        out.fields.insert(name.clone(), FieldValue::Int(*value));
    }
    out
}

pub fn sheet_with_turn_counters<'a>(
    sheet: &SheetData,
    counters: impl IntoIterator<Item = (&'a String, &'a i64)>,
) -> SheetData {
    let mut out = sheet.clone();
    for (key, value) in counters {
        out.fields.insert(format!("turn_{key}"), FieldValue::Int(*value));
    }
    out
}

pub struct System {
    pub id: String,
    pub name: String,
    pub fields: Vec<FieldDef>,
    pub derived: Vec<DerivedDef>,
    pub actions: Vec<ActionDef>,
    pub defeat_func: Option<String>,
    pub speed_func: Option<String>,
    pub sight_func: Option<String>,
    pub nav_func: Option<String>,
    pub toll_func: Option<String>,
    pub encounter_func: Option<String>,
    pub map_read_func: Option<String>,
    pub forage_func: Option<String>,
    rules_limits: RulesLimits,
    lua: Lua,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratorLimits {
    pub fuel: i32,
    pub max_output_bytes: usize,
    pub max_value_depth: usize,
    pub max_heap_bytes: usize,
}

impl Default for GeneratorLimits {
    fn default() -> Self {
        Self {
            fuel: 4_096,
            max_output_bytes: 64 * 1024,
            max_value_depth: 16,
            max_heap_bytes: DEFAULT_MAX_HEAP_BYTES,
        }
    }
}

pub const DEFAULT_MAX_HEAP_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RulesLimits {
    pub fuel: u64,
    pub max_heap_bytes: usize,
}

impl Default for RulesLimits {
    fn default() -> Self {
        Self {
            fuel: 1_000_000,
            max_heap_bytes: DEFAULT_MAX_HEAP_BYTES,
        }
    }
}

pub struct GeneratorRuntime {
    lua: Lua,
    limits: GeneratorLimits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratorResult {
    pub value: GenValue,
    pub entropy: u64,
}

pub struct GeneratorPack {
    root: PathBuf,
    manifest: ContentPackManifest,
}

pub struct GeneratorCatalog {
    packs: Vec<GeneratorPack>,
    diagnostics: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedBeat {
    pub name: String,
    pub emote: Option<String>,
    pub css: String,
}

#[cfg(test)]
mod tests;
