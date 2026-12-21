use crate::{Result, population::Population, rules::*, schema::*, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const FOUNDING_FLOOR: u64 = 6;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Founding {
    pub seed: u64,
    pub sites: u32,
    pub population: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<Density>,
    pub lineages: u32,
    pub cohort_size: u64,
    pub stock_min: u64,
    pub stock_max: u64,
    pub period_max: u64,
    pub base_unit_micrometres: u64,
    pub ecology: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<crate::map::Layout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<crate::preset::Preset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bodies: Option<crate::bodied::Bodies>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub played: Option<crate::directing::Played>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_memory: Option<crate::rules::PlaceMemory>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affinity: Option<Affinity>,
    #[serde(default, skip_serializing_if = "crate::ecology::Rates::is_stock")]
    pub ecology_rates: crate::ecology::Rates,
    #[serde(default, skip_serializing_if = "crate::ecology::Web::is_levels")]
    pub web: crate::ecology::Web,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub experimental_food_contract: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dormancy: Option<crate::rules::Dormancy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass_law: Option<crate::ecology::MassLaw>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<crate::ecology::Limits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rot: Option<crate::ecology::Rot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoilage: Option<crate::ecology::Spoilage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repertoire: Option<crate::repertoire::Repertoire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub categories: Option<crate::ecology::Categories>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard: Option<crate::ecology::Guard>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inherit: bool,
    #[serde(default, skip_serializing_if = "crate::schema::is_zero_u8")]
    pub inherited_variation: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_reserve: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub population_bands: Option<crate::band::Banding>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cohort_births: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mutualism: Option<crate::ecology::Mutualism>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pocket: Option<crate::ecology::pocket::Pocket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detritus: Option<crate::ecology::Detritus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutrients: Option<crate::ecology::Nutrients>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub body_maps: BTreeMap<Key, crate::bodied::BodyMap>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub unstocked_lineages: BTreeSet<u32>,
}

mod defaults;
mod density;
pub use density::{Density, Adaptations};
mod kingdom_draw;
#[cfg(test)]
mod kingdom_draw_tests;
mod habitats;
mod starter;
pub use kingdom_draw::{FoundingForm, KingdomDraw, LIVINGS};
pub use habitats::WorldBody;
mod helpers;
pub(crate) use helpers::process;
use helpers::set;

impl Founding {
    pub fn generate(&self) -> Result<Genesis> {
        if let Some((prepared, roster)) = self.drawn_founding()? {
            let mut g = prepared.generate_inner(&roster)?;
            let mut declared = self.clone();
            declared.lineages=roster.iter().map(|(_,n)|n).sum();
            declared.played=prepared.played;
            g.founding = Some(declared);
            return Ok(g);
        }
        self.generate_inner(&[])
    }

    fn generate_inner(&self, roster: &[(FoundingForm, u32)]) -> Result<Genesis> {
        self.check_domain(roster)?;
        let random = |domain: &str, i| crate::draw(self.seed, domain, &[i]);
        let mut lineages = BTreeMap::from([(
            "world:ground".into(),
            Lineage { registry: None,
                form: None,
                policy: None,
                parent: None,
                revision: 1,
                traits: BTreeSet::new(),
                kingdom: "kingdom:world".into(),
                development: None,
                decides: None, meals: Default::default(), regard: Default::default(), ate: Default::default(), held: Default::default(),
            },
        )]);
        let mut accounts = BTreeMap::from([
            (
                "world:soil".into(),
                AccountKind::Matter {
                    lineage: "world:ground".into(),
                    reserve: false,
                    provision: false,
                },
            ),
            ("sim:energy".into(), AccountKind::Energy),
            ("sim:attention".into(), AccountKind::Attention),
            ("sim:time".into(), AccountKind::Time),
            ("sim:obligation".into(), AccountKind::Obligation),
        ]);
        let mut processes = BTreeMap::new();
        let mut traits = BTreeSet::new();
        let kingdoms = [
            "kingdom:flora",
            "kingdom:fauna",
            "kingdom:myco",
            "kingdom:micro",
        ];
        for i in 0..self.lineages {
            let lineage = format!("lineage:{i}");
            let ability = format!("ability:cycle-{i}");
            traits.insert(ability.clone());
            lineages.insert(
                lineage.clone(),
                Lineage { registry: None,
                    form: None,
                    policy: None,
                    parent: None,
                    revision: 1,
                    traits: BTreeSet::from([ability.clone()]),
                    kingdom: kingdoms[i as usize % kingdoms.len()].into(),
                    development: None,
                    decides: None, meals: Default::default(), regard: Default::default(), ate: Default::default(), held: Default::default(),
                },
            );
            let n = 2 + random("compartments", u64::from(i)) % 3;
            for j in 0..n {
                accounts.insert(
                    format!("matter:{i}-{j}"),
                    AccountKind::Matter {
                        lineage: lineage.clone(),
                        reserve: false,
                        provision: false,
                    },
                );
            }
            for j in 0..n {
                let source = format!("matter:{i}-{j}");
                let destination = format!("matter:{i}-{}", (j + 1) % n);
                let amount = 1 + random("rate", u64::from(i) * 8 + j) % 5;
                let id = format!("process:cycle-{i}-{j}");
                let mut p = process(
                    &id,
                    Causation::Choice,
                    vec![Effect::Transform {
                        who: Binding::Actor,
                        take: BTreeMap::from([(source.clone(), amount)]),
                        give: BTreeMap::from([(destination, amount)]),
                        conversion: None,
                    }],
                );
                p.requires.extend([
                    Query::Trait {
                        who: Binding::Actor,
                        key: ability.clone(),
                    },
                    Query::Account {
                        who: Binding::Actor,
                        key: source,
                        at_least: amount,
                    },
                    Query::Condition {
                        key: "world:habitable".into(),
                        at_least: 1,
                    },
                ]);
                p.period = Some(1 + random("period", u64::from(i) * 8 + j) % self.period_max);
                processes.insert(id, p);
            }
        }
        helpers::world_processes(&mut processes);
        let mut rules = Rules {
            root_stores: BTreeMap::new(),
            soil_beds: BTreeMap::new(),
            climate: None,
            kingdoms: None,
            exertion: None,
            hosting: None,
            dormancy: None,
            spoilage: None,
            repertoire: None,
            categories: None,
            guard: None,
            inherit: false,
            inherited_variation: 0,
            mutualism: None,
            detritus: None,
            nutrients: None,
            body: None,
            kinds: BTreeMap::new(),
            affinity: self.affinity.clone(),
            compatibility: None,
            systems: Default::default(),
            carriage: self.local_reserve.map(|per_cell| Carriage { per_cell }),
            continuity: None,
            local_reserve: self.local_reserve.is_some(),
            directing: None,
            telling: None,
            banding: self.population_bands,
            cohort_births: self.cohort_births,
            speed: None,
            foreground_walks: false,
            route_refusal_limit: None,
            social: None,
            spread_capacity: None,
            material_recipes: BTreeMap::new(),
            projects: None,
            step_profiles: BTreeMap::new(),
            birth_profiles: BTreeMap::new(),
            owned_stock: None,
            party_relations: BTreeMap::new(),
            pace_profiles: BTreeMap::new(),
            institutions: BTreeMap::new(),
            institution_producers: BTreeMap::new(),
            item_custody: None,
            defence: None,
            global_collapse: Some(crate::collapse::extinction()),
            spatial_templates: None,
            senses: None,
            ecology_witness: None,
            founding_events: false,
            companions: None,
            sun: None,
            sunlight_credit: crate::light::CreditRule::FixedV1,
            version: crate::VERSION,
            accounts,
            conditions: set(&["world:habitable", "world:weather"]),
            traits,
            relations: set(&["sim:parent", "sim:member", "sim:owns"]),
            note_kinds: set(&["sim:act", "sim:observed", "sim:discover"]),
            processes,
            field: FieldPolicy {
                strength: 1_000_000,
                decay_per_tick: 10_000,
                legend_floor: 250_000,
            },
            limits: Limits {
                entities: 1_000_001 + u64::from(self.sites),
                ..Limits::default()
            },
            epoch_ticks: 1,
            collection_buffer: 16,
            competitions: BTreeMap::new(),
            similitude: None,
            mind: None,
            tick_microseconds: None,
            shapes: BTreeSet::new(),
            functions: BTreeMap::new(),
            skeleton: None,
            epoch: Default::default(),
            deep_time: Default::default(),
        };
        if !roster.is_empty() {
            let richness = |k| roster.iter().find(|(kind,_)| *kind==k).map_or(0,|(_,n)|*n as usize);
            rules.limits.processes = rules.limits.processes.max(3*richness(FoundingForm::Plant)*richness(FoundingForm::Fungus)
                + 32*self.lineages as usize + if self.map.is_some() { 4 } else { 8*self.sites as usize });
        }
        rules.epoch_ticks = crate::rules::year_ticks(rules.tick_microseconds());
        let mut sites = BTreeMap::new();
        for i in 0..u64::from(if self.map.is_some() { 0 } else { self.sites }) {
            let mut neighbours = BTreeSet::new();
            if self.sites > 1 {
                neighbours.insert((i + 1) % u64::from(self.sites));
            }
            if self.sites > 2 {
                let extra = random("route", i) % u64::from(self.sites);
                if extra != i {
                    neighbours.insert(extra);
                }
            }
            sites.insert(
                i,
                Site {
                    terrain_seed: random("terrain", i),
                    accounts: BTreeMap::new(),
                    conditions: BTreeMap::from([
                        ("world:habitable".into(), 1),
                        ("world:weather".into(), 0),
                    ]),
                    routes: neighbours
                        .into_iter()
                        .map(|to| Route {
                            to,
                            travel: 1 + random("distance", i * 256 + to) % 4,
                            transmission: 500_000
                                + (random("transmission", i * 256 + to) % 500_001) as u32,
                            border: None,
                            authored: None,
                        })
                        .collect(),
                    authored: None,
                },
            );
        }
        let mut footprint = None;
        let mut materials = Vec::new();
        let mut shape: Key = "shape:graph".into();
        if let Some(layout) = &self.map {
            let laid = layout.lay(self.seed, self.sites)?;
            rules.conditions.extend(laid.conditions);
            rules.skeleton = Some(laid.skeleton);
            sites = laid.sites;
            footprint = Some(laid.footprint);
            materials = laid.materials;
            shape = laid.shape;
        }
        if let Some(preset) = self.preset {
            preset.apply(&mut rules.conditions, &mut sites);
            rules.sun = Some(preset.sun_rules());
        }
        let mut population = Population::default();
        for &i in sites.keys() {
            population.next_id = i;
            population.insert(
                Entity {
                    drawn: None,
                    lineage: "world:ground".into(),
                    kingdom: "kingdom:world".into(),
                    scale: "scale:macro".into(),
                    provenance: Provenance::Intrinsic("world:ground".into()),
                    method: Method::Inert,
                    place: i,
                    arrived: 0,
                    visits: vec![],
                    journey: None,
                    born: 0,
                    alive: true,
                    body_revision: 1,
                    body: None,
                    parts: BTreeMap::new(),
                    traits: BTreeSet::new(),
                    accounts: BTreeMap::new(),
                    skills: BTreeMap::new(),
                    tenets: BTreeMap::new(),
                    disposition: [0; 5],
                    soma: vec![],
                    absent: vec![],
                    systems: BTreeMap::new(),
                    varied: vec![],
                    patch: None,
                    authored: None,
                    settled: None,
                    spent: None,
                    learned: None,
                    died: None,
                    places: None,
                    switched: Vec::new(), ancestry: None, work: None,
                },
                1,
            )?;
        }
        population.next_id = u64::from(self.sites);
        if self.unstocked_lineages.iter().any(|i| *i >= self.lineages) {
            return Err("cannot omit founders of an unknown lineage".into());
        }
        let mut genesis = Genesis {
            started: 0,
            spreads: Default::default(),
            version: crate::VERSION,
            seed: self.seed,
            dynamics: None,
            founding: Some(self.clone()),
            rules,
            lineages,
            sites,
            population,
            world: WorldTraits {
                forms: Default::default(),
                shape,
                scale: "scale:macro".into(),
                base_unit_micrometres: self.base_unit_micrometres,
                static_traits: BTreeSet::new(),
                magic: BTreeMap::new(),
                canon: defaults::canon(),
                parent_world: None,
                neighbours: BTreeMap::new(),
                footprint,
                materials,
                hunks: Default::default(),
                tissues: Default::default(),
                fields: Default::default(),
                conversions: Vec::new(),
            },
        };
        habitats::found(self, roster, &mut genesis)?;
        let placements = crate::profile::Span::new("founding:placement");
        let mut settled = self.settle(&mut genesis)?.into_iter();
        let mut remaining = if self.lineages == 0 || self.density.is_some() { 0 } else { self.population };
        let mut group = 0;
        let cohort = if roster.is_empty() || self.lineages == 0 { self.cohort_size }
            else { self.cohort_size.min(self.population / u64::from(self.lineages)) };
        let floor = u64::from(self.lineages) * FOUNDING_FLOOR.div_ceil(cohort.max(1));
        loop {
            let (i, place, count) = if let Some(founders) = settled.next() {
                founders
            } else if remaining > 0 {
                let i = if group < floor { group % u64::from(self.lineages) }
                    else if roster.is_empty() { self.web.founder(self.lineages,random("lineage",group),self.ecology_rates) }
                    else { self.web.draw_founder(self.lineages,random("lineage",group),self.ecology_rates,|i|self.role(i)) };
                let count = cohort.min(remaining);
                remaining -= count;
                (i, self.founder_site(i, group), count)
            } else { break; };
            let lineage = format!("lineage:{i}");
            let n = 2 + random("compartments", i) % 3;
            let mut accounts = BTreeMap::from([("world:soil".into(), 4)]);
            for j in 0..n {
                accounts.insert(
                    format!("matter:{i}-{j}"),
                    self.stock_min
                        + random("stock", group * 8 + j) % (self.stock_max - self.stock_min + 1),
                );
            }
            if self.unstocked_lineages.contains(&(i as u32)) {
                genesis.population.next_id = genesis.population.next_id.checked_add(count).ok_or("founder identity exhausted")?;
                group += 1;
                continue;
            }
            genesis.population.insert(
                Entity {
                    drawn: None,
                    lineage: lineage.clone(),
                    kingdom: genesis.lineages[&lineage].kingdom.clone(),
                    scale: "scale:meso".into(),
                    provenance: Provenance::Born(lineage.clone()),
                    method: Method::Reactive,
                    place,
                    arrived: 0,
                    visits: vec![],
                    journey: None,
                    born: 0,
                    alive: true,
                    body_revision: 1,
                    body: None,
                    parts: BTreeMap::from([(
                        PartId(0),
                        Part {
                            traits: genesis.lineages[&lineage].traits.clone(),
                            graft_origin: None,
                            nourishment: None,
                            ..Default::default()
                        }
                        .into(),
                    )]),
                    traits: genesis.lineages[&lineage].traits.clone(),
                    accounts,
                    skills: BTreeMap::new(),
                    tenets: BTreeMap::new(),
                    disposition: [0; 5],
                    soma: vec![],
                    absent: vec![],
                    systems: BTreeMap::new(),
                    varied: vec![],
                    patch: None,
                    authored: None,
                    settled: None,
                    spent: None,
                    learned: None,
                    died: None,
                    places: None,
                    switched: Vec::new(), ancestry: None, work: None,
                },
                count,
            )?;
            group += 1;
        }
        let homes: BTreeSet<_> = genesis.population.groups.values().map(|g| g.entity.place).collect();
        for id in homes {
            genesis.found_site(id)?;
        }
        drop(placements);
        if self.ecology {
            let _phase = crate::profile::Span::new("founding:ecology");
            crate::ecology::configure(self, &mut genesis)?;
        }
        crate::inherit::apply(self, &mut genesis)?;
        if let Some(bodies) = &self.bodies {
            let _phase = crate::profile::Span::new("founding:bodies");
            match self.ecology && self.ecology_rates == crate::ecology::Rates::WorldTime && !self.experimental_food_contract {
                true => crate::bodied::embody_within(&mut genesis, bodies, Some(crate::ecology::world_time::Plants::default()))?,
                false => crate::bodied::embody(&mut genesis, bodies)?,
            }
        }
        if let Some(played) = self.played {
            crate::directing::found::found(self, &mut genesis, played)?;
        }
        if let Some(memory) = self.place_memory {
            genesis.rules.directing.get_or_insert_with(Default::default).place_memory = Some(memory);
        }
        let finish=crate::profile::Span::new("founding:finish");
        crate::ecology::finish(self, &mut genesis)?;
        drop(finish);
        let poses=crate::profile::Span::new("founding:templates");
        crate::spatial::Templates::declare(&mut genesis)?;
        drop(poses);
        let _validation=crate::profile::Span::new("founding:validate");
        genesis.validate()?;
        Ok(genesis)
    }
}
