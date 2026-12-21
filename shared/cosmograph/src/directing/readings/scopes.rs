use crate::{rules::*, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
    Patch(Id),
    Footprint(BTreeSet<Id>),
    World,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeReading {
    pub sites: BTreeSet<Id>,
    pub living: BTreeMap<Key, u64>,
    pub levels: BTreeMap<Key, u64>,
    pub biomass: BTreeMap<Key, u128>,
    pub arriving: BTreeMap<Key, u64>,
}

impl ScopeReading {
    pub fn holds(&self, lineage: &str) -> bool {
        self.living.get(lineage).is_some_and(|&n| n > 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Absence {
    Present,
    Patch,
    Regional,
    Global,
}

pub fn sites(sim: &Simulation, scope: &Scope) -> crate::Result<BTreeSet<Id>> {
    let all = &sim.state().sites;
    let named: BTreeSet<Id> = match scope {
        Scope::Patch(site) => BTreeSet::from([*site]),
        Scope::Footprint(sites) => sites.clone(),
        Scope::World => return Ok(all.keys().copied().collect()),
    };
    if named.is_empty() {
        return Err("a scope names at least one site".into());
    }
    match named.iter().find(|s| !all.contains_key(s)) {
        Some(s) => Err(format!("scope names absent site {s}")),
        None => Ok(named),
    }
}

fn levels(sim: &Simulation) -> BTreeSet<Key> {
    let slots = sim.genesis().rules.directing().slots;
    crate::directing::found::LEVELS.iter().map(|l| l.to_string()).chain(slots.into_keys()).collect()
}

pub fn reading(sim: &Simulation, scope: &Scope) -> crate::Result<ScopeReading> {
    let sites = sites(sim, scope)?;
    let levels = levels(sim);
    let mut r = ScopeReading {
        levels: levels.iter().map(|k| (k.clone(), 0)).collect(),
        biomass: levels.iter().map(|k| (k.clone(), 0)).collect(),
        ..Default::default()
    };
    for g in sim.state().population.groups.values() {
        let e = &g.entity;
        if !e.alive || e.method == Method::Inert || sim.genesis().rules.dormant(e) {
            continue;
        }
        if let Some(site) = e.resident_site() {
            if !sites.contains(&site) {
                continue;
            }
            *r.living.entry(e.lineage.clone()).or_default() += g.count;
            for (level, n) in r.levels.iter_mut() {
                if e.traits.contains(level) {
                    *n += g.count;
                }
            }
        } else if e.journey.is_some_and(|j| sites.contains(&j.to)) {
            *r.arriving.entry(e.lineage.clone()).or_default() += g.count;
        }
    }
    for (site, by) in super::regions::site_mass(sim, levels.iter()) {
        if sites.contains(&site) {
            for (level, mass) in by {
                *r.biomass.entry(level).or_default() += mass;
            }
        }
    }
    r.sites = sites;
    Ok(r)
}

pub fn absence(sim: &Simulation, lineage: &str, patch: Id, footprint: &BTreeSet<Id>) -> crate::Result<Absence> {
    if !footprint.contains(&patch) {
        return Err("a footprint holds its patch".into());
    }
    let holds = |scope| reading(sim, &scope).map(|r| r.holds(lineage));
    Ok(if holds(Scope::Patch(patch))? {
        Absence::Present
    } else if holds(Scope::Footprint(footprint.clone()))? {
        Absence::Patch
    } else if holds(Scope::World)? {
        Absence::Regional
    } else {
        Absence::Global
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Means {
    Walk { process: Key, to: Id, travel: Tick },
    Scatter { process: Key, medium: Key, strength: i64 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub site: Id,
    pub members: u64,
    pub hops: Option<u32>,
    pub means: Vec<Means>,
}

impl Source {
    pub fn available(&self) -> bool {
        self.hops.is_some() && !self.means.is_empty()
    }
}

pub(in crate::directing) fn hops_to(sim: &Simulation, target: Id) -> BTreeMap<Id, u32> {
    let mut back: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for (&id, site) in &sim.state().sites {
        for r in &site.routes {
            back.entry(r.to).or_default().push(id);
        }
    }
    let mut hops = BTreeMap::from([(target, 0)]);
    let mut queue = VecDeque::from([target]);
    while let Some(at) = queue.pop_front() {
        for &from in back.get(&at).into_iter().flatten() {
            if !hops.contains_key(&from) {
                hops.insert(from, hops[&at] + 1);
                queue.push_back(from);
            }
        }
    }
    hops
}

pub fn route_steps(sim: &Simulation, site: Id) -> BTreeMap<Id, u32> {
    let mut near: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for (&id, s) in &sim.state().sites {
        for r in &s.routes {
            near.entry(id).or_default().push(r.to);
            near.entry(r.to).or_default().push(id);
        }
    }
    let mut steps = BTreeMap::from([(site, 0)]);
    let mut queue = VecDeque::from([site]);
    while let Some(at) = queue.pop_front() {
        for &next in near.get(&at).into_iter().flatten() {
            if !steps.contains_key(&next) {
                steps.insert(next, steps[&at] + 1);
                queue.push_back(next);
            }
        }
    }
    steps
}

fn admits(p: &Process, traits: &BTreeSet<Key>, site: &Site) -> bool {
    p.requires.iter().all(|q| match q {
        Query::Trait { who: Binding::Actor, key } => traits.contains(key),
        Query::Condition { key, at_least } => site.conditions.get(key).copied().unwrap_or(0) >= *at_least,
        _ => true,
    })
}

fn effects(p: &Process) -> impl Iterator<Item = &Effect> {
    let risk = p.risk.iter().flat_map(|r| &r.effects);
    p.effects.iter().chain(risk).flat_map(|e| std::iter::once(e).chain(e.branches()))
}

fn state_rules(sim: &Simulation) -> &crate::rules::Rules {
    &sim.genesis().rules
}

pub fn sources(sim: &Simulation, lineage: &str, target: Id) -> crate::Result<Vec<Source>> {
    let state = sim.state();
    if !state.sites.contains_key(&target) {
        return Err(format!("source target {target} is absent"));
    }
    let hops = hops_to(sim, target);
    let mut members: BTreeMap<Id, (u64, BTreeSet<Key>)> = BTreeMap::new();
    for g in state.population.groups.values() {
        let e = &g.entity;
        let Some(site) = e.resident_site().filter(|&s| e.alive && !state_rules(sim).dormant(e) && e.lineage == lineage && s != target) else {
            continue;
        };
        let entry = members.entry(site).or_default();
        entry.0 += g.count;
        entry.1.extend(e.traits.iter().cloned());
    }
    let rules = &sim.genesis().rules;
    Ok(members
        .into_iter()
        .map(|(site, (count, traits))| {
            let here = &state.sites[&site];
            let next: BTreeSet<Id> = here
                .routes
                .iter()
                .filter(|r| hops.get(&r.to).is_some_and(|&h| Some(h + 1) == hops.get(&site).copied()))
                .map(|r| r.to)
                .collect();
            let mut means = Vec::new();
            for (key, p) in rules.processes.iter().filter(|(_, p)| admits(p, &traits, here)) {
                for e in effects(p) {
                    match e {
                        effect if effect.travels() => {
                            if let Some((to, via)) = effect.passage(here)
                                && next.contains(&to)
                                && let Some(route) = crate::journey::route(here, to, via)
                            {
                                means.push(Means::Walk { process: key.clone(), to, travel: route.travel });
                            }
                        }
                        Effect::Birth { scatter: Some(medium), .. } if !next.is_empty() => {
                            let strength = here.conditions.get(medium).copied().unwrap_or(0);
                            if strength > 0 {
                                means.push(Means::Scatter { process: key.clone(), medium: medium.clone(), strength });
                            }
                        }
                        _ => {}
                    }
                }
            }
            means.dedup();
            Source { site, members: count, hops: hops.get(&site).copied(), means }
        })
        .collect())
}

#[cfg(test)]
#[path = "scopes_tests.rs"]
mod tests;
