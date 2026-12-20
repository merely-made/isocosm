use std::collections::{BTreeMap, BTreeSet};

use super::refs::{KINGDOMS, process_name};
use super::{Effect, Model, Origin, Part, Status, Trait};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dropped {
    pub considered: usize,
    pub filtered: usize,
    pub duplicate: usize,
}

fn sorted_union(a: &[String], b: &[String]) -> Vec<String> {
    a.iter().chain(b).cloned().collect::<BTreeSet<_>>().into_iter().collect()
}

fn short(key: &str) -> &str {
    key.split_once(':').map_or(key, |(_, name)| name)
}

pub(super) fn sensible(t: &Trait, effect: &Effect, kingdom: &str) -> bool {
    t.kingdoms.iter().any(|k| k == kingdom)
        && (effect.kingdoms.is_empty() || effect.kingdoms.iter().any(|k| k == kingdom))
        && (effect.only.is_empty() || effect.only.contains(&t.key))
        && t.sites.contains(&effect.site)
        && effect.accepts.contains(&t.category)
        && (effect.processes.is_empty()
            || effect.processes.iter().any(|p| p == process_name(&t.process)))
        && t.models.iter().any(|m| effect.models.contains(m))
}

pub fn generate(traits: &[Trait], effects: &[Effect], authored: &[Part]) -> (Vec<Part>, Dropped) {
    let mut seen: BTreeSet<String> = authored.iter().map(Part::fingerprint).collect();
    let mut parts = Vec::new();
    let mut dropped = Dropped::default();
    for t in traits {
        for effect in effects {
            for kingdom in KINGDOMS {
                if !t.kingdoms.iter().any(|k| k == kingdom) {
                    continue;
                }
                dropped.considered += 1;
                if !sensible(t, effect, kingdom) {
                    dropped.filtered += 1;
                    continue;
                }
                let models: Vec<Model> =
                    t.models.iter().copied().filter(|m| effect.models.contains(m)).collect();
                let part = Part {
                    key: format!(
                        "part:{}-{}-{}",
                        short(kingdom),
                        short(&t.key),
                        short(&effect.key)
                    ),
                    kingdom: kingdom.to_string(),
                    process: t.process.clone(),
                    shape: t.shape.clone(),
                    traits: vec![t.key.clone()],
                    effects: BTreeMap::from([(effect.site, vec![effect.key.clone()])]),
                    admits: sorted_union(&t.admits, &effect.admits),
                    emits: sorted_union(&t.emits, &effect.emits),
                    cost_mg: t.cost_mg + effect.cost_mg,
                    models,
                    analogue: format!("{}; {}", t.analogue, effect.analogue),
                    status: Status::Proposed { process: String::new() },
                    waits_on: Vec::new(),
                    origin: Origin::Generated,
                };
                if seen.insert(part.fingerprint()) {
                    parts.push(part);
                } else {
                    dropped.duplicate += 1;
                }
            }
        }
    }
    (parts, dropped)
}
