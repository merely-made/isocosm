mod average;
mod harm;
mod hunt;
mod kin;
mod journeys;
#[cfg(test)]
mod journey_tests;
#[cfg(test)]
mod journey_life_tests;
mod round;
mod spreads;
pub(crate) use spreads::directing;
#[cfg(test)]
mod tests;

use super::{
    Mind, ProbeWorld,
    aggregate::{self, normalize},
    draws::Stream,
};
use crate::{
    Result,
    meaning::mass,
    rules::{Causation, Process},
    schema::*,
    simulation::Work,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variant {
    Histogram,
    Averaged,
    Approximate,
    Unweighted,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Who {
    Bin,
    Kin(Id),
}

pub struct Crowd<'w> {
    world: &'w ProbeWorld,
    mind: Option<&'w Mind>,
    dynamics: u64,
    variant: Variant,
    reversed: bool,
    matter: u128,
    pub tick: Tick,
    pub sites: BTreeMap<Id, Site>,
    pub bins: BTreeMap<Entity, u64>,
    pub kin: BTreeMap<Id, Entity>,
    relations: std::collections::BTreeSet<(Id, Key, Id)>,
    young: BTreeMap<Id, Key>,
    next_kin: Id,
    next_birth: Id,
    pub lineages: BTreeMap<Key, Lineage>,
    pub work: Work,
    journeys: journeys::Journeys,
    pub shortfalls: u64,
    pub site_shortfalls: u64,
    pub meals: super::MealLog,
    spreads: Option<spreads::Details>,
}

impl<'w> Crowd<'w> {
    pub fn new(world: &'w ProbeWorld, dynamics: u64, variant: Variant) -> Result<Self> {
        if !world.genesis.spreads.is_empty() {
            return Err("spread founding requires the independent spread crowd entrypoint".into());
        }
        Self::assemble(world, dynamics, variant)
    }

    fn assemble(world: &'w ProbeWorld, dynamics: u64, variant: Variant) -> Result<Self> {
        world.genesis.validate()?;
        world.movement_supported()?;
        if world.genesis.rules.processes.values().any(|p| p.port_feeding.as_ref().is_some_and(|f| f.meal.is_some())) {
            return Err("partitioned intake is outside independent crowd support; use the native runner".into());
        }
        let mut bins = BTreeMap::new();
        let mut lineages = world.genesis.lineages.clone();
        let mut founders = world.genesis.population.clone();
        if let Some(rule) = &world.genesis.rules.continuity {
            crate::lineage::continuity::seed(&mut founders, &mut lineages, world.genesis.started, rule)?;
        }
        for group in founders.groups.values() {
            *bins.entry(normalize(group.entity.as_ref().clone())).or_default() += group.count;
        }
        let mut crowd = Self {
            world,
            mind: world.genesis.rules.mind.as_ref(),
            dynamics,
            variant,
            reversed: false,
            matter: 0,
            tick: 0,
            sites: world.genesis.sites.clone(),
            bins,
            kin: BTreeMap::new(),
            relations: Default::default(),
            young: BTreeMap::new(),
            next_kin: 0,
            lineages,
            next_birth: founders.next_id,
            work: Work::default(),
            journeys: Default::default(),
            shortfalls: 0,
            site_shortfalls: 0,
            meals: Default::default(),
            spreads: None,
        };
        crowd.index_journeys();
        crowd.matter = crowd.total_matter();
        Ok(crowd)
    }

    pub fn run(mut self) -> Result<Self> {
        for _ in 0..self.world.ticks {
            self.step()?;
        }
        Ok(self)
    }

    #[cfg(test)]
    pub(super) fn reversed(mut self) -> Self {
        self.reversed = true;
        self
    }

    fn total_matter(&self) -> u128 {
        if self.spreads.is_some() {
            return self.spread_snapshot().expect("spread state exists").matter(&self.world.genesis.rules);
        }
        let rules = &self.world.genesis.rules;
        let kin = self.kin.values().map(|e| (e, &1));
        let members: u128 = self
            .bins
            .iter()
            .chain(kin)
            .map(|(e, &n)| mass(&crate::anatomy::books(e), rules) * u128::from(n))
            .sum();
        members
            + self
                .sites
                .values()
                .map(|s| mass(&s.accounts, rules))
                .sum::<u128>()
    }

    fn step(&mut self) -> Result<()> {
        if self.spreads.is_some() { return self.advance_spreads(1); }
        let next = self.tick.checked_add(1).ok_or("crowd tick overflows")?;
        self.arrive_until(next)?;
        self.tick = next;
        let world = self.world;
        let mut due: Vec<&Process> = world
            .genesis
            .rules
            .processes
            .values()
            .filter(|p| p.period.is_some_and(|q| self.tick.is_multiple_of(q)))
            .collect();
        due.sort_by(|a, b| (a.priority, &a.id).cmp(&(b.priority, &b.id)));
        for p in due {
            self.scheduled(p)?;
            self.release();
        }
        self.round()?;
        if self.variant == Variant::Averaged {
            self.average();
            self.index_journeys();
        }
        if self.total_matter() != self.matter {
            return Err(format!(
                "the crowd changed total matter at tick {}",
                self.tick
            ));
        }
        Ok(())
    }

    fn record_child(&mut self, child: &mut Entity, site: Option<Id>) -> Result<()> {
        let rule = self.world.genesis.rules.continuity.as_ref();
        let Some(depth) = rule.and_then(|r| r.isolation_depth) else { return Ok(()); };
        let at = BirthEvent { tick: self.tick, order: self.next_birth };
        self.next_birth = self.next_birth.checked_add(1).ok_or("birth order exhausted")?;
        if child.alive && let Some(parent) = child.ancestry.take() {
            let line = self.lineages.get_mut(&child.lineage).ok_or("unregistered parent")?;
            crate::lineage::continuity::descend(line, &parent, site, child, at, depth);
        }
        Ok(())
    }

    fn hatch(
        &mut self,
        born: Vec<aggregate::Pending>,
        (n, who, after): (u64, Who, &Entity),
        somas: &mut Stream,
    ) -> Result<()> {
        let rules = &self.world.genesis.rules;
        let tick = self.tick;
        for birth in born {
            let bonds = Self::bonding(&birth, after);
            for _ in 0..n {
                let mut children = vec![];
                let drawn = |l: &crate::meaning::births::Lineal, s: &mut Stream| {
                    crate::development::lineage_soma(rules, &l.d, s.below(u64::MAX))
                };
                match &birth {
                    aggregate::Pending::Hatch {
                        lineal,
                        clutch,
                        shares,
                        young,
                        parent,
                    } => {
                        for &share in shares {
                            let soma = drawn(lineal, somas);
                            let child = crate::meaning::births::hatch(
                                (parent, lineal),
                                rules,
                                soma,
                                (*clutch, share),
                                (tick, young.as_ref()),
                            )?
                            .0;
                            children.push(child);
                        }
                    },
                    aggregate::Pending::Seedling {
                        lineal,
                        part,
                        mark,
                        parent,
                    } => {
                        let soma = drawn(lineal, somas);
                        let child = crate::meaning::births::seedling(
                            (parent, lineal),
                            rules,
                            (part.clone(), mark),
                            soma,
                            tick,
                        );
                        children.push(child);
                    },
                    aggregate::Pending::Fragment { child } => children.push(child.clone()),
                }
                let site = match &birth {
                    aggregate::Pending::Hatch { parent, .. } |
                    aggregate::Pending::Seedling { parent, .. } => parent.resident_site(),
                    aggregate::Pending::Fragment { child } => child.resident_site(),
                };
                for child in &mut children { self.record_child(child, site)?; }
                match &bonds {
                    Some(young) => self.bond((&who, after), young, children),
                    None => {
                        for child in children {
                            self.insert_bin(child, 1);
                        }
                    },
                }
            }
        }
        Ok(())
    }

    fn learn(&mut self, lessons: &[(Key, Key, Key)]) {
        let rules = &self.world.genesis.rules;
        for (lineage, kind, donor) in lessons {
            crate::lineage::draft::learn(&mut self.lineages, rules, lineage, donor, kind, self.tick);
        }
    }

    fn moved(&mut self, from: &Entity, to: Entity, n: u64) {
        let slot = self.bins.get_mut(from).expect("source bin exists");
        *slot -= n;
        if *slot == 0 {
            self.bins.remove(from);
            self.remove_bin_index(from);
        }
        self.insert_bin(to, n);
    }

    fn scheduled(&mut self, p: &Process) -> Result<()> {
        let rules = &self.world.genesis.rules;
        let gates = crate::schedule::Gates::of(p, &self.world.genesis.rules);
        let (sites, lineages) = (std::collections::BTreeMap::new(), std::collections::BTreeMap::new());
        let world = crate::schedule::World { tick: self.tick, rules, sites: &sites, lineages: &lineages, settled: &crate::population::dynamics::NOWHERE };
        let bins = self.bins.iter().map(|(e, &n)| (e.clone(), n, Who::Bin));
        let kin = self.kin.iter().map(|(id, e)| (e.clone(), 1, Who::Kin(*id)));
        let snapshot: Vec<(Entity, u64, Who)> = bins.chain(kin).collect();
        let hunting = p.target.as_ref().is_some_and(|t| t.weighted);
        let mut acting = Vec::new();
        for (e, n, who) in snapshot {
            if !e.alive || !gates.open(&e, &world) {
                continue;
            }
            if p.causation == Causation::Agentless {
                if e.kingdom != "kingdom:world" {
                    continue;
                }
            } else if e.method == Method::Inert {
                continue;
            }
            if p.need_account
                .as_ref()
                .is_some_and(|a| crate::anatomy::held(&e, rules, a) >= p.need_below)
            {
                continue;
            }
            let site = self.sites.get(&e.place).ok_or("a bin at an unknown site")?;
            if !journeys::route_ready(p, &e, e.place, site) { continue; }
            acting.push((e, n, who));
        }
        acting.sort_by_key(|(e, ..)| e.ancestry.as_ref().and_then(|a| a.births.last().copied()));
        if harm::harms(p) {
            return self.harms(p, acting);
        }
        if hunting {
            return self.hunt(p, acting);
        }
        if kin::relational(p) {
            return self.related(p, acting);
        }
        self.pass(p, acting)
    }

    fn pass(&mut self, p: &Process, acting: Vec<(Entity, u64, Who)>) -> Result<()> {
        let rules = &self.world.genesis.rules;
        let start = self.sites.clone();
        let site_of = |e: &Entity| start.get(&e.place).ok_or("a bin at an unknown site");
        let slots = aggregate::slots(p)?;
        let domain = format!("probe-amount:{}", p.id);
        let mut s = Stream::new(crate::draw(self.dynamics, &domain, &[self.tick]));
        let mut split: Vec<(Entity, u64, BTreeMap<u8, u64>, Who)> = Vec::new();
        for (e, n, who) in acting {
            if slots.is_empty() {
                split.push((e, n, BTreeMap::new(), who));
                continue;
            }
            let mut drawn: BTreeMap<BTreeMap<u8, u64>, u64> = BTreeMap::new();
            for _ in 0..n {
                let one = slots.iter().map(|(&slot, &below)| (slot, s.below(below)));
                *drawn.entry(one.collect()).or_default() += 1;
            }
            split.extend(drawn.into_iter().map(|(d, k)| (e.clone(), k, d, who)));
        }

        let mut planned: Vec<Option<Ledger>> = Vec::with_capacity(split.len());
        let mut wanted: BTreeMap<(Id, Key), u128> = BTreeMap::new();
        let planning = p.takes_shared();
        for (e, n, draws, _) in split.iter().filter(|_| planning) {
            let mut takes = Ledger::new();
            let site = site_of(e)?;
            let mut scratch = site.clone();
            let run = aggregate::Run::Plan(&mut takes);
            let a = aggregate::Act {
                start: site,
                count: 1,
                tick: self.tick,
                rules,
                lineages: Some(&self.lineages),
                draws,
                seed: Some(self.world.genesis.seed),
                meal: None,
            };
            let blocked = aggregate::act(p, e, &mut scratch, run, a)?;
            if blocked.is_none() {
                planned.push(None);
                continue;
            }
            for (k, v) in &takes {
                *wanted.entry((e.place, k.clone())).or_default() += u128::from(*v) * u128::from(*n);
            }
            planned.push(Some(takes));
        }
        let soma_domain = format!("probe-soma:{}", p.id);
        let mut somas = Stream::new(crate::draw(self.dynamics, &soma_domain, &[self.tick]));
        let short = |((site, k), asked): (&(Id, Key), &u128)| {
            *asked > u128::from(start[site].accounts.get(k).copied().unwrap_or(0))
        };
        self.site_shortfalls += wanted.iter().filter(|w| short(*w)).count() as u64;
        let planned = planned.into_iter().map(Some).chain(std::iter::repeat(None));
        for ((e, n, draws, who), plan) in split.into_iter().zip(planned) {
            self.work.evaluations += 1;
            self.work.represented += n;
            let takes = match plan {
                Some(Some(takes)) => takes,
                Some(None) => {
                    self.work.blocked += n;
                    continue;
                },
                None => Ledger::new(),
            };
            let held = |k: &Key| start[&e.place].accounts.get(k).copied().unwrap_or(0);
            let shares: Ledger = takes
                .into_iter()
                .map(|(k, take)| {
                    let asked = wanted[&(e.place, k.clone())];
                    let given = if asked <= u128::from(held(&k)) {
                        take
                    } else {
                        (u128::from(take) * u128::from(held(&k)) / asked) as u64
                    };
                    (k, given)
                })
                .collect();
            let site = self
                .sites
                .get_mut(&e.place)
                .ok_or("a bin at an unknown site")?;
            let run = match planning {
                true => aggregate::Run::Act(&shares),
                false => aggregate::Run::Free,
            };
            let a = aggregate::Act {
                start: &start[&e.place],
                count: n,
                tick: self.tick,
                rules,
                lineages: Some(&self.lineages),
                draws: &draws,
                seed: Some(self.world.genesis.seed),
                meal: None,
            };
            match aggregate::act(p, &e, site, run, a)? {
                Some(next) => {
                    self.work.accepted += n;
                    self.learn(&next.lessons);
                    let after = next.member.clone();
                    match who {
                        Who::Bin => self.moved(&e, next.member, n),
                        Who::Kin(id) => {
                            self.insert_kin(id, next.member);
                        },
                    }
                    self.hatch(next.born, (n, who, &after), &mut somas)?;
                },
                None => self.work.blocked += n,
            }
        }
        Ok(())
    }

    fn act(&mut self, e: &Entity, process: &str, n: u64) -> Result<Entity> {
        let world = self.world;
        let p = &world.genesis.rules.processes[process];
        let site = self
            .sites
            .get_mut(&e.place)
            .ok_or("a bin at an unknown site")?;
        self.work.evaluations += 1;
        self.work.represented += n;
        let start = site.clone();
        let rules = &world.genesis.rules;
        let run = aggregate::Run::Free;
        let draws = BTreeMap::new();
        let a = aggregate::Act {
            start: &start,
            count: n,
            tick: self.tick,
            rules,
            lineages: Some(&self.lineages),
            draws: &draws,
            seed: Some(world.genesis.seed),
            meal: None,
        };
        let next = aggregate::act(p, e, site, run, a)?
            .map(|done| done.member)
            .ok_or_else(|| format!("{process} was blocked in the round"))?;
        self.work.accepted += n;
        Ok(next)
    }
}
