use super::scopes::{Means, route_steps, sources};
use crate::{Result, schema::*, simulation::Simulation};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartAt {
    pub site: Id,
    pub critter: Id,
    pub journey: bool,
}

pub fn starts(sim: &Simulation, lineage: &str) -> Vec<StartAt> {
    let mut range: BTreeMap<Id, Vec<(Id, bool)>> = BTreeMap::new();
    for (&first, g) in &sim.state().population.groups {
        let e = &g.entity;
        if e.alive && e.lineage == lineage && !sim.genesis().rules.dormant(e)
            && let Some(site) = e.resident_site()
        {
            range.entry(site).or_default().push((first, e.method == Method::Deliberative));
        }
    }
    let mut out: Vec<StartAt> = range
        .iter()
        .filter_map(|(&site, members)| {
            let (critter, _) = members.iter().find(|(_, playable)| *playable)?;
            Some(StartAt { site, critter: *critter, journey: false })
        })
        .collect();
    let fringe: BTreeSet<Id> = range
        .keys()
        .flat_map(|&s| route_steps(sim, s).into_iter().filter(|(_, n)| *n == 1).map(|(site, _)| site))
        .filter(|site| !range.contains_key(site))
        .collect();
    for site in fringe {
        let walkers = sources(sim, lineage, site).unwrap_or_default();
        let critter = walkers
            .iter()
            .filter(|from| from.hops == Some(1) && from.means.iter().any(|m| matches!(m, Means::Walk { .. })))
            .find_map(|from| range[&from.site].iter().find(|(_, playable)| *playable).map(|(id, _)| *id));
        if let Some(critter) = critter {
            out.push(StartAt { site, critter, journey: true });
        }
    }
    out
}

pub fn start_at(sim: &Simulation, lineage: &str, site: Id) -> Result<StartAt> {
    if let Some(found) = starts(sim, lineage).into_iter().find(|s| s.site == site) {
        return Ok(found);
    }
    let living = sim
        .state()
        .population
        .groups
        .values()
        .map(|g| &g.entity)
        .filter(|e| e.alive && e.lineage == lineage && !sim.genesis().rules.dormant(e))
        .collect::<Vec<_>>();
    if living.is_empty() {
        return Err(format!("{lineage} has no living member to start {site} with"));
    }
    if living.iter().any(|e| e.resident_site() == Some(site)) {
        return Err(format!("{lineage} has members at site {site} but none is playable"));
    }
    let near = route_steps(sim, site);
    let reaches = living.iter().any(|e| e.resident_site().is_some_and(|s| near.get(&s) == Some(&1)));
    if reaches {
        return Err(format!("{lineage} has no playable member that can walk to site {site}"));
    }
    Err(format!("site {site} is outside the range of {lineage} and its fringe"))
}
