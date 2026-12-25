use crate::{Result, Simulation, rules::Development, schema::*, simulation::State};
use serde::Serialize;

#[cfg(test)]
mod tests;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MemberRow {
    pub first: Id,
    pub count: u64,
    pub offspring: u64,
    pub ancestry: Option<Ancestry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryInput {
    pub tick: Tick,
    pub since: Tick,
    pub source: Key,
    pub scope: DescentScope,
    pub members: Vec<MemberRow>,
}

impl BoundaryInput {
    pub fn read(sim: &Simulation, scope: DescentScope, since: Tick) -> Result<Self> {
        let tick = sim.state().tick;
        if since > tick {
            return Err("a lineage interval cannot start in the future".into());
        }
        let line = sim
            .state()
            .lineages
            .get(&scope.lineage)
            .ok_or("unknown lineage")?;
        let local = line
            .registry
            .as_ref()
            .and_then(|r| r.local(scope.subclade.as_ref()))
            .ok_or("unknown or inactive descent scope")?;
        let mut members = Vec::new();
        for (first, weight) in super::drift::weights(sim, &scope.lineage, since) {
            let group = &sim.state().population.groups[&first];
            if group.entity.branch() == scope.subclade.as_ref() {
                members.push(MemberRow {
                    first,
                    count: group.count,
                    offspring: weight - group.count,
                    ancestry: group.entity.ancestry.clone(),
                });
            }
        }
        let source = crate::digest(&(
            sim.state_hash(),
            tick,
            since,
            &scope,
            line.revision,
            local,
            &members,
        ));
        Ok(Self {
            tick,
            since,
            source,
            scope,
            members,
        })
    }

    pub fn weights(&self) -> impl Iterator<Item = (Id, u64)> + '_ {
        self.members
            .iter()
            .map(|m| (m.first, m.count + m.offspring))
    }
}

pub(crate) fn initialize(state: &mut State, rules: &Continuity) -> Result<()> {
    seed(
        &mut state.population,
        &mut state.lineages,
        state.tick,
        rules,
    )
}

pub(crate) fn seed(
    population: &mut crate::population::Population,
    lineages: &mut BTreeMap<Key, Lineage>,
    tick: Tick,
    rules: &Continuity,
) -> Result<()> {
    if !rules.development {
        return Ok(());
    }
    let founder = BirthEvent { tick, order: 0 };
    let mut scopes: BTreeMap<Key, BTreeMap<Option<Subclade>, Isolation>> = BTreeMap::new();
    for group in population.groups.values_mut() {
        if !group.entity.alive
            || group.entity.method == Method::Inert
            || group.entity.place == crate::directing::PLACELESS
        {
            continue;
        }
        let e = Arc::make_mut(&mut group.entity);
        let isolation = scopes
            .entry(e.lineage.clone())
            .or_default()
            .entry(e.branch().cloned())
            .or_default();
        if rules.isolation_depth.is_some() {
            let home = e.place;
            e.ancestry = Some(Ancestry {
                home,
                births: vec![],
            });
            isolation.established.insert(home, founder);
        }
    }
    for (key, line) in lineages {
        let mut branch = scopes.remove(key).unwrap_or_default();
        branch.entry(None).or_default();
        let locals = branch
            .into_iter()
            .map(|(subclade, isolation)| Local {
                subclade,
                parent: None,
                founded: founder,
                revision: line.revision,
                overrides: Vec::new(),
                behavior: ScopedPolicy {
                    policy: line.policy.clone(),
                    specialized: BTreeSet::new(),
                },
                isolation,
            })
            .collect();
        line.registry = Some(Box::new(SubcladeRegistry { locals }));
    }
    if !scopes.is_empty() {
        return Err("founding a subclade requires a known lineage".into());
    }
    Ok(())
}

pub(crate) fn descend(
    line: &mut Lineage,
    parent: &Ancestry,
    site: Option<Id>,
    child: &mut Entity,
    at: BirthEvent,
    depth: u16,
) {
    let local = line
        .registry
        .as_mut()
        .and_then(|r| r.local_mut(child.branch()))
        .expect("the accepted parent belongs to a registered scope");
    child.ancestry = Some(super::branch::isolation::record(
        &mut local.isolation,
        parent,
        site,
        at,
        depth,
    ));
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveDevelopment {
    pub scope: DescentScope,
    pub source: Key,
    pub overrides: Vec<Override>,
    pub stage: Vec<u16>,
    pub digest: Key,
    pub development: Development,
    pub form: Option<super::form::FormGenome>,
    pub traits: BTreeSet<Key>,
}

impl EffectiveDevelopment {
    pub fn read(line: &Lineage, e: &Entity) -> Result<Self> {
        let scope = e.scope();
        let d = line
            .development
            .as_ref()
            .ok_or("lineage has no development")?;
        let local = match &line.registry {
            None => None,
            Some(registry) => Some(registry.local(e.branch()).ok_or("unknown subclade")?),
        };
        let overrides = local.map(|l| l.overrides.clone()).unwrap_or_default();
        if !overrides.is_empty() {
            return Err("cannot ignore unresolved subclade parameters".into());
        }
        let stage = e.switched.clone();
        let source = crate::digest(&(&scope, line.revision, local.map(|l| l.revision), &overrides));
        let digest = crate::digest(&(d, &stage, &line.form, &line.traits, &overrides));
        Ok(Self {
            scope,
            source,
            overrides,
            stage,
            digest,
            development: d.clone(),
            form: line.form.clone(),
            traits: line.traits.clone(),
        })
    }
}
