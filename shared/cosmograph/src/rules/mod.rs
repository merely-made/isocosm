use crate::schema::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod aging;
mod amount;
mod query;
pub use query::Query;
mod body;
mod climate;
pub use climate::Climate;
mod exertion;
pub use exertion::{Exertion, ease};
mod hosting;
pub use hosting::Hosting;
mod learning;
pub use learning::Learning;
mod dormancy;
pub use dormancy::Dormancy;
mod competition;
mod directing;
mod defence;
mod effect;
mod feeding;
mod grammar;
mod graft;
mod kingdoms;
pub use kingdoms::{Kingdoms, weighed};
mod epoch;
mod span;
pub use span::{Rung, Span};
mod mind;
pub(crate) mod pace;
mod recipe;
mod systems;
mod telling;

pub use amount::{Amount, Draw, Expr, MAX_DRAW, MAX_NODES, Measure, PartsOf, Read, Reading, Use};
pub(crate) use body::expressing;
pub use body::{
    BodyRules, DEFAULT_CONDUCT_CELLS_PER_MEMORY, DEFAULT_CONDUCT_CELLS_PER_READY,
    DEFAULT_LIMB_BEARING_VOXELS_PER_AREA, DEFAULT_PAD_BEARING_VOXELS_PER_CELL, Function,
    ResponseCapacity, RootStore, SHAPES, Seeding, default_functions, default_shapes,
    response_capacity,
};
pub use competition::{Competition, Competitor, Similitude};
pub use directing::{Directing, Draft, Inheritance, MovementTies, PlaceMemory, PolicyVariation, Regard};
pub use telling::{DEFAULT_HOPS, PLACE_NOTE, Telling};
pub use defence::{Defence, DefenceLayer};
pub use effect::{Conversion, Effect, EffectKind};
pub use feeding::{FeedingSources, FoodOffering, MealPartition, PortFeeding};
pub(crate) use feeding::{gcd, retained_tissue};
pub use grammar::{Accretion, Condition, Grammar, Partition, Rule, Situation, YEAR, deposits, regrown, switched_on, switches, unfold, unfold_on};
pub use graft::{Compatibility, GraftReceipt, Raise, retained};
pub use epoch::{
    DeepTimeSpan, EpochRule, MINUTE_MICROSECONDS, YEAR_MICROSECONDS, deep_time_ceiling, minutes_ticks,
    per_minute_per_tick, year_ticks,
};
pub use mind::{Mind, Need, Rate};
pub use pace::{PaceCost, PaceDuration, PaceProfile};
pub use recipe::{Affinity, Anchor, ChainFacing, ChainLink, Declared, Development, Facing, Hardened, PARTNER_FACING, PARTNER_SLOT, Policy, Recipe, Slot, Symmetry, Tagma, Template, Verdict};
pub use systems::{Carriage, Fill, Role, System, default_systems};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountKind {
    Matter {
        lineage: Key,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reserve: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        provision: bool,
    },
    Energy,
    Attention,
    Time,
    Obligation,
    Strain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Causation {
    Choice,
    Agentless,
    Transition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Binding {
    Actor,
    Target,
    Place,
    Part,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Risk {
    pub per_million: u32,
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aging: Option<Aging>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aging {
    pub maturity: Tick,
    pub year: Tick,
    pub per_million_per_year: u32,
    pub doubling_years: u32,
}

impl Aging {
    pub fn per_year(&self, age: Tick) -> Option<u64> {
        if age < self.maturity { return None; }
        let years = (age - self.maturity) / self.year.max(1);
        let d = u64::from(self.doubling_years.max(1));
        let (doublings, rest) = (years / d, years % d);
        let base = u128::from(self.per_million_per_year) << doublings.min(64) as u32;
        let rate = base * u128::from(d + rest) / u128::from(d);
        Some(u64::try_from(rate.min(1_000_000)).unwrap_or(1_000_000))
    }
    pub fn per_tick(&self, age: Tick) -> Option<u64> {
        self.per_year(age).map(|per_year| per_year.saturating_mul(1_000_000) / self.year.max(1))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub same_place: bool,
    pub alive: Option<bool>,
    pub lineage: Option<Key>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub among: BTreeSet<Key>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub weighted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Process {
    pub id: Key,
    #[serde(rename = "shape")]
    pub causation: Causation,
    pub requires: Vec<Query>,
    pub commitments: Vec<Effect>,
    pub effects: Vec<Effect>,
    pub risk: Option<Risk>,
    pub target: Option<Target>,
    pub period: Option<Tick>,
    pub priority: i32,
    pub need_account: Option<Key>,
    pub need_below: u64,
    pub glyphs: BTreeSet<Key>,
    pub invariants: BTreeSet<Key>,
    pub note: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port_feeding: Option<PortFeeding>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goal_directives: Vec<crate::goals::Directive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<Key>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    pub version: u32,
    pub accounts: BTreeMap<Key, AccountKind>,
    pub conditions: BTreeSet<Key>,
    pub traits: BTreeSet<Key>,
    pub relations: BTreeSet<Key>,
    pub note_kinds: BTreeSet<Key>,
    pub processes: BTreeMap<Key, Process>,
    pub field: FieldPolicy,
    pub limits: Limits,
    pub epoch_ticks: Tick,
    pub collection_buffer: Tick,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub competitions: BTreeMap<Key, Competition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub similitude: Option<Similitude>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mind: Option<Mind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_microseconds: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub shapes: BTreeSet<Key>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub functions: BTreeMap<Key, Function>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skeleton: Option<Skeleton>,
    #[serde(default, skip_serializing_if = "EpochRule::is_timed")]
    pub epoch: EpochRule,
    #[serde(default, skip_serializing_if = "DeepTimeSpan::is_bare")]
    pub deep_time: DeepTimeSpan,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<BodyRules>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<Key, Template>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affinity: Option<Affinity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<Compatibility>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub systems: BTreeMap<Key, System>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carriage: Option<Carriage>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub local_reserve: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuity: Option<crate::schema::Continuity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directing: Option<Directing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telling: Option<Telling>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banding: Option<crate::band::Banding>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cohort_births: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<crate::speed::Speed>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub foreground_walks: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route_refusal_limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social: Option<crate::social::Vocabulary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread_capacity: Option<crate::spread::CapacityRules>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub material_recipes: BTreeMap<Key, crate::material::Recipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects: Option<crate::projects::Catalogue>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub step_profiles: BTreeMap<Key, crate::spatial::StepProfile>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub birth_profiles: BTreeMap<Key, crate::spatial::BirthProfile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_stock: Option<crate::projects::StockRules>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub party_relations: BTreeMap<Key, Key>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pace_profiles: BTreeMap<Key, PaceProfile>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub institutions: BTreeMap<Key, crate::institutions::Definition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_custody: Option<crate::custody::Catalogue>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub institution_producers: BTreeMap<Key, crate::institutions::BodyProducer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defence: Option<Defence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_collapse: Option<crate::collapse::Predicate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial_templates: Option<crate::spatial::Templates>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecology_witness: Option<crate::ecology::JointSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companions: Option<crate::social::CompanionPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<crate::light::SunRules>,
    #[serde(default, skip_serializing_if = "crate::light::CreditRule::is_legacy")]
    pub sunlight_credit: crate::light::CreditRule,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub founding_events: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub senses: Option<crate::senses::Senses>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub root_stores: BTreeMap<Key, RootStore>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub soil_beds: BTreeMap<Id, crate::ecology::soil::Bed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub climate: Option<Climate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kingdoms: Option<Kingdoms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exertion: Option<Exertion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosting: Option<Hosting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dormancy: Option<Dormancy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoilage: Option<crate::ecology::Spoilage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repertoire: Option<crate::repertoire::Lowered>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub categories: Option<crate::ecology::Categories>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard: Option<crate::ecology::Guard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genome: Option<crate::genome::Genetics>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inherit: bool,
    #[serde(default, skip_serializing_if = "crate::schema::is_zero_u8")]
    pub inherited_variation: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mutualism: Option<crate::ecology::Mutualism>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detritus: Option<crate::ecology::Detritus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutrients: Option<crate::ecology::Nutrients>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily: Option<crate::population::dynamics::Daily>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_hazards: Option<crate::harm::hazard::Exposure>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skeleton {
    pub elevation: Key,
    pub relief: Key,
    pub water: Key,
}

const FIRST_VERSION: u32 = 1;

pub const DEFAULT_TICK_MICROSECONDS: u64 = 60_000_000;

impl Rules {
    pub fn revision(&self) -> Key {
        if self.version == FIRST_VERSION {
            return crate::digest(self);
        }
        let mut content = self.clone();
        content.version = FIRST_VERSION;
        crate::digest(&content)
    }
    pub fn tick_microseconds(&self) -> u64 {
        self.tick_microseconds.unwrap_or(DEFAULT_TICK_MICROSECONDS)
    }
    pub fn epoch_budget(&self) -> Option<Tick> {
        self.epoch.is_timed().then_some(self.epoch_ticks)
    }
    pub fn directing(&self) -> Directing {
        self.directing_ref().clone()
    }
    pub fn directing_ref(&self) -> &Directing {
        static DEFAULTS: std::sync::LazyLock<Directing> = std::sync::LazyLock::new(Directing::default);
        self.directing.as_ref().unwrap_or_else(|| &DEFAULTS)
    }
    pub fn telling(&self) -> Telling {
        self.telling.clone().unwrap_or_default()
    }
    pub fn deep_time_ceiling(&self) -> crate::Result<Tick> {
        deep_time_ceiling(self.epoch, self.epoch_ticks, self.deep_time)
    }
    pub fn validate(&self) -> crate::Result<()> {
        if self.inherited_variation > 100 || (self.inherited_variation != 0 && !self.inherit) {
            return Err("inherited variation requires inheritance, at 0 to 100 percent".into());
        }
        if let Some(rule) = &self.continuity { rule.validate()?; }
        crate::validation::rules(self)?;
        if let Some(defence) = &self.defence { defence.validate(self)?; }
        if let Some(telling) = &self.telling { telling.validate(self)?; }
        if let Some(collapse) = &self.global_collapse { collapse.validate(self)?; }
        if let Some(witness) = &self.ecology_witness { witness.validate(self)?; }
        if let Some(companions) = &self.companions { companions.validate(self)?; }
        if let Some(kingdoms) = &self.kingdoms { kingdoms.validate(self)?; }
        if let Some(exertion) = &self.exertion { exertion.validate()?; }
        if let Some(hosting) = &self.hosting { hosting.validate(self)?; }
        if let Some(dormancy) = &self.dormancy { dormancy.validate(self)?; }
        if let Some(spoilage) = &self.spoilage { spoilage.validate()?; }
        if let Some(categories) = &self.categories { categories.validate()?; }
        if let Some(guard) = &self.guard { guard.validate()?; }
        if let Some(genome) = &self.genome { genome.validate()?; }
        if let Some(m) = &self.mutualism { m.validate()?; }
        if let Some(d) = &self.detritus {
            d.validate()?;
            if self.categories.is_none() { return Err("detritus needs the categories rule".into()); }
        }
        if let Some(n) = &self.nutrients { n.validate()?; }
        if let Some(daily) = &self.daily { daily.validate()?; }
        if let Some(repertoire) = &self.repertoire { repertoire.validate(self)?; }
        Ok(())
    }
}

impl Process {
    pub fn expresses(&self) -> Option<&Key> {
        self.requires.iter().find_map(|q| match q {
            Query::Expresses { function } => Some(function),
            _ => None,
        })
    }

    pub fn takes_shared(&self) -> bool {
        fn takes(e: &Effect) -> bool {
            let shared = |b: &Binding| matches!(b, Binding::Place | Binding::Target);
            match e {
                Effect::Transfer { from, .. } | Effect::Eat { from, .. }
                | Effect::ReserveProject { from, .. } => shared(from),
                Effect::Transform { who, take, .. } => shared(who) && !take.is_empty(),
                Effect::Convert { who, .. } => shared(who),
                Effect::Graft { .. } => true,
                Effect::When { .. } => e.branches().any(takes),
                _ => false,
            }
        }
        let risky = self.risk.iter().flat_map(|r| &r.effects);
        self.commitments
            .iter()
            .chain(&self.effects)
            .chain(risky)
            .any(takes)
    }

    pub fn bulk_safe(&self) -> bool {
        self.risk.is_none()
            && self.target.is_none()
            && !self.note
            && self.goal_directives.is_empty()
            && self.requires.iter().all(|q| {
                matches!(
                    q,
                    Query::Alive(Binding::Actor | Binding::Part)
                        | Query::Trait {
                            who: Binding::Actor | Binding::Part,
                            ..
                        }
                        | Query::Account {
                            who: Binding::Actor,
                            ..
                        }
                        | Query::Condition { .. }
                        | Query::Below {
                            who: Binding::Actor,
                            ..
                        }
                        | Query::Age { .. }
                        | Query::Part {
                            who: Binding::Actor,
                            ..
                        }
                        | Query::Mood { .. }
                        | Query::MoodBelow { .. } | Query::MigrationMotive { .. }
                        | Query::Holds { who: Binding::Actor, .. }
                        | Query::FixingCanopy | Query::FixingShare { .. }
                        | Query::Expresses { .. }
                        | Query::Routes { who: Binding::Actor, .. }
                ) || matches!(q, Query::Computed(x) if Amount::Computed(x.clone()).bulk_safe())
            })
            && self.commitments.iter().chain(&self.effects).all(|e| {
                matches!(
                    e,
                    Effect::Transform {
                        who: Binding::Actor,
                        ..
                    } | Effect::Trait {
                        who: Binding::Actor | Binding::Part,
                        ..
                    } | Effect::Practice { .. }
                        | Effect::Ease {
                            who: Binding::Actor,
                            ..
                        }
                ) && e.amounts().iter().all(|a| a.bulk_safe())
            })
    }
}
