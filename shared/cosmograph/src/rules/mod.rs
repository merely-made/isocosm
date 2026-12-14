// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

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
pub use body::{BodyRules, Function, RootStore, SHAPES, Seeding, default_functions, default_shapes};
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
        /// A body's reserve of its own lineage's matter, kept apart from its
        /// tissue (ruling 446). Tissue accounts serialize and hash as before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reserve: bool,
        /// What its reproduce cells fill for a birth (ruling 518); other
        /// accounts serialize and hash as before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        provision: bool,
    },
    Energy,
    Attention,
    Time,
    Obligation,
    /// A mind's kept strain (ruling 159).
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
    /// The actor's part the process's `Expresses` requirement binds
    /// (ruling 338). A part has traits and life but keeps no ledger.
    Part,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Risk {
    pub per_million: u32,
    pub effects: Vec<Effect>,
    /// A chance that rises with the actor's age (1077) in place of
    /// `per_million`; absent in risks before it, which hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aging: Option<Aging>,
}

/// A hazard rising with age past maturity (1077): Gompertz, doubling every
/// `doubling_years`, evaluated per whole year of age as a straight line
/// between doublings so it stays integer. Stated per year; `year` and
/// `maturity` are ticks at the world's unit, set at founding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aging {
    pub maturity: Tick,
    pub year: Tick,
    /// The chance of dying within the first year past maturity, in millionths.
    pub per_million_per_year: u32,
    pub doubling_years: u32,
}

impl Aging {
    /// The yearly chance at `age` ticks, in millionths, capped at certainty;
    /// none before maturity.
    pub fn per_year(&self, age: Tick) -> Option<u64> {
        if age < self.maturity { return None; }
        let years = (age - self.maturity) / self.year.max(1);
        let d = u64::from(self.doubling_years.max(1));
        let (doublings, rest) = (years / d, years % d);
        let base = u128::from(self.per_million_per_year) << doublings.min(64) as u32;
        let rate = base * u128::from(d + rest) / u128::from(d);
        Some(u64::try_from(rate.min(1_000_000)).unwrap_or(1_000_000))
    }
    /// The chance per tick at `age`, in parts per 10^12.
    pub fn per_tick(&self, age: Tick) -> Option<u64> {
        self.per_year(age).map(|per_year| per_year.saturating_mul(1_000_000) / self.year.max(1))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub same_place: bool,
    pub alive: Option<bool>,
    pub lineage: Option<Key>,
    /// Any of these lineages (ruling 287); empty bounds nothing. Absent in
    /// selectors that name none, which serialize as before it existed.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub among: BTreeSet<Key>,
    /// The target is drawn, seeded and keyed by the act, weighted by the
    /// matter each eligible candidate holds, instead of taken first in
    /// identity order (ruling 287).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub weighted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Process {
    pub id: Key,
    /// A process's causal kind (ruling 340), saved as `shape`, the name
    /// it had before part shapes took it, so old worlds load.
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
    /// Only declared port meals enforce organ and source admission (TG5).
    /// Recorded unmarked processes keep their former grammar and witness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port_feeding: Option<PortFeeding>,
    /// Explicit records for each accepted outcome; absent in unmarked saved grammar.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goal_directives: Vec<crate::goals::Directive>,
    /// A turn group (the principle that an identity never decides who eats
    /// first): processes naming the same group, due on one tick at one
    /// priority, take first place in rotation, by the occasion the group
    /// falls due, instead of always by identity. Absent in processes that
    /// name none, which serialize and hash as before the field existed.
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
    /// Rulings 218 and 236: the world's competitions, by the site account
    /// each contests. Worlds without any serialize, and so hash, as before
    /// the field existed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub competitions: BTreeMap<Key, Competition>,
    /// Ruling 218: the bounds a crowd must keep its readings within.
    /// Absent in worlds that state none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub similitude: Option<Similitude>,
    /// What the core reads of minds (rulings 221 and 227). Absent in worlds
    /// without one, which serialize and hash as before it existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mind: Option<Mind>,
    /// The clock's unit (rulings 256 and 257): the world time one tick
    /// counts, in microseconds, in which process periods are read; anything
    /// finer is the foreground game's to resolve. Absent means a minute, and
    /// worlds without it serialize and hash as before it existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_microseconds: Option<u64>,
    /// The shapes a world's parts take (rulings 264 and 276): open keys,
    /// the eight of `default_shapes` when a world adopts them. Worlds naming
    /// none serialize and hash as before the field existed.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub shapes: BTreeSet<Key>,
    /// The function catalogue (rulings 278, 338 and 339), by function.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub functions: BTreeMap<Key, Function>,
    /// The site conditions a lift reads its terrain from (ruling 394).
    /// Absent in worlds without terrain, which serialize and hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skeleton: Option<Skeleton>,
    /// What ends an epoch (ruling 451); `epoch_ticks` is the timed budget.
    /// Timed worlds serialize and hash as before the field existed.
    #[serde(default, skip_serializing_if = "EpochRule::is_timed")]
    pub epoch: EpochRule,
    /// The epochs a world lives before anyone steps in (ruling 452). Worlds
    /// without a past serialize and hash as before the field existed.
    #[serde(default, skip_serializing_if = "DeepTimeSpan::is_bare")]
    pub deep_time: DeepTimeSpan,
    /// The reference body parts are priced by (ruling 460). Worlds stating
    /// none take Mesocosm's, and serialize and hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<BodyRules>,
    /// The kinds recipes name, as part templates (ruling 511).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<Key, Template>,
    /// Tissue domains and the crossings favoured (ruling 516).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affinity: Option<Affinity>,
    /// What refused material a body may keep, and at what price (755);
    /// absent in worlds without grafts, which hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<Compatibility>,
    /// The world's default systems (rulings 489 and 574), which a founded
    /// body carries as far as it realizes them. Worlds naming none
    /// serialize and hash as before the field existed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub systems: BTreeMap<Key, System>,
    /// What a route carries (564), absent in worlds whose bodies read no
    /// systems.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carriage: Option<Carriage>,
    /// A reserve-backed body's rent reaches its parts through tissue (1339).
    /// Absent, stores still pay as one whole-body balance.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub local_reserve: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuity: Option<crate::schema::Continuity>,
    /// What the world rules of directing (rulings 178 and 689); absent
    /// means the defaults, and worlds without it hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directing: Option<Directing>,
    /// What the world rules of telling (1066); absent means the defaults,
    /// and worlds without it hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telling: Option<Telling>,
    /// How far members fold into the population model's bands (the
    /// execution plan's E4, D29); absent, nothing folds, and worlds without
    /// it hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banding: Option<crate::band::Banding>,
    /// Whether generated A1 births can publish as counted reproduction.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cohort_births: bool,
    /// How fast bodies walk (doctrine Bodies 16, case 1112): set, a member
    /// out of view travels to its meal in its route's time instead of a
    /// step a tick (case 1084); absent, worlds step and hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<crate::speed::Speed>,
    /// A round's foreground walks the bodies in its view (E10, D52, case
    /// 1084): an accepted handback ends that body's pending journey. Absent,
    /// worlds step and hash as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub foreground_walks: bool,
    /// A food route search gives up, finding no route, once this many of
    /// its edges have been refused by the full-body step check (E10, D77).
    /// Absent, a search runs without limit and worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route_refusal_limit: Option<u32>,
    /// The crafts and deeds a world's sophonts read (778); absent in worlds
    /// without them, which hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social: Option<crate::social::Vocabulary>,
    /// Trait-derived spread capacity and authored modifier layers (827).
    /// Worlds without the declaration retain their recorded grammar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread_capacity: Option<crate::spread::CapacityRules>,
    /// Named native material recipes and their authored source stocks (835).
    /// An undeclared catalogue retains the world's recorded grammar.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub material_recipes: BTreeMap<Key, crate::material::Recipe>,
    /// Authored material work, progress steps and reservation limits (837/838).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects: Option<crate::projects::Catalogue>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub step_profiles: BTreeMap<Key, crate::spatial::StepProfile>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub birth_profiles: BTreeMap<Key, crate::spatial::BirthProfile>,
    /// Explicit autonomous lot selection and operation dispositions (846/850).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_stock: Option<crate::projects::StockRules>,
    /// Explicit party keys select distinct, declared membership relation kinds.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub party_relations: BTreeMap<Key, Key>,
    /// Authored travel duration and native stock costs (860), with no default pace.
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
    /// A generated world's declared spawn and arrival poses (889).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial_templates: Option<crate::spatial::Templates>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecology_witness: Option<crate::ecology::JointSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companions: Option<crate::social::CompanionPolicy>,
    /// How the sun moves and shines (971 to 973); absent means the default
    /// sun, and worlds without it hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<crate::light::SunRules>,
    /// How sunlight is credited to the simulation. Absent in historical worlds.
    #[serde(default, skip_serializing_if = "crate::light::CreditRule::is_legacy")]
    pub sunlight_credit: crate::light::CreditRule,
    /// Whether what enters by the founding door (an arrival, an assertion,
    /// a location) leaves a world event, so every product reads why a place
    /// exists from the record (case 1032); absent in older worlds, which
    /// hash as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub founding_events: bool,
    /// Whether the world's active forms sense (1071, Bodies 15), with each
    /// animal lineage's smell radius; absent in older worlds, which hash as
    /// before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub senses: Option<crate::senses::Senses>,
    /// Rooted tissue's allocation and local ground (1114); absent in older
    /// worlds, whose native allocation and bite draw retain their meaning.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub root_stores: BTreeMap<Key, RootStore>,
    /// Physical litter and the rooted founders occupying its shallow soil.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub soil_beds: BTreeMap<Id, crate::ecology::soil::Bed>,
    /// Temperature and what it costs a body outside its comfort (case 1215;
    /// lineage-rounds D13 to D15); absent, there is no temperature and
    /// worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub climate: Option<Climate>,
    /// What each kingdom pays for a function's cells (case 1232); absent,
    /// every function costs the ordinary price and worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kingdoms: Option<Kingdoms>,
    /// What acts past a body's ease spend (case 1234); absent, activity is
    /// paid inside upkeep and worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exertion: Option<Exertion>,
    /// What a surface does where it lives (cases 1223, 1225, 1226); absent,
    /// surfaces only hold matter and worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosting: Option<Hosting>,
    /// Whether a producer's young lie dormant (cases 1192 to 1197); absent,
    /// no body is dormant and worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dormancy: Option<Dormancy>,
    /// Whether dead flesh ages and a mouth eats what it does not tolerate to
    /// its harm (lineage-rounds D36, D37); absent, a mouth refuses what its
    /// port does not admit and worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoilage: Option<crate::ecology::Spoilage>,
    /// The catalog parts a repertoire lowered to kinds, which lines may reach
    /// by edit and drift (D37); absent, worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repertoire: Option<crate::repertoire::Lowered>,
    /// Whether tough plant matter harms an untolerating mouth and dead matter
    /// is classed (`ecology::categories`); absent, worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub categories: Option<crate::ecology::Categories>,
    /// Armour, contact harm and glands (`ecology::guard`); absent, worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard: Option<crate::ecology::Guard>,
    /// Whether young grow from their line's current recipe, not a copy of
    /// their parent (D40, `crate::inherit`); false, worlds hash as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inherit: bool,
    /// Percent chance of a bounded heritable change in each variable body region.
    #[serde(default, skip_serializing_if = "crate::schema::is_zero_u8")]
    pub inherited_variation: u8,
    /// The trade of soil for tissue between producer and decomposer lines
    /// (`ecology::mutualism`); absent, worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mutualism: Option<crate::ecology::Mutualism>,
    /// Dung left by meals and taken by dung mouths (`ecology::detritus`); absent, worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detritus: Option<crate::ecology::Detritus>,
    /// The ground's nutrients and the proportion a producer needs them in
    /// (`ecology::nutrients`); absent, worlds hash as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutrients: Option<crate::ecology::Nutrients>,
}

/// The condition keys holding a site's coarse terrain, in base units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skeleton {
    pub elevation: Key,
    pub relief: Key,
    pub water: Key,
}

/// The rules version every world has hashed under (case 1073).
const FIRST_VERSION: u32 = 1;

/// The clock's unit where a world states none: a minute (ruling 257).
pub const DEFAULT_TICK_MICROSECONDS: u64 = 60_000_000;

impl Rules {
    /// The rules' identity in a world's hashes: their content, not their
    /// format version (case 1073). Hashed as at the first version, so every
    /// existing world keeps its hash and a format-only bump moves none.
    pub fn revision(&self) -> Key {
        if self.version == FIRST_VERSION {
            return crate::digest(self);
        }
        let mut content = self.clone();
        content.version = FIRST_VERSION;
        crate::digest(&content)
    }
    /// The world time one tick counts, in microseconds.
    pub fn tick_microseconds(&self) -> u64 {
        self.tick_microseconds.unwrap_or(DEFAULT_TICK_MICROSECONDS)
    }
    /// The ticks a timed epoch runs, or none under a rule that ends epochs
    /// otherwise, which makes one unbounded epoch until something ends it.
    pub fn epoch_budget(&self) -> Option<Tick> {
        self.epoch.is_timed().then_some(self.epoch_ticks)
    }
    /// The world's directing rules, or the defaults (ruling 178).
    pub fn directing(&self) -> Directing {
        self.directing_ref().clone()
    }
    /// Borrow the same rules when considering many acts or participants.
    pub fn directing_ref(&self) -> &Directing {
        static DEFAULTS: std::sync::LazyLock<Directing> = std::sync::LazyLock::new(Directing::default);
        self.directing.as_ref().unwrap_or_else(|| &DEFAULTS)
    }
    /// The world's telling rules, or the defaults (1066).
    pub fn telling(&self) -> Telling {
        self.telling.clone().unwrap_or_default()
    }
    /// The most ticks this world's deep time may take (ruling 452).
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
        if let Some(m) = &self.mutualism { m.validate()?; }
        if let Some(d) = &self.detritus {
            d.validate()?;
            if self.categories.is_none() { return Err("detritus needs the categories rule".into()); }
        }
        if let Some(n) = &self.nutrients { n.validate()?; }
        if let Some(repertoire) = &self.repertoire { repertoire.validate(self)?; }
        Ok(())
    }
}

impl Process {
    /// The function whose part this process binds: its `Expresses`
    /// requirement, if it has one.
    pub fn expresses(&self) -> Option<&Key> {
        self.requires.iter().find_map(|q| match q {
            Query::Expresses { function } => Some(function),
            _ => None,
        })
    }

    /// Whether its acts take from ground they share, a site's or a
    /// target's, which a pass shares out when it runs short (ruling 454).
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

    /// Conservative executable proof of independence. No shared writes, targets,
    /// identity draws, ancestry or public events can hide inside a batch. The
    /// bound part is the actor's own, alike across a cohort.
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
