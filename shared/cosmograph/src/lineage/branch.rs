use crate::{
    Result, Simulation,
    schema::{Entity, Id, Key, Lineage, Method, Provenance, Tick, Varied},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

pub mod isolation;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    pub origin: Key,
    pub key: Key,
}

impl Entity {
    pub fn branch(&self) -> Option<&Branch> {
        match &self.provenance {
            Provenance::Branched { branch, .. } => Some(branch),
            _ => None,
        }
    }

    pub(crate) fn inherit_birth(&mut self) {
        self.work = None;
        let born = self.lineage.clone();
        self.provenance = match &self.provenance {
            Provenance::Branched { branch, .. } => Provenance::Branched {
                born,
                branch: Arc::clone(branch),
            },
            _ => Provenance::Born(born),
        };
    }
}

fn in_line(lines: &BTreeMap<Key, Lineage>, child: &str, parent: &str) -> bool {
    child == parent || super::tree::descends_from(lines, child, parent)
}

pub(crate) fn validate(entity: &Entity, lines: &BTreeMap<Key, Lineage>) -> Result<()> {
    if let Provenance::Branched { born, branch } = &entity.provenance {
        crate::validation::key(&branch.key)?;
        if entity.method == Method::Inert
            || !in_line(lines, &entity.lineage, born)
            || !in_line(lines, born, &branch.origin)
        {
            return Err("ecological branch does not belong to the body's descent".into());
        }
    }
    Ok(())
}

impl Genesis {
    pub fn found_branch(&mut self, member: Id, key: Key) -> Result<()> {
        crate::validation::key(&key)?;
        let e = self.population.get(member).ok_or("unknown branch founder")?;
        let Provenance::Born(born) = &e.provenance else {
            return Err("branch founding requires an unassigned born member".into());
        };
        if !e.alive || e.method == Method::Inert || born != &e.lineage || !self.lineages.contains_key(born) {
            return Err("a living founder must belong to its birth lineage".into());
        }
        let provenance = Provenance::Branched {
            born: born.clone(),
            branch: Arc::new(Branch { origin: born.clone(), key }),
        };
        self.population.lift(member)?.provenance = provenance;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Variant {
    pub segments: Vec<u8>,
    pub absent: Vec<(u8, u8)>,
    pub varied: Vec<Varied>,
    pub drawn: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Evidence {
    pub living: u64,
    pub offspring: u64,
    pub residents: BTreeMap<Id, u64>,
}

pub fn selection(sim: &Simulation, lineage: &str, since: Tick) -> BTreeMap<Branch, BTreeMap<Variant, Evidence>> {
    let mut by_branch = BTreeMap::<Branch, BTreeMap<Variant, Evidence>>::new();
    for (id, weight) in super::drift::weights(sim, lineage, since) {
        let group = &sim.state().population.groups[&id];
        let e = &group.entity;
        let Some(branch) = e.branch() else { continue };
        let variant = Variant {
            segments: e.soma.clone(),
            absent: e.absent.clone(),
            varied: e.varied.clone(),
            drawn: e.drawn,
        };
        let evidence = by_branch.entry(branch.clone()).or_default().entry(variant).or_default();
        evidence.living += group.count;
        evidence.offspring += weight - group.count;
        if let Some(site) = e.resident_site() {
            *evidence.residents.entry(site).or_default() += group.count;
        }
    }
    by_branch
}

#[cfg(test)]
mod tests;
