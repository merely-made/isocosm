use crate::{Result, population::Population, reach::Reach, rules::*, schema::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) mod preimage;
mod knowing;
pub(crate) mod witness;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Execution {
    Individuals,
    Grouped,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Genesis {
    pub version: u32,
    pub seed: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamics: Option<u64>,
    pub founding: Option<crate::Founding>,
    pub world: WorldTraits,
    pub rules: Rules,
    pub lineages: BTreeMap<Key, Lineage>,
    pub sites: BTreeMap<Id, Site>,
    pub population: Population,
    #[serde(default, skip_serializing_if = "crate::spread::Spreads::is_empty")]
    pub spreads: crate::spread::Spreads,
    #[serde(default, skip_serializing_if = "crate::schema::is_zero_tick")]
    pub started: Tick,
}

impl Genesis {
    pub fn dynamics_seed(&self) -> u64 {
        self.dynamics.unwrap_or(self.seed)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub tick: Tick,
    pub next_action: u64,
    pub population: Population,
    pub sites: BTreeMap<Id, Site>,
    pub lineages: BTreeMap<Key, Lineage>,
    pub locations: BTreeMap<Id, Location>,
    pub polities: BTreeMap<Id, Polity>,
    pub relations: BTreeSet<Relation>,
    pub notes: Vec<Note>,
    pub roots: BTreeSet<Id>,
    pub released: BTreeMap<Id, Tick>,
    pub record: hagiograph::Record<Key, Id>,
    pub events: BTreeMap<Key, Event>,
    pub reach: Reach,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<Edited>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nudges: Vec<crate::directing::Nudge>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub laws: BTreeMap<Key, crate::asserted::Law>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub agreements: BTreeMap<Id, crate::social::Agreement>,
    #[serde(default, skip_serializing_if = "crate::asserted::Records::is_empty")]
    pub asserted: crate::asserted::Records,
    #[serde(default, skip_serializing_if = "crate::attention::Windows::is_empty")]
    pub attention: crate::attention::Windows,
    #[serde(default, skip_serializing_if = "Movement::immediate")]
    pub movement: Movement,
    #[serde(default, skip_serializing_if = "crate::spread::Spreads::is_empty")]
    pub spreads: crate::spread::Spreads,
    #[serde(default, skip_serializing_if = "crate::projects::Projects::is_empty")]
    pub projects: crate::projects::Projects,
    #[serde(default, skip_serializing_if = "crate::institutions::Records::is_empty")]
    pub institutions: crate::institutions::Records,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub spatial_poses: BTreeMap<Id, crate::spatial::foraging::Resident>,
    #[serde(default, skip_serializing_if = "crate::schema::is_zero_turn")]
    pub turn: i64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stores: BTreeMap<Id, isometer_space::store::SiteStore<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hunks: BTreeMap<Id, isometer_space::hunks::HunkTable>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub books: crate::hunks::Books,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conjured: Vec<crate::hunks::Conjured>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: crate::hunks::Parts,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sections: crate::hunks::Sections,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emitters: Vec<crate::hunks::Emitter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pushes: Vec<crate::hunks::Pushed>,
    #[serde(default)]
    pub cells: crate::cells::Cells,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub settled: BTreeSet<Id>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub through: BTreeMap<Id, Tick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_clock: Option<crate::population::dynamics::Clock>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Accepted,
    Blocked(String),
    Refused(String),
    RiskOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub id: Key,
    pub tick: Tick,
    pub revision: Key,
    pub actor: Id,
    pub target: Option<Id>,
    pub count: u64,
    pub chosen: Key,
    pub foregone: Vec<Key>,
    pub cause: Option<Key>,
    pub facts_read: Vec<String>,
    pub effects: Vec<Effect>,
    pub outcome: Outcome,
    pub matter_before: u128,
    pub matter_after: u128,
    #[serde(default, skip_serializing_if = "nothing")]
    pub issued: u128,
}

fn nothing(amount: &u128) -> bool {
    *amount == 0
}

impl Receipt {
    pub fn accepted(&self) -> bool {
        matches!(self.outcome, Outcome::Accepted | Outcome::RiskOutcome)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    pub evaluations: u64,
    pub represented: u64,
    pub accepted: u64,
    pub blocked: u64,
    #[serde(default, skip_serializing_if = "zero_work")]
    pub arrivals: u64,
}
fn zero_work(n: &u64) -> bool { *n == 0 }

#[derive(Clone, Debug)]
pub struct Simulation {
    pub(crate) genesis: std::sync::Arc<Genesis>,
    pub(crate) state: State,
    pub(crate) mode: Execution,
    pub(crate) revision: Key,
    pub(crate) conserved: u128,
    pub(crate) issued: u128,
    pub(crate) targets: Option<crate::targets::Targets>,
    pub(crate) far_food: Option<crate::spatial::FarFood>,
    pub(crate) filed: Option<crate::schedule::Filed>,
    pub(crate) pass: Option<crate::schedule::Pass>,
    pub(crate) frame: Option<crate::schedule::Frame>,
    pub(crate) sun: crate::light::SunMemo,
    pub(crate) project_inputs: Option<(Id, Vec<Key>)>,
    pub(crate) project_decision: Option<crate::projects::DecisionContext>,
    pub(crate) project_decision_stamp: Option<crate::projects::DecisionStamp>,
    pub(crate) institution_decision: Option<crate::institutions::DecisionContext>,
    pub(crate) institution_decision_stamp: Option<crate::institutions::DecisionStamp>,
    pub(crate) graft_input: Option<crate::graft::Input>,
    pub(crate) owned_report: crate::projects::debit::Report,
    pub(crate) owned_planning: bool,
    pub(crate) journal: Option<crate::journal::Journal>,
    pub(crate) watch: crate::watch::Watch,
    pub(crate) flows: crate::flows::Flows,
    pub(crate) chosen: crate::directing::Chosen,
    pub(crate) journeys: Option<crate::journey::Journeys>,
    pub(crate) geometry_resolutions: crate::operations::Resolutions,
    pub(crate) spatial_resolutions: crate::spatial::Resolutions,
    pub(crate) spatial_geometry: crate::spatial::GeometryCache,
    pub(crate) foraging_routes: crate::spatial::foraging::RouteCache,
    pub(crate) birth_bodies: crate::inherit::Cache,
    pub(crate) calendar_offset: Tick,
    pub(crate) daily: crate::population::dynamics::Cache,
}

impl Simulation {
    pub fn new(mut genesis: Genesis, mode: Execution) -> Result<Self> {
        crate::climate::processes(&mut genesis.rules)?;
        genesis.validate()?;
        let revision = genesis.rules.revision();
        let mut state = State {
            tick: genesis.started,
            next_action: 0,
            population: genesis.population.clone(),
            sites: genesis.sites.clone(),
            lineages: genesis.lineages.clone(),
            locations: BTreeMap::new(),
            polities: BTreeMap::new(),
            relations: crate::ecology::pocket::founding_contacts(&genesis),
            notes: Vec::new(),
            roots: BTreeSet::new(),
            released: BTreeMap::new(),
            record: Default::default(),
            events: BTreeMap::new(),
            reach: Reach::default(),
            edits: Vec::new(),
            nudges: Vec::new(),
            laws: BTreeMap::new(),
            agreements: BTreeMap::new(),
            asserted: Default::default(),
            attention: Default::default(),
            movement: Movement::Routed,
            spreads: genesis.spreads.clone(),
            projects: crate::projects::Projects::default(),
            institutions: Default::default(),
            spatial_poses: crate::spatial::foraging::founding_poses(&genesis),
            turn: 0,
            stores: BTreeMap::new(),
            hunks: BTreeMap::new(),
            books: BTreeMap::new(),
            conjured: Vec::new(),
            parts: BTreeMap::new(),
            sections: BTreeMap::new(),
            emitters: Vec::new(),
            pushes: Vec::new(),
            cells: crate::cells::Cells {
                sites: Default::default(),
                stepped: genesis.started,
            },
            settled: BTreeSet::new(),
            through: BTreeMap::new(),
            daily_clock: None,
        };
        if let Some(rule) = &genesis.rules.continuity {
            crate::lineage::continuity::initialize(&mut state, rule)?;
        }
        let conserved = matter(&state, &genesis.rules);
        Ok(Self {
            genesis: std::sync::Arc::new(genesis),
            state,
            mode,
            revision,
            conserved,
            issued: 0,
            targets: None,
            far_food: None,
            filed: None,
            pass: None,
            frame: None,
            sun: Default::default(),
            project_inputs: None,
            project_decision: None,
            project_decision_stamp: None,
            institution_decision: None,
            institution_decision_stamp: None,
            graft_input: None,
            owned_report: Default::default(),
            owned_planning: false,
            journal: None,
            watch: Default::default(),
            flows: Default::default(),
            chosen: Default::default(),
            journeys: None,
            geometry_resolutions: Default::default(),
            spatial_resolutions: Default::default(),
            spatial_geometry: Default::default(),
            foraging_routes: Default::default(),
            birth_bodies: Default::default(),
            calendar_offset: 0,
            daily: Default::default(),
        })
    }
    pub fn state(&self) -> &State {
        &self.state
    }
    pub(crate) fn body_at_start(&self, id: Id) -> Option<&Entity> {
        let kept = self.frame.as_ref().and_then(|f| f.body(id));
        kept.or_else(|| self.state.population.get(id))
    }
    pub(crate) fn body_shared_at_start(&self, id: Id) -> Option<&std::sync::Arc<Entity>> {
        let kept = self.frame.as_ref().and_then(|f| f.body_shared(id));
        kept.or_else(|| self.state.population.get_shared(id))
    }
    pub(crate) fn books_at_start(&self, id: Id) -> Option<std::sync::Arc<Ledger>> {
        let body = self.body_at_start(id)?;
        Some(self.frame.as_ref().map_or_else(
            || std::sync::Arc::new(crate::anatomy::books(body)),
            |frame| frame.books(id, body),
        ))
    }
    pub(crate) fn site_at_start(&self, id: Id) -> Option<&Site> {
        let kept = self.frame.as_ref().and_then(|f| f.site(id));
        kept.or_else(|| self.state.sites.get(&id))
    }
    pub fn genesis(&self) -> &Genesis {
        &self.genesis
    }
    pub fn mode(&self) -> Execution {
        self.mode
    }
    pub fn set_mode(&mut self, mode: Execution) {
        self.mode = mode;
    }
    pub fn state_hash(&self) -> u64 {
        self.witness().digest()
    }
    pub(crate) fn state_hash_v2(&self) -> u64 {
        use isometer_core::snapshot::{encode, hash_bytes};
        let (seed, revision, world, state) = self.witnessed();
        hash_bytes(&encode(&(seed, revision, world, preimage::State::from(&state))).expect("sim schema encodes"))
    }
    pub(crate) fn state_hash_v1(&self) -> Key {
        crate::digest(&self.witnessed())
    }
    fn witnessed(&self) -> (u64, &Key, &WorldTraits, State) {
        let mut state = self.state.clone();
        state.population = state.population.normalized();
        (
            self.genesis.seed,
            &self.revision,
            &self.genesis.world,
            state,
        )
    }
    pub fn matter(&self) -> u128 {
        matter(&self.state, &self.genesis.rules)
    }
    pub fn execute(
        &mut self,
        actor: Id,
        target: Option<Id>,
        process: &str,
        cause: Option<Key>,
    ) -> Receipt {
        self.apply(actor, target, process, cause, 1)
    }
    pub fn advance(&mut self, ticks: Tick) -> Result<Work> {
        let end = self
            .state
            .tick
            .checked_add(ticks)
            .ok_or("clock exhausted")?;
        let outer = self.begin();
        let work = self.advance_expiring(end);
        self.finish(outer, work.is_ok());
        work
    }
    pub(crate) fn begin(&mut self) -> bool {
        let fresh = self.journal.is_none();
        if fresh {
            self.journal = Some(crate::journal::Journal::new(&self.state, self.conserved));
            self.watch_from();
            self.flows_from();
        }
        fresh
    }
    pub(crate) fn finish(&mut self, outer: bool, accepted: bool) {
        if !outer {
            return;
        }
        let journal = self.journal.take().expect("an advance under way");
        if !accepted {
            self.conserved = journal.conserved();
            journal.rollback(&mut self.state);
            self.unwatch();
            self.unflow();
        }
    }
    pub fn inspect(&mut self, id: Id) -> Result<()> {
        self.state.population.lift(id)?;
        self.state.roots.insert(id);
        self.state.released.remove(&id);
        Ok(())
    }
    pub fn release(&mut self, id: Id) {
        if self.state.roots.remove(&id) {
            self.state.released.insert(
                id,
                self.state
                    .tick
                    .saturating_add(self.genesis.rules.collection_buffer),
            );
        }
    }
    pub fn kept(&self) -> BTreeSet<Id> {
        let mut roots = self.state.roots.clone();
        roots.extend(self.project_identity_roots());
        roots.extend(self.institution_identity_roots());
        roots.extend(self.attention_roots());
        roots.extend(self.state.attention.buffered(self.state.tick));
        roots.extend(
            self.state
                .released
                .iter()
                .filter(|(_, until)| **until > self.state.tick)
                .map(|(id, _)| *id),
        );
        for note in &self.state.notes {
            if note.core.stance == wing_impresa::Stance::Associate
                && note.expires.is_none_or(|t| t > self.state.tick)
            {
                for subject in [&note.core.subject, &note.core.object] {
                    if let Some(id) = subject.strip_prefix("entity:").and_then(|s| s.parse().ok()) {
                        roots.insert(id);
                    }
                }
            }
        }
        for event in self.state.events.values().filter(|e| e.legend) {
            roots.insert(event.subject);
        }
        loop {
            let before = roots.len();
            for relation in &self.state.relations {
                if roots.contains(&relation.subject) {
                    roots.insert(relation.object);
                }
            }
            for p in self
                .state
                .polities
                .values()
                .filter(|p| p.ended_by.is_none())
            {
                roots.extend(&p.constitution.members);
            }
            if roots.len() == before {
                break;
            }
        }
        roots
    }
    pub fn collect(&mut self) -> usize {
        let before = self.state.population.groups.len();
        let roots = self.kept();
        self.state.population.restrict(&roots);
        before.saturating_sub(self.state.population.groups.len())
    }
}

pub(crate) fn matter(state: &State, rules: &Rules) -> u128 {
    let mass = |a: &Ledger| crate::spread::ledger_mass(a, rules, &state.spreads);
    let bodies = state
        .population
        .groups
        .values()
        .map(|g| mass(&crate::anatomy::books(&g.entity)) * u128::from(g.count))
        .sum::<u128>();
    u128::try_from(bodies as i128 + crate::band::pooled(state, rules)).expect("a band holds at least what its pool takes")
        + state
            .sites
            .values()
            .map(|s| mass(&s.accounts))
            .sum::<u128>()
        + state
            .polities
            .values()
            .map(|p| mass(&p.accounts))
            .sum::<u128>()
        + state.spreads.places.iter().map(|p| mass(&p.accounts)).sum::<u128>()
        + state.spreads.transit.iter().map(|t| u128::from(t.amount)).sum::<u128>()
        + state.projects.records.values().map(|p| mass(&p.reserved) + mass(&p.construction)).sum::<u128>()
        + state.books.values().flat_map(|b| b.values()).map(mass).sum::<u128>()
}
