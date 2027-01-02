use serde::{Deserialize, Serialize};

use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn is_zero_u8(n: &u8) -> bool { *n == 0 }

pub use isometer_core::{BodyDocument, PartId};

pub type Id = u64;
pub type Tick = u64;
pub type Key = String;
pub type Ledger = BTreeMap<Key, u64>;

pub mod spread;

mod continuity;
pub use continuity::*;
mod learned;
pub use learned::{Learned, Pending};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Storage {
    Asserted,
    Derived,
    Setting,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Provenance {
    Born(Key),
    Made(Id),
    Intrinsic(Key),
    Branched { born: Key, branch: std::sync::Arc<crate::lineage::branch::Branch> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Method {
    Inert,
    Reactive,
    Deliberative,
    Normative,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Part {
    pub traits: BTreeSet<Key>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub functions: BTreeSet<Key>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cells: BTreeMap<Key, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub matter: Ledger,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tracts: Vec<crate::mosaic::Tract>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<crate::mosaic::CellId>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub losses: BTreeMap<crate::mosaic::CellId, Option<Key>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<crate::process::IntakePort>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graft_origin: Option<crate::graft::Origin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nourishment: Option<crate::pooling::Nourishment>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Tenet {
    pub need: u32,
    pub trust: u32,
    pub approval: u32,
    pub variance: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Entity {
    pub lineage: Key,
    pub kingdom: Key,
    pub scale: Key,
    pub provenance: Provenance,
    pub method: Method,
    pub place: Id,
    pub arrived: Tick,
    pub visits: Vec<Visit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement: Option<Box<crate::directing::movement::Inherited>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journey: Option<Journey>,
    pub born: Tick,
    pub alive: bool,
    pub body_revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<BodyDocument>,
    pub parts: BTreeMap<PartId, std::sync::Arc<Part>>,
    pub traits: BTreeSet<Key>,
    pub accounts: Ledger,
    pub skills: BTreeMap<Key, u64>,
    pub tenets: BTreeMap<Key, Tenet>,
    pub disposition: [i16; 5],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub soma: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub absent: Vec<(u8, u8)>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub systems: BTreeMap<Key, crate::rules::System>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub varied: Vec<Varied>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawn: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<isometer_space::places::PlaceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored: Option<crate::asserted::Character>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled: Option<Tick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent: Option<(Tick, u32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub learned: Option<Learned>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub places: Option<std::sync::Arc<RememberedPlaces>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub died: Option<Tick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub switched: Vec<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancestry: Option<Ancestry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<Box<WorkState>>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Varied {
    pub situs: [u8; 3],
    pub from: Key,
    pub to: Key,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journey {
    pub from: Id,
    pub to: Id,
    pub departed: Tick,
    pub arrives: Tick,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<Border>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Movement {
    #[default]
    ImmediateV3,
    Journey,
    Routed,
}
impl Movement {
    pub fn immediate(&self) -> bool { *self == Self::ImmediateV3 }
    pub fn routed(&self) -> bool { *self == Self::Routed }
}

mod event_location;
pub use event_location::EventPlace;
impl Entity {
    pub fn resident_site(&self) -> Option<Id> {
        (self.journey.is_none() && self.place != crate::directing::PLACELESS).then_some(self.place)
    }
    pub fn event_place(&self) -> EventPlace {
        self.journey.map_or(EventPlace::Site(self.place), EventPlace::Journey)
    }
    pub fn colocated(&self, other: &Self) -> bool {
        self.resident_site().is_some_and(|site| other.resident_site() == Some(site))
    }
    pub fn part_mut(&mut self, id: &PartId) -> Option<&mut Part> {
        self.parts.get_mut(id).map(std::sync::Arc::make_mut)
    }
    pub fn parts_mut(&mut self) -> impl Iterator<Item = (&PartId, &mut Part)> {
        self.parts.iter_mut().map(|(id, part)| (id, std::sync::Arc::make_mut(part)))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RememberedPlaces {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub experience: Vec<crate::knowing::Experience>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crossings: Vec<crate::knowing::routes::Crossing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub course: Option<crate::knowing::routes::Course>,
    pub meal: Option<(Id, Tick)>,
    pub hurt: Option<(Id, Tick)>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Visit {
    pub place: Id,
    pub from: Tick,
    pub until: Tick,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lineage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry: Option<Box<SubcladeRegistry>>,
    pub parent: Option<Key>,
    pub revision: u64,
    pub traits: BTreeSet<Key>,
    pub kingdom: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub development: Option<crate::rules::Development>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decides: Option<Tick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<crate::directing::policy::LineagePolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement: Option<crate::directing::movement::MovementRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<crate::lineage::form::FormGenome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genome: Option<std::sync::Arc<crate::genome::Genome>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meals: BTreeMap<Key, Eaten>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub regard: BTreeMap<Id, i64>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ate: BTreeSet<Key>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub held: BTreeSet<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eaten {
    pub count: u32,
    pub needed: u8,
    pub last: Tick,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Route {
    pub to: Id,
    pub travel: Tick,
    pub transmission: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<Border>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored: Option<crate::asserted::Route>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Border {
    pub side: u8,
    pub enters: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub flipped: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footprint {
    pub sides: u8,
    pub side: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Site {
    pub terrain_seed: u64,
    pub conditions: BTreeMap<Key, i64>,
    pub accounts: Ledger,
    pub routes: Vec<Route>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored: Option<crate::asserted::Place>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub sites: BTreeSet<Id>,
    pub claims: BTreeSet<Id>,
    pub parent: Option<Id>,
    pub ratio: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Relation {
    pub subject: Id,
    pub kind: Key,
    pub object: Id,
    #[serde(default, skip_serializing_if = "is_nought")]
    pub value: i64,
}

impl Relation {
    pub fn new(subject: Id, kind: impl Into<Key>, object: Id) -> Self {
        Self {
            subject,
            kind: kind.into(),
            object,
            value: 0,
        }
    }
    pub fn same(&self, other: &Relation) -> bool {
        (self.subject, &self.kind, self.object) == (other.subject, &other.kind, other.object)
    }
}

pub fn related<'a>(
    relations: &'a BTreeSet<Relation>,
    subject: Id,
    kind: &str,
    object: Id,
) -> Option<&'a Relation> {
    let at = |value| Relation {
        value,
        ..Relation::new(subject, kind, object)
    };
    relations.range(at(i64::MIN)..=at(i64::MAX)).next()
}

fn is_nought(value: &i64) -> bool {
    *value == 0
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Constitution {
    pub members: BTreeSet<Id>,
    pub governance: Key,
    pub focus: BTreeSet<Key>,
    pub support_account: Key,
    pub host: Option<Id>,
    pub founded_by: Key,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Polity {
    pub constitution: Constitution,
    pub accounts: Ledger,
    pub ended_by: Option<Key>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored: Option<Authored>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Authored {
    pub key: Key,
    pub name: String,
    pub tags: BTreeSet<Key>,
    pub claims: BTreeSet<Key>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Magic {
    pub source: Key,
    pub gate: Key,
    pub orientation: Key,
    pub costs: BTreeSet<Key>,
    pub suspended_invariants: BTreeSet<Key>,
    pub rhythm: Key,
    pub manifestation: Key,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub core: wing_impresa::Record,
    pub djot: String,
    pub extra: BTreeMap<Key, String>,
    pub expires: Option<Tick>,
}

pub use world::{Material, WorldTraits};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edited {
    pub tick: Tick,
    pub site: Id,
    pub edit: isometer_space::Edit,
    #[serde(default, skip_serializing_if = "EditBy::is_dev")]
    pub by: EditBy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: Key,
    pub tick: Tick,
    pub place: EventPlace,
    pub subject: Id,
    pub object: Option<Id>,
    pub process: Key,
    pub cause: Option<Key>,
    pub agreement: Option<Id>,
    pub strength: u32,
    pub legend: bool,
    pub authored: Option<crate::asserted::HistoryLine>,
}

mod edit_by;
pub mod fields;
mod world;
pub use edit_by::EditBy;
pub(crate) use fields::validate as validate_fields;
pub use fields::{BURNING, Burn, Channel, Class, FieldSchema, Flow, Grain, HEAT, Meaning};
mod event_wire;

#[cfg(test)]
mod event_tests;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldPolicy {
    pub strength: u32,
    pub decay_per_tick: u32,
    pub legend_floor: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub entities: u64,
    pub sites: usize,
    pub processes: usize,
    pub operations: usize,
    pub events_per_advance: usize,
    pub notes: usize,
    pub history: usize,
    pub advance_ticks: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<u32>,
}

pub const FOREGROUND: u32 = 16;

impl Limits {
    pub fn foreground(&self) -> u32 {
        self.foreground.unwrap_or(FOREGROUND)
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            entities: 1_000_000,
            sites: 4096,
            processes: 1024,
            operations: 128,
            events_per_advance: 1_000_000,
            notes: 100_000,
            history: 1_000_000,
            advance_ticks: 100_000,
            foreground: None,
        }
    }
}

pub fn is_zero_tick(tick: &Tick) -> bool { *tick == 0 }

pub fn is_zero_turn(shift: &i64) -> bool { *shift == 0 }
