use cosmograph::{directing::readings, schema::{Entity, Id, Key}, simulation::Simulation};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SiteHold {
    pub land: u64,
    pub hosts: u64,
}

pub fn held_surfaces(sim: &Simulation, participant: Id) -> Vec<Key> {
    sim.holds(participant).into_iter()
        .filter(|key| sim.is_surface(key) && readings::held(sim, key).is_some_and(|held| !held.ended))
        .collect()
}

pub fn carries_held(entity: &Entity, surfaces: &[Key]) -> bool {
    surfaces.iter().any(|key| entity.accounts.get(key).is_some_and(|amount| *amount > 0))
}

pub fn site_holds(sim: &Simulation, surfaces: &[Key]) -> BTreeMap<Id, SiteHold> {
    let state = sim.state();
    let mut out: BTreeMap<Id, SiteHold> = BTreeMap::new();
    for (id, site) in &state.sites {
        let land: u64 = surfaces.iter().map(|key| site.accounts.get(key).copied().unwrap_or(0)).sum();
        if land > 0 { out.entry(*id).or_default().land = land; }
    }
    for group in state.population.groups.values().filter(|g| g.entity.alive && carries_held(&g.entity, surfaces)) {
        if let Some(site) = group.entity.resident_site() {
            out.entry(site).or_default().hosts += group.count;
        }
    }
    out
}

pub fn mark_strength(amount: u64, peak: u64) -> f32 {
    if amount == 0 || peak == 0 { return 0.0; }
    0.3 + 0.7 * (amount.min(peak) as f32 / peak as f32)
}

pub const TIER_KEY: &str = "Triangle: minute · square: nearby bands · dot: day";

pub fn hold_legend_words(surfaces: &[Key], kingdom: &dyn Fn(&str) -> String) -> Option<String> {
    let names: Vec<String> = surfaces.iter()
        .map(|key| format!("{} {}", crate::held::kingdom_word(&kingdom(key)), crate::held::short_key(key))).collect();
    (!names.is_empty()).then(|| format!(
        "ring: where {} lies on the ground, stronger for more; diamond: bodies carrying it", names.join(" and ")))
}

pub fn banked_words(sim: &Simulation, lineage: Option<&str>) -> Option<String> {
    let banked = readings::propagules(sim);
    let seeds: u64 = banked.iter().filter(|(key, _)| lineage.is_none_or(|l| key.as_str() == l))
        .map(|(_, tally)| tally.count).sum();
    (seeds > 0).then(|| format!("{seeds} {} banked", if seeds == 1 { "seed" } else { "seeds" }))
}

#[cfg(test)]
mod tests;
