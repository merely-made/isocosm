// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Cases 1354, 1365. Local practice and inherited weights have different
//! writers. A lineage turn checks all its practice against one predecessor
//! before consuming any of it. These helpers never append to a journal.

use super::*;
use crate::lineage::{continuity::BoundaryInput, drift::pool};

#[cfg(test)]
mod tests;

/// Include unchanged results: a stay cannot silently remove practice or
/// alter fractional carry. IDs are the cohort starts in the bound source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyReceipt {
    pub scope: DescentScope,
    pub since: Tick,
    pub source: Key,
    pub behavior: ScopedPolicy,
    pub credited: Vec<Id>,
}

fn local<'s>(sim: &'s Simulation, scope: &DescentScope) -> Result<&'s ScopedPolicy> {
    sim.state
        .lineages
        .get(&scope.lineage)
        .and_then(|line| line.registry.as_deref())
        .and_then(|r| r.local(scope.subclade.as_ref()))
        .map(|l| &l.behavior)
        .ok_or_else(|| "unknown scoped policy".into())
}

/// List inherited coordinates, independent of culture or fractional history.
fn changed(before: &LineagePolicy, after: &LineagePolicy) -> Result<BTreeSet<PolicyWeight>> {
    if before.drives.len() != after.drives.len()
        || before.hidden.len() != after.hidden.len()
        || before.out.len() != after.out.len()
        || after.out.len() != after.hidden.len()
    {
        return Err("incompatible policy shape".into());
    }
    let mut out = BTreeSet::new();
    for (i, (a, b)) in before.drives.iter().zip(&after.drives).enumerate() {
        if a != b {
            out.insert(PolicyWeight::Drive(i));
        }
    }
    if before.priority != after.priority {
        out.insert(PolicyWeight::Priority);
    }
    for (i, (unit, other)) in before.hidden.iter().zip(&after.hidden).enumerate() {
        for (j, (a, b)) in unit.iter().zip(other).enumerate() {
            if a != b {
                out.insert(PolicyWeight::Hidden(i, j));
            }
        }
    }
    for (i, (a, b)) in before.out.iter().zip(&after.out).enumerate() {
        if a != b {
            out.insert(PolicyWeight::Out(i));
        }
    }
    Ok(out)
}

fn result(sim: &Simulation, input: &BoundaryInput) -> Result<PolicyReceipt> {
    let mut behavior = local(sim, &input.scope)?.clone();
    let mut credited = Vec::new();
    if sim.genesis().rules.directing().drift
        && let Some(had) = &behavior.policy
    {
        let (next, members) = pool::scoped(sim, input, had)?;
        behavior.specialized.extend(changed(had, &next)?);
        behavior.policy = Some(next);
        credited = members;
    }
    Ok(PolicyReceipt {
        scope: input.scope.clone(),
        since: input.since,
        source: input.source.clone(),
        behavior,
        credited,
    })
}

/// Preview practice without changing a member or awarding credit.
/// # Errors
/// Refuses stale, foreign or altered evidence, or exhausted credit counters.
pub fn preview(sim: &Simulation, input: &BoundaryInput) -> Result<PolicyReceipt> {
    if &BoundaryInput::read(sim, input.scope.clone(), input.since)? != input {
        return Err("stale scoped policy input".into());
    }
    result(sim, input)
}

/// Operates only on the private candidate of a lineage turn. The caller owns
/// turn coverage and revision advancement. No writes until every row checks.
pub(crate) fn admit(sim: &mut Simulation, receipts: &[PolicyReceipt]) -> Result<bool> {
    let mut consumed = Vec::new();
    let mut moved = false;
    let mut previous: Option<&PolicyReceipt> = None;
    for receipt in receipts {
        if previous.is_some_and(|p| {
            p.scope.lineage != receipt.scope.lineage
                || p.since != receipt.since
                || p.scope >= receipt.scope
        }) {
            return Err("scoped practice must be in unique order for one turn".into());
        }
        previous = Some(receipt);
        let input = BoundaryInput::read(sim, receipt.scope.clone(), receipt.since)?;
        if &result(sim, &input)? != receipt {
            return Err("scoped practice does not match current learning".into());
        }
        moved |= local(sim, &receipt.scope)? != &receipt.behavior;
        for &id in &receipt.credited {
            let body = &sim.state.population.groups[&id].entity;
            let mut kept = sim.learned_of(body).ok_or("missing credited practice")?;
            kept.fresh_weights.clear();
            kept.fresh_acts.clear();
            consumed.push((id, (!kept.is_empty()).then_some(kept)));
        }
    }
    if !moved {
        return Ok(false);
    }
    for receipt in receipts {
        let line = sim.state.lineages.get_mut(&receipt.scope.lineage).unwrap();
        let registry = line.registry.as_mut().unwrap();
        let entry = registry.local_mut(receipt.scope.subclade.as_ref()).unwrap();
        entry.behavior.clone_from(&receipt.behavior);
    }
    for (id, learned) in consumed {
        sim.state
            .population
            .groups
            .get_mut(&id)
            .unwrap()
            .entity_mut()
            .learned = learned;
    }
    Ok(true)
}

fn deliberate(before: &LineagePolicy, after: &LineagePolicy) -> Result<BTreeSet<PolicyWeight>> {
    if before.acts != after.acts
        || before.absorption != after.absorption
        || before.residue != after.residue
    {
        return Err("an inherited edit cannot replace practice or credit".into());
    }
    changed(before, after)
}

/// An authored edit changes only its changed inherited coordinates. A
/// difference in a local value is neither necessary nor sufficient for a lock.
pub(crate) fn shared_edit(
    sim: &mut Simulation,
    lineage: &str,
    after: &LineagePolicy,
) -> Result<bool> {
    let needs = crate::meaning::needs(&sim.genesis.rules).len();
    if after.drives.len() != needs || after.hidden.len() != after.out.len() {
        return Err("a policy's shape does not fit the world's needs".into());
    }
    let line = sim
        .state
        .lineages
        .get_mut(lineage)
        .ok_or("unknown lineage")?;
    let registry = line.registry.as_mut().ok_or("inactive subclade registry")?;
    if let Some(before) = &line.policy {
        let edits = deliberate(before, after)?;
        if edits.is_empty() {
            return Ok(false);
        }
        for entry in &registry.locals {
            let current = entry
                .behavior
                .policy
                .as_ref()
                .ok_or("missing inherited policy")?;
            changed(current, after)?;
        }
        for entry in &mut registry.locals {
            let behavior = &mut entry.behavior;
            let current = behavior.policy.as_mut().unwrap();
            for key in edits.difference(&behavior.specialized) {
                match *key {
                    PolicyWeight::Drive(i) => current.drives[i] = after.drives[i],
                    PolicyWeight::Priority => current.priority = after.priority,
                    PolicyWeight::Hidden(i, j) => current.hidden[i][j] = after.hidden[i][j],
                    PolicyWeight::Out(i) => current.out[i] = after.out[i],
                }
            }
        }
    } else {
        if !after.acts.is_empty()
            || after.absorption.is_some()
            || !after.residue.is_empty()
            || registry
                .locals
                .iter()
                .any(|l| l.behavior != ScopedPolicy::default())
        {
            return Err("a first policy cannot overwrite or import practice".into());
        }
        for entry in &mut registry.locals {
            entry.behavior.policy = Some(after.clone());
        }
        let seed = sim.genesis.dynamics_seed();
        for (&id, group) in &mut sim.state.population.groups {
            if group.entity.alive && group.entity.lineage == lineage && group.entity.drawn.is_none()
            {
                group.entity_mut().drawn = Some(crate::draw(seed, "policy:expression", &[id]));
            }
        }
    }
    line.policy = Some(after.clone());
    Ok(true)
}

/// Specialization survives a later return to the authored value.
pub(crate) fn local_edit(
    sim: &mut Simulation,
    scope: &DescentScope,
    after: &LineagePolicy,
) -> Result<bool> {
    let behavior = &mut sim
        .state
        .lineages
        .get_mut(&scope.lineage)
        .and_then(|l| l.registry.as_mut())
        .and_then(|r| r.local_mut(scope.subclade.as_ref()))
        .ok_or("unknown scoped policy")?
        .behavior;
    let before = behavior
        .policy
        .as_ref()
        .ok_or("no inherited policy to specialize")?;
    let edits = deliberate(before, after)?;
    if edits.is_empty() {
        return Ok(false);
    }
    behavior.specialized.extend(edits);
    behavior.policy = Some(after.clone());
    Ok(true)
}

/// Preserve member identity until the turn binds the selected candidate.
/// Only this scope competes for distinct draws and the candidate limit.
pub fn scoped_candidates(session: &Session, scope: &DescentScope) -> Vec<(Id, LineagePolicy)> {
    let Some(policy) = local(&session.sim, scope)
        .ok()
        .and_then(|b| b.policy.as_ref())
    else {
        return Vec::new();
    };
    candidates_for(session, &scope.lineage, Some(scope), policy)
}

/// One local mind without conflating an unassigned scope and a lineage total.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedReading {
    pub scope: DescentScope,
    pub tally: Tally,
    pub behavior: ScopedPolicy,
}

/// Read and drain only scoped decision counts. The lineage-wide reader
/// remains available independently.
pub fn scoped_readout(session: &mut Session) -> Vec<ScopedReading> {
    let tallies = std::mem::take(&mut session.sim.chosen.scoped_tally);
    let mut readings = Vec::new();
    for (lineage, line) in &session.sim.state().lineages {
        if let Some(registry) = line.registry.as_deref() {
            for local in &registry.locals {
                if local.behavior.policy.is_none() {
                    continue;
                }
                let scope = DescentScope {
                    lineage: lineage.clone(),
                    subclade: local.subclade.clone(),
                };
                readings.push(ScopedReading {
                    tally: tallies.get(&scope).copied().unwrap_or_default(),
                    scope,
                    behavior: local.behavior.clone(),
                });
            }
        }
    }
    readings
}
