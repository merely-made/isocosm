use crate::{
    Founding, Result,
    ecology::Rates,
    rules::{FeedingSources, Rules},
    schema::Key,
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod lower;
pub use lower::{Lowering, lowering, lowering_for, lowering_in, lowering_with, lowering_all, lowering_full, needs_categories, needs_detritus, needs_guard, needs_mutualism, needs_nutrients, runs_through, tissue};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repertoire {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub founders: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kingdom_draw: Option<crate::generate::KingdomDraw>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub world_bodies: BTreeMap<String,crate::generate::WorldBody>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lineage_edits: BTreeMap<String,crate::bodied::BodyMap>,
    #[serde(skip)]
    pub bodied_kingdoms: Vec<crate::generate::FoundingForm>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub only: BTreeSet<Key>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub across_kingdoms: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub part: Key,
    pub kingdom: Key,
    pub function: Key,
    pub mouth: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<Key>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_of: Option<Key>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lowered {
    pub across_kingdoms: bool,
    pub kinds: BTreeMap<Key, Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<crate::process::Good>,
}

impl Lowered {
    #[must_use]
    pub fn reaches(&self, kingdom: &str, kind: &str) -> bool {
        self.kinds.get(kind).is_some_and(|e| self.across_kingdoms || e.kingdom == kingdom)
    }

    pub(crate) fn validate(&self, rules: &Rules) -> Result<()> {
        for (kind, e) in &self.kinds {
            let t = rules.kinds.get(kind).ok_or_else(|| format!("repertoire kind {kind} is not declared"))?;
            if t.port.is_none() {
                return Err(format!("repertoire kind {kind} ({}) has no port", e.part));
            }
        }
        Ok(())
    }
}

#[must_use]
pub fn kind_key(part: &str) -> Key {
    format!("kind:catalog-{}", part.trim_start_matches("part:"))
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    if g.rules.repertoire.is_none() {
        g.rules.repertoire = declare(founding, &mut g.rules.kinds)?;
    }
    if g.rules.repertoire.is_some() {
        widen(&mut g.rules);
    }
    Ok(())
}

pub(crate) fn declare(
    founding: &Founding,
    templates: &mut BTreeMap<Key, crate::rules::Template>,
) -> Result<Option<Lowered>> {
    let Some(rule) = &founding.repertoire else { return Ok(None) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("repertoire is built for the bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("repertoire layers on the stock and A1 rates, not world time".into());
    }
    let catalog = crate::catalog::catalog();
    let (cats, guard, mutual) = (founding.categories.is_some(), founding.guard.is_some(), founding.mutualism.is_some());
    let rules = (founding.detritus.is_some(), founding.nutrients.is_some());
    let senses = founding.bodies.as_ref().is_some_and(|b| b.sensing);
    let lower = |part: &crate::catalog::Part| {
        lowering_full(part, cats, guard, mutual, rules).or_else(|why| match senses && runs_through(part, "rule:senses") {
            true => tissue(part, why),
            false => Err(why),
        })
    };
    for key in &rule.only {
        let part = catalog.part_by_key(key).ok_or_else(|| format!("repertoire names {key}, which the catalog lacks"))?;
        if let Err(why) = lower(part) {
            return Err(format!("repertoire cannot lower {key}: {why}"));
        }
    }
    let goods = if mutual { catalog.goods() } else { &[] };
    let mut kinds: BTreeMap<Key, Entry> = BTreeMap::new();
    for part in catalog.parts().iter().filter(|p| rule.only.is_empty() || rule.only.contains(&p.key)) {
        let Ok(Lowering { mut template, mut root }) = lower(part) else { continue };
        for organ in std::iter::once(&mut template).chain(root.as_mut()) {
            if let Some(port) = &mut organ.port {
                *port = lower::trading(*port, part, goods);
            }
        }
        let key = kind_key(&part.key);
        let function = lower::function_of(&template).ok_or("a lowered kind has no function")?;
        let root_key = root.as_ref().map(|_| format!("{key}-root"));
        let entry = Entry {
            part: part.key.clone(),
            kingdom: part.kingdom.clone(),
            function,
            mouth: lower::is_mouth(&template),
            root: root_key.clone(),
            root_of: None,
        };
        let mut declare = |k: &Key, t| match templates.insert(k.clone(), t) {
            Some(_) => Err(format!("repertoire kind {k} is already declared")),
            None => Ok(()),
        };
        declare(&key, template)?;
        if let (Some(t), Some(k)) = (root, root_key) {
            declare(&k, t)?;
            kinds.insert(k, Entry { root: None, root_of: Some(key.clone()), ..entry.clone() });
        }
        kinds.insert(key, entry);
    }
    let goods = goods.iter().map(|g| crate::process::Good { key: g.key.clone(), carried: g.carried }).collect();
    Ok(Some(Lowered { across_kingdoms: rule.across_kingdoms, kinds, goods }))
}

fn widen(rules: &mut Rules) {
    for p in rules.processes.iter_mut().filter(|(id, _)| id.starts_with("ecology:feed-")).map(|(_, p)| p) {
        let Some(f) = p.port_feeding.as_mut().filter(|f| f.meal.is_none() && matches!(f.sources, FeedingSources::Only(_))) else {
            continue;
        };
        f.sources = FeedingSources::All;
        if let Some(target) = &mut p.target {
            target.alive = None;
        }
    }
}

#[cfg(test)]
mod tests;
