use crate::{
    Result, Session,
    development::may_lack,
    directing::policy::LineagePolicy,
    history::Command,
    rules::Development,
    schema::*,
    simulation::Simulation,
};
use std::collections::BTreeMap;

pub fn weights(sim: &Simulation, lineage: &str, since: Tick) -> BTreeMap<Id, u64> {
    let state = sim.state();
    let mut out: BTreeMap<Id, u64> = state
        .population
        .groups
        .iter()
        .filter(|(_, g)| g.entity.alive && g.entity.lineage == lineage)
        .map(|(&first, g)| {
            let newborns = super::offspring::since(g.offspring.as_ref(), since);
            (first, g.count + newborns)
        })
        .collect();
    for r in state.relations.iter().filter(|r| r.kind == "sim:child") {
        let young = state.population.get(r.object).is_some_and(|e| e.born >= since);
        if let (true, Some(w)) = (young, out.get_mut(&r.subject)) {
            *w += 1;
        }
    }
    out
}

fn mean(sum: i128, total: i128, current: i128) -> i128 {
    let (q, r) = (sum.div_euclid(total), sum.rem_euclid(total));
    match (2 * r).cmp(&total) {
        std::cmp::Ordering::Less => q,
        std::cmp::Ordering::Greater => q + 1,
        std::cmp::Ordering::Equal if current <= q => q,
        std::cmp::Ordering::Equal => q + 1,
    }
}

fn pooled(held: impl Iterator<Item = (u64, Option<i128>)>, current: i128) -> Option<i128> {
    let (sum, total) = held
        .filter_map(|(w, x)| Some((i128::from(w), x?)))
        .fold((0, 0), |(s, t), (w, x)| (s + w * x, t + w));
    (total > 0).then(|| mean(sum, total, current))
}

fn absence(sim: &Simulation, recipe: &crate::rules::Recipe, weighed: &BTreeMap<Id, u64>) -> Option<[u32; 2]> {
    let rules = &sim.genesis().rules;
    let groups = &sim.state().population.groups;
    if !groups.values().any(|g| !g.entity.absent.is_empty()) {
        return None;
    }
    let may = recipe.tagmata.iter().filter(|t| may_lack(rules, t)).count() as u128;
    let (mut drawn, mut eligible) = (0u128, 0u128);
    for (id, &w) in weighed {
        let e = &groups[id].entity;
        if e.soma.len() == recipe.tagmata.len() {
            drawn += u128::from(w) * e.absent.len() as u128;
            eligible += u128::from(w) * may;
        }
    }
    let [odds, of] = recipe.absence;
    if eligible == 0 || drawn * u128::from(of) == u128::from(odds) * eligible {
        return None;
    }
    let (mut a, mut b) = (drawn, eligible);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Some([u32::try_from(drawn / a).ok()?, u32::try_from(eligible / a).ok()?])
}

pub fn development(sim: &Simulation, lineage: &str, since: Tick) -> Option<Development> {
    let had = sim.state().lineages.get(lineage)?.development.as_ref()?;
    let weighed = weights(sim, lineage, since);
    let groups = &sim.state().population.groups;
    let mut moved = had.clone();
    for (i, t) in moved.recipe.tagmata.iter_mut().enumerate() {
        if had.grammar.as_ref().is_some_and(|g| g.partition(i).is_some()) { continue; }
        let held = weighed.iter().map(|(id, &w)| {
            (w, groups[id].entity.soma.get(i).map(|&s| i128::from(s)))
        });
        if let Some(m) = pooled(held, i128::from(t.segments)) {
            t.segments = m.clamp(1, 255) as u8;
        }
    }
    if let Some(odds) = absence(sim, &moved.recipe, &weighed) {
        moved.recipe.absence = odds;
    }
    if sim.genesis.rules.inherited_variation != 0
        && let Some(grammar) = &mut moved.grammar
    {
        let repeats = grammar.rules.iter().all(|rule| matches!(rule, crate::rules::Rule::Repeat { .. }));
        if repeats {
            *grammar = crate::inherit::grammar(&moved.recipe);
        } else {
            moved.recipe.tagmata.clone_from(&had.recipe.tagmata);
        }
    }
    (moved != *had && sim.revisable(lineage, &moved).is_ok()).then_some(moved)
}

pub(crate) mod pool;
pub use pool::policy;

pub fn commands(sim: &Simulation, lineage: &str, since: Tick) -> Vec<Command> {
    if !sim.genesis().rules.directing().drift
        || sim.state().lineages.get(lineage).is_some_and(|l| l.registry.is_some())
    {
        return vec![];
    }
    let lineage_key = || lineage.to_string();
    let revise = development(sim, lineage, since)
        .map(|development| Command::Revise { lineage: lineage_key(), development });
    let adopt = policy(sim, lineage, since)
        .map(|policy| Command::Policy { lineage: lineage_key(), policy });
    revise.into_iter().chain(adopt).collect()
}

pub fn commit(session: &mut Session, lineage: &str, since: Tick) -> Result<bool> {
    if session.sim.genesis().rules.directing().drift
        && session.sim.state().lineages.get(lineage).is_some_and(|l| l.registry.is_some())
    {
        return Err("scoped drift requires one atomic lineage turn".into());
    }
    let sent = commands(&session.sim, lineage, since);
    for command in &sent {
        session.command(command.clone())?;
    }
    Ok(!sent.is_empty())
}
