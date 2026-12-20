use super::Rates;
use crate::{
    Founding, Result,
    mosaic::ports::admission::{Eaten, Source},
    process::{IntakePort, Tolerance},
    rules::{FeedingSources, Rules},
    schema::{Entity, Tick},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Flesh {
    Fresh,
    Aged,
    Toxic,
}

fn yes() -> bool {
    true
}

fn is_yes(b: &bool) -> bool {
    *b
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spoilage {
    pub aged_after: Tick,
    pub toxic_after: Tick,
    pub harm: u32,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub decomposer_flesh_toxic: bool,
}

impl Default for Spoilage {
    fn default() -> Self {
        Self { aged_after: 30, toxic_after: 100, harm: 2, decomposer_flesh_toxic: true }
    }
}

impl Spoilage {
    #[must_use]
    pub fn class(&self, died: Option<Tick>, now: Tick) -> Flesh {
        let Some(age) = died.map(|d| now.saturating_sub(d)) else { return Flesh::Fresh };
        match age {
            a if a >= self.toxic_after => Flesh::Toxic,
            a if a >= self.aged_after => Flesh::Aged,
            _ => Flesh::Fresh,
        }
    }

    #[must_use]
    pub fn of(&self, e: &Entity, now: Tick) -> Flesh {
        if e.alive { Flesh::Fresh } else { self.class(e.died, now) }
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if self.aged_after == 0 {
            return Err("spoilage's aged_after must be above nought ticks".into());
        }
        if self.toxic_after <= self.aged_after {
            return Err("spoilage's toxic_after must be later than its aged_after".into());
        }
        if self.harm == 0 {
            return Err("spoilage's harm must be at least one cell".into());
        }
        Ok(())
    }

    #[must_use]
    pub fn founded(&self, port: IntakePort) -> IntakePort {
        use crate::process::NisKind::Consumer;
        let mut port = port;
        if port.admits_deadstock() {
            port = port
                .tolerating(Tolerance::AgedFlesh)
                .tolerating(Tolerance::ToxicFlesh)
                .tolerating(Tolerance::DecomposerFlesh);
        }
        if port.admits_live(Consumer) {
            port = port.tolerating(Tolerance::AgedFlesh);
        }
        port
    }
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(rule) = founding.spoilage else { return Ok(()) };
    if !founding.ecology {
        return Err("spoilage is built for an ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("spoilage layers on the stock and A1 rates, not world time".into());
    }
    rule.validate()?;
    g.rules.spoilage = Some(rule);
    for template in g.rules.kinds.values_mut() {
        template.port = template.port.map(|port| rule.founded(port));
    }
    for group in g.population.groups.values_mut() {
        let e = group.entity_mut();
        let ports: Vec<_> = e.parts.iter().filter_map(|(id, p)| p.port.map(|port| (*id, port))).collect();
        for (id, port) in ports {
            if let Some(part) = e.part_mut(&id) {
                part.port = Some(rule.founded(port));
            }
        }
    }
    refeed(g)
}

pub(crate) fn refeed(g: &mut Genesis) -> Result<()> {
    let ids: Vec<_> = g
        .rules
        .processes
        .iter()
        .filter(|(id, p)| {
            id.starts_with("ecology:feed-")
                && p.target.is_some()
                && p.port_feeding.as_ref().is_some_and(|f| f.meal.is_none() && matches!(f.sources, FeedingSources::Only(_)))
        })
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        let lineage = id.trim_start_matches("ecology:feed-").split('-').next().map(|i| format!("lineage:{i}"));
        let process = g.rules.processes[&id].clone();
        let feeding = process.port_feeding.as_ref().ok_or("a feed has no port")?;
        let port = g
            .population
            .groups
            .values()
            .filter(|c| Some(&c.entity.lineage) == lineage.as_ref())
            .find_map(|c| feeding.part(&c.entity).ok().and_then(|(_, part)| part.port));
        let Some(port) = port else { continue };
        let (sources, alive) = admitted(&g.rules, &g.lineages, port)?;
        let p = g.rules.processes.get_mut(&id).ok_or("a feed vanished")?;
        if let Some(f) = &mut p.port_feeding {
            f.sources = FeedingSources::Only(sources);
        }
        if let Some(target) = &mut p.target {
            target.alive = alive;
        }
    }
    Ok(())
}

fn admitted(
    rules: &Rules,
    lineages: &std::collections::BTreeMap<String, crate::schema::Lineage>,
    port: IntakePort,
) -> Result<(BTreeSet<String>, Option<bool>)> {
    let (mut sources, mut seen) = (BTreeSet::new(), [false; 2]);
    for account in rules.accounts.keys() {
        if !matches!(rules.accounts[account], crate::rules::AccountKind::Matter { .. }) {
            continue;
        }
        for (slot, living) in [true, false].into_iter().enumerate() {
            let source = Source::of(account, Eaten::any(living), rules, lineages)?;
            if source.admitted_by(port).is_ok() {
                sources.insert(source.lineage().to_owned());
                seen[slot] = true;
            }
        }
    }
    Ok((sources, match seen {
        [true, true] => None,
        [false, true] => Some(false),
        _ => Some(true),
    }))
}
