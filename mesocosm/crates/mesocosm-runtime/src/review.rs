use std::path::Path;

use cosmograph::directing::interim::Interim;
use cosmograph::history::Command;
use cosmograph::process::Registry;
use cosmograph::schema::Entity;
pub use cosmograph::lineage::{Offer, Reading, Review};
use mesocosm_phenotype::express::{Allocation, Entropy, Policy, Request, Runner, lower};
use mesocosm_phenotype::{Admission, asset, discover};

pub(crate) fn of(interim: &Interim) -> Option<Review> {
    let critter = interim.critter()?;
    let pop = &interim.session.sim.state().population;
    let lineage = pop.get(critter)?.lineage.clone();
    Review::of(&interim.session, &lineage, interim.pace.scoring).ok()
}

#[derive(Clone, Debug, Default)]
pub struct Authored {
    scripts: Vec<(String, String)>,
    policy: Policy,
    terms: mesocosm_phenotype::TermTable,
    affinity: Option<cosmograph::rules::Affinity>,
    styles: mesocosm_phenotype::StyleSheet,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposed {
    pub offer: usize,
    pub script: String,
    pub cells: Result<u32, String>,
    pub allocation: Option<Allocation>,
}

impl Proposed {
    pub fn commands(&self, entity: cosmograph::schema::Id) -> Vec<Command> {
        let Some(allocation) = self.allocation.as_ref().filter(|_| self.cells.is_ok()) else {
            return vec![];
        };
        allocation
            .parts
            .iter()
            .map(|(part, tracts)| Command::Express {
                entity,
                part: *part,
                tracts: tracts.clone(),
            })
            .collect()
    }
}

impl Authored {
    pub fn load(root: &Path) -> Result<Self, Admission> {
        let manifest = discover(root)?;
        let mut scripts = Vec::with_capacity(manifest.expression.len());
        for relative in &manifest.expression {
            let path = asset(root, &manifest, relative)?;
            let source = std::fs::read_to_string(&path).map_err(|e| Admission::Unreadable {
                path: path.display().to_string(),
                why: e.to_string(),
            })?;
            scripts.push((relative.clone(), source));
        }
        Ok(Self {
            scripts,
            policy: Policy::default(),
            styles: manifest.style_sheet(),
            terms: manifest.terms,
            affinity: manifest.affinity,
        })
    }

    pub(crate) fn saved(&self) -> crate::continuation::SavedExpressionSource {
        crate::continuation::SavedExpressionSource { scripts: self.scripts.clone(),
            fuel: self.policy.fuel, max_output_bytes: self.policy.max_output_bytes,
            max_depth: self.policy.max_depth, max_entries: self.policy.max_entries,
            terms: self.terms.clone(), affinity: self.affinity.clone() }
    }

    pub(crate) fn from_saved(source: &crate::continuation::SavedExpressionSource) -> Result<Self, String> {
        let policy = Policy { fuel: source.fuel, max_output_bytes: source.max_output_bytes,
            max_depth: source.max_depth, max_entries: source.max_entries,
            ..Policy::default() };
        let ceiling = Policy::default();
        if policy.fuel <= 0 || policy.fuel > ceiling.fuel
            || policy.max_output_bytes == 0 || policy.max_output_bytes > ceiling.max_output_bytes
            || policy.max_depth == 0 || policy.max_depth > ceiling.max_depth
            || policy.max_entries == 0 || policy.max_entries > ceiling.max_entries {
            return Err("saved expression exceeds the existing host policy".into());
        }
        source.terms.validate()?;
        Ok(Self { scripts: source.scripts.clone(), policy,
            terms: source.terms.clone(), affinity: source.affinity.clone(),
            styles: Default::default() })
    }

    pub fn terms(&self) -> &mesocosm_phenotype::TermTable { &self.terms }

    pub fn styles(&self) -> &mesocosm_phenotype::StyleSheet { &self.styles }

    pub fn affinity(&self) -> Option<&cosmograph::rules::Affinity> { self.affinity.as_ref() }

    pub fn validate_world(&self, genesis: &cosmograph::simulation::Genesis) -> Result<(), String> {
        if let Some(affinity) = &self.affinity {
            affinity.validate()?;
            if affinity != &genesis.rules.affinity.clone().unwrap_or_default() {
                return Err("pack affinity conflicts with the world's saved native law".into());
            }
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.scripts.is_empty()
    }

    pub fn propose(&self, review: &Review, body: &Entity, held: &[String], seed: u64) -> Vec<Proposed> {
        let registry = Registry::native();
        let entropy = Entropy::from_seed(cosmograph::draw(seed, "authored", &[review.tick]));
        let material = body.accounts.values().fold(0u64, |a, b| a.saturating_add(*b));
        let mut out = Vec::new();
        for (index, offer) in review.offers.iter().enumerate() {
            let mut declared = declared(offer);
            declared.retain(|f| !held.contains(f));
            if declared.is_empty() {
                continue;
            }
            let request = Request::frozen(registry, body, declared, material, vec![]);
            for (name, source) in &self.scripts {
                let lowered = Runner::load(source, self.policy)
                    .and_then(|mut runner| runner.propose(&request, &entropy))
                    .and_then(|proposal| lower(registry, body, &proposal));
                let cells = lowered
                    .as_ref()
                    .map_err(|r| r.clone())
                    .and_then(|allocation| allocation.commit(&mut body.clone()))
                    .map_err(|refused| refused.words());
                out.push(Proposed {
                    offer: index,
                    script: name.clone(),
                    cells,
                    allocation: lowered.ok(),
                });
            }
        }
        out
    }
}

pub(crate) fn qualified(function: &str) -> String {
    format!("mesocosm:{}", function.trim_start_matches("function:"))
}

fn declared(offer: &Offer) -> Vec<String> {
    let mut out: Vec<String> = offer
        .commands
        .iter()
        .filter_map(|c| match c {
            Command::Revise { development, .. } => Some(&development.tracts),
            _ => None,
        })
        .flatten()
        .map(|t| qualified(&t.function))
        .collect();
    out.sort();
    out.dedup();
    out
}
