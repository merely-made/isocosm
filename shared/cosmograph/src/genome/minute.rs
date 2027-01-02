use super::{Act, Body, Feeling, Felt, Genetics, Outcome, Program, Vitals, around::full, place::Emitted, step};
use crate::{
    Result,
    rules::{Causation, Effect, Process, Rules},
    schema::{Entity, Id, Lineage, Method},
    simulation::Simulation,
};
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};

pub(crate) const WOUND: &str = "genome:wound";
pub(crate) const SHED: &str = "genome:shed";
pub(crate) const SLEEP: &str = "genome:sleep";
pub(crate) const KEEP: &str = "genome:keep-";

pub(crate) fn fuel(g: &Genetics, held: u64) -> u8 {
    full(held, u64::from(g.half))
}

pub(crate) fn rooted(e: &Entity) -> bool {
    e.method != Method::Deliberative && !e.traits.contains("life:consumer")
}

fn bears(e: &Effect) -> bool {
    matches!(e, Effect::Birth { .. } | Effect::Bud { .. } | Effect::Bear { .. }) || e.branches().any(bears)
}

pub(crate) fn holds(p: &Program, v: &Vitals, act: Act, hurt: u8) -> bool {
    match act {
        Act::Breed => p.has(Act::Breed) && !v.acting(Act::Breed),
        Act::Mend => p.has(Act::Mend) && hurt > 0 && !v.acting(Act::Mend),
        other => v.acting(other),
    }
}

pub(crate) fn wakes(rules: &Rules, line: &Lineage) -> bool {
    let Some(dormancy) = &rules.dormancy else { return false };
    rules.processes.values().any(|p| {
        let rises = |e: &Effect| matches!(e, Effect::Trait { key, present: false, .. } if *key == dormancy.key);
        p.effects.iter().chain(&p.commitments).any(rises)
            && p.requires.iter().all(|q| match q {
                crate::rules::Query::Trait { key, .. } => *key == dormancy.key || line.traits.contains(key),
                _ => true,
            })
    })
}

impl Simulation {
    pub(crate) fn feel(&mut self, first: Id, count: u64, feeling: Feeling) {
        if self.genesis.rules.genome.is_some() {
            self.felt.push(Felt { first, count, feeling });
        }
    }

    pub(crate) fn withheld(&self, process: &Process, first: Id, e: &Entity) -> bool {
        let Some(g) = &self.genesis.rules.genome else { return false };
        if process.causation == Causation::Agentless {
            return false;
        }
        let act = if process.effects.iter().chain(&process.commitments).any(bears) {
            Act::Breed
        } else if process.effects.iter().any(|e| matches!(e, Effect::Heal { .. })) {
            Act::Mend
        } else if process.id.starts_with("ecology:produce") {
            Act::Shut
        } else {
            return false;
        };
        let Some(vitals) = self.vitals_of(first) else { return false };
        self.genome_of(first, e).is_some_and(|genome| holds(genome.program(g), vitals, act, vitals.levels[g.role(super::Role::Hurt)]))
    }

    fn each_vitals(&mut self, first: Id, count: u64, mut with: impl FnMut(&mut Vitals, &Program, &Genetics)) {
        let genesis = Arc::clone(&self.genesis);
        let Some(g) = genesis.rules.genome.as_ref() else { return };
        let end = first.saturating_add(count);
        let mut at = first;
        while at < end {
            let population = &self.state.population;
            let inside = population.groups.range(..=at).next_back().filter(|(base, c)| at - **base < c.count);
            let Some((&base, cohort)) = inside.or_else(|| population.groups.range(at..end).next()) else { return };
            at = at.max(base);
            let whole = base >= first && base + cohort.count <= end;
            let next = if whole { base + cohort.count } else { at + 1 };
            let line = self.state.lineages.get(&cohort.entity.lineage);
            let genome = line.and_then(|line| match &cohort.vitals {
                Some(vitals) => vitals.genome(line),
                None => line.genome.as_ref(),
            });
            let genome = genome.cloned();
            let Some(genome) = genome else {
                at = base + cohort.count;
                continue;
            };
            if let Some(j) = &mut self.journal {
                let past = if at + 1 < base + cohort.count { at + 1 } else { base };
                j.groups(population, &[base, at, past]);
            }
            let population = &mut self.state.population;
            let cohort = if whole { population.groups.get_mut(&base) } else { population.lift_shared(at).ok() };
            if let Some(cohort) = cohort {
                with(cohort.vitals.get_or_insert_default(), genome.program(g), g);
            }
            at = next;
        }
    }

    pub(crate) fn feel_all(&mut self) {
        for Felt { first, count, feeling } in std::mem::take(&mut self.felt) {
            match feeling {
                Feeling::Event(event) => self.each_vitals(first, count, |v, _, _| v.feel(event)),
                Feeling::Gut(id, level) => self.each_vitals(first, count, |v, _, g| v.swallow(g, id, level)),
                Feeling::Body(id, level) => self.each_vitals(first, count, |v, p, g| v.absorb(g, p, id, level)),
                Feeling::Taste(smell) => self.each_vitals(first, count, |v, _, _| v.taste(smell)),
                Feeling::Spend => self.each_vitals(first, count, |v, _, g| v.spend(g)),
                Feeling::Born(parent) => self.bequeath(parent, first, false),
                Feeling::Split(parent) => self.bequeath(parent, first, true),
            }
        }
    }

    pub(crate) fn newborn(&self, parent: &Vitals, line: &Lineage, id: Id) -> Option<Vitals> {
        let g = self.genesis.rules.genome.as_ref()?;
        let genome = parent.genome(line)?;
        let seed = crate::draw(self.genesis.dynamics_seed(), "genome", &[id]);
        let own = super::child(genome, g, seed).or_else(|| parent.own.clone());
        Some(parent.newborn(g, genome, own))
    }

    fn bequeath(&mut self, parent: Id, child: Id, split: bool) {
        let Some(body) = self.state.population.get(child).filter(|e| e.alive) else { return };
        let Some(line) = self.state.lineages.get(&body.lineage) else { return };
        if line.genome.is_none() {
            return;
        }
        let shares = line.traits.contains(crate::knowing::SHARED_MIND);
        let given = self.vitals_of(parent).and_then(|v| if split { Some(v.divided(shares)) } else { self.newborn(v, line, child) });
        let vitals = given.unwrap_or_default();
        if let Some(j) = &mut self.journal {
            j.groups(&self.state.population, &[child]);
        }
        if let Ok(cohort) = self.state.population.lift_shared(child) {
            cohort.vitals = Some(Box::new(vitals));
        }
    }

    pub(crate) fn next_step(&self, now: crate::schema::Tick) -> Option<crate::schema::Tick> {
        let g = self.genesis.rules.genome.as_ref()?;
        Some((now / g.step + 1).saturating_mul(g.step))
    }

    pub(crate) fn live_bodies(&mut self) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let Some(g) = rules.genome.as_ref() else { return Ok(()) };
        let now = self.state.tick;
        if now == 0 || !now.is_multiple_of(g.step) {
            return Ok(());
        }
        let _span = crate::profile::Span::new("genome.step");
        let mut at: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        let mut rotting: BTreeMap<Id, u64> = BTreeMap::new();
        let mut came: BTreeSet<Id> = BTreeSet::new();
        for (&first, c) in &self.state.population.groups {
            let Some(site) = c.entity.resident_site().filter(|site| !self.state.settled.contains(site)) else { continue };
            if rules.dormant(&c.entity) || self.genome_of(first, &c.entity).is_none() {
                continue;
            }
            if c.entity.alive {
                if c.entity.arrived > 0 && c.entity.arrived + g.step > now {
                    came.insert(site);
                }
                at.entry(site).or_default().push(first);
            } else {
                *rotting.entry(site).or_default() += c.count;
            }
        }
        for site in self.state.haze.keys().chain(rotting.keys()).filter(|site| !self.state.settled.contains(site)) {
            at.entry(*site).or_default();
        }
        let (mut acted, blank) = (Vec::new(), Vitals::default());
        for (site, firsts) in at {
            let Some(mut around) = self.around(site, now - g.step, now) else { continue };
            around.moving = came.contains(&site);
            let mut emitted = self.stench(site, rotting.get(&site).copied().unwrap_or(0));
            for first in firsts {
                let cohort = &self.state.population.groups[&first];
                let (e, count) = (&cohort.entity, cohort.count);
                let was = cohort.vitals.as_deref().unwrap_or(&blank);
                let Some(genome) = self.state.lineages.get(&e.lineage).and_then(|line| was.genome(line)) else { continue };
                let body = Body {
                    program: genome.program(g),
                    fuel: fuel(g, self.reserve(e)),
                    rooted: rooted(e),
                    count,
                };
                let mut vitals = was.clone();
                let mut out = Outcome { emitted, ..Outcome::default() };
                step(&mut vitals, &body, g, &around, &mut out);
                emitted = std::mem::take(&mut out.emitted);
                let due = vitals.due(g);
                if vitals != *was {
                    if let Some(j) = &mut self.journal {
                        j.group(first, Some(cohort));
                    }
                    let cohort = self.state.population.groups.get_mut(&first).ok_or("a living cohort is missing")?;
                    cohort.vitals = Some(Box::new(vitals));
                }
                if due > 0 || out.wounds > 0 || out.shed > 0 || out.sleeps {
                    acted.push((first, count, due, out));
                }
            }
            self.breathe(site, 1, &emitted);
        }
        for (first, count, due, out) in acted {
            self.carry_out(first, count, due, &out);
        }
        self.feel_all();
        if self.mode == crate::simulation::Execution::Grouped || rules.cohort_births {
            self.refresh_attention();
            self.join_alike();
        }
        Ok(())
    }

    pub(crate) fn reserve(&self, e: &Entity) -> u64 {
        u64::try_from(crate::meaning::mass(&crate::anatomy::books(e), &self.genesis.rules)).unwrap_or(u64::MAX)
    }

    pub(crate) fn stench(&self, site: Id, rotting: u64) -> Emitted {
        let mut emitted = Emitted::default();
        let Some(g) = &self.genesis.rules.genome else { return emitted };
        let dung = self.state.sites.get(&site).and_then(|s| s.accounts.get(crate::ecology::DUNG)).copied().unwrap_or(0);
        for (name, amount) in [("carrion", rotting * u64::from(g.carrion)), ("dung", dung)] {
            if let (Some(id), true) = (g.world_id(name), amount > 0) {
                Emitted::add(&mut emitted.air, id, amount);
            }
        }
        emitted
    }

    fn carry_out(&mut self, first: Id, count: u64, due: u64, out: &Outcome) {
        let Some(line) = self.state.population.get(first).map(|e| e.lineage.clone()) else { return };
        if due > 0 {
            let rent = self.genesis.rules.processes.values().find(|p| {
                p.id.starts_with(KEEP)
                    && p.requires.iter().all(|q| match q {
                        crate::rules::Query::Trait { key, .. } => self.state.lineages.get(&line).is_some_and(|l| l.traits.contains(key)),
                        _ => true,
                    })
            });
            if let Some(id) = rent.map(|p| p.id.clone()) {
                for _ in 0..due {
                    self.apply(first, None, &id, None, count);
                }
            }
        }
        for (process, times) in [(WOUND, out.wounds), (SHED, out.shed)] {
            for member in first..first + count {
                for _ in 0..times {
                    self.apply(member, None, process, None, 1);
                }
            }
        }
        if out.sleeps && self.state.lineages.get(&line).is_some_and(|l| wakes(&self.genesis.rules, l)) {
            for member in first..first + count {
                self.apply(member, None, SLEEP, None, 1);
            }
        }
    }
}
