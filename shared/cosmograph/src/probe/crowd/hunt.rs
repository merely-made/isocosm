use super::{
    super::{
        aggregate::{self, Seen, Took, binds_target},
        draws::Stream,
    },
    Crowd, Who,
};
use crate::{
    Result,
    anatomy::{self, books},
    meaning::{debit, mass, share},
    rules::{Binding, Effect, Process, Query, Rules, Target},
    schedule::edible,
    schema::*,
};
use std::collections::BTreeMap;

struct Meal<'a> {
    selector: &'a Target,
    of: &'a [Key],
    least: u64,
}

fn meal(p: &Process) -> Result<Meal<'_>> {
    let refuse = |why: &str| Err(format!("{}: {why}", p.id));
    let Some(selector) = p.target.as_ref().filter(|t| t.weighted) else {
        return refuse("the crowd draws only a weighted target");
    };
    if !selector.same_place {
        return refuse("the crowd hunts only at a hunter's site");
    }
    if p.risk.is_some() || p.note || !p.commitments.is_empty() {
        return refuse("depends on identity; it runs individually");
    }
    let Some(Effect::Eat {
        from: Binding::Target,
        amount,
        of,
        ..
    }) = aggregate::meal_of(p)
    else {
        return refuse("the crowd feeds by eating its target first");
    };
    if !aggregate::slots(p)?.is_empty() {
        return refuse("a hunt that draws runs individually");
    }
    if let crate::rules::Amount::Computed(x) = amount
        && x.reads().iter().any(|u| u.body() == Binding::Target)
    {
        return refuse("a mouthful read of its prey runs individually");
    }
    let mut least = 0;
    for q in &p.requires {
        match q {
            Query::Holds {
                who: Binding::Target,
                at_least,
            } => least = least.max(*at_least),
            q if binds_target(q) => return refuse("reads its prey beyond what it holds"),
            _ => {},
        }
    }
    Ok(Meal {
        selector,
        of,
        least,
    })
}

impl Meal<'_> {
    fn accepts(&self, e: &Entity, site: Id, rules: &Rules) -> bool {
        let t = self.selector;
        e.resident_site() == Some(site)
            && t.alive.is_none_or(|alive| alive == e.alive)
            && t.lineage.as_ref().is_none_or(|l| *l == e.lineage)
            && (t.among.is_empty() || t.among.contains(&e.lineage))
            && mass(&books(e), rules) >= u128::from(self.least)
    }
}

impl Crowd<'_> {
    pub(super) fn hunt(&mut self, p: &Process, hunters: Vec<(Entity, u64, Who)>) -> Result<()> {
        let m = meal(p)?;
        let rules = &self.world.genesis.rules;
        let start = self.sites.clone();
        let mut at: BTreeMap<Id, Vec<(Entity, u64, u64, Who)>> = BTreeMap::new();
        for (e, n, who) in hunters {
            if e.resident_site().is_none() { self.work.blocked += n; continue; }
            let site = start.get(&e.place).ok_or("a bin at an unknown site")?;
            if m.accepts(&e, e.place, rules) {
                return Err(format!("{}: a hunter is its own prey", p.id));
            }
            self.work.evaluations += 1;
            self.work.represented += n;
            if p.feeding_part(&e).is_err() {
                self.work.blocked += n;
                continue;
            }
            let seen = Seen {
                member: Some(&e),
                site,
                tick: self.tick,
                rules,
                lineages: Some(&self.lineages),
            };
            let mut own = p.requires.iter().filter(|q| !binds_target(q));
            if !own.all(|q| seen.holds_for(p, q).unwrap_or(false)) {
                self.work.blocked += n;
                continue;
            }
            let mouthful = aggregate::mouthful(p, &e, site, (rules, Some(&self.lineages)))?;
            at.entry(e.place).or_default().push((e, n, mouthful, who));
        }
        for (site, hunters) in at {
            self.hunt_at(p, &m, (site, &start[&site]), hunters)?;
        }
        Ok(())
    }

    fn hunt_at(
        &mut self,
        p: &Process,
        m: &Meal,
        (site, began): (Id, &Site),
        hunters: Vec<(Entity, u64, u64, Who)>,
    ) -> Result<()> {
        let rules = &self.world.genesis.rules;
        if self.kin.values().any(|e| m.accepts(e, site, rules)) {
            return Err(format!("{}: the crowd hunts no kin", p.id));
        }
        let prey: Vec<(Entity, u64)> = self
            .bins
            .iter()
            .filter(|(e, _)| m.accepts(e, site, rules))
            .map(|(e, &n)| (e.clone(), n))
            .collect();
        let weighted = self.variant != super::Variant::Unweighted;
        let weights: Vec<u128> = prey
            .iter()
            .map(|(e, n)| u128::from(*n) * if weighted { mass(&books(e), rules) } else { 1 })
            .collect();
        let total = u64::try_from(weights.iter().sum::<u128>())
            .map_err(|_| "prey weigh too much to draw")?;
        if total == 0 {
            self.work.blocked += hunters.iter().map(|h| h.1).sum::<u64>();
            return Ok(());
        }
        let domain = format!("probe-hunt:{}", p.id);
        let mut s = Stream::new(crate::draw(self.dynamics, &domain, &[self.tick, site]));
        let mut landed: BTreeMap<(usize, u64), Vec<usize>> = BTreeMap::new();
        for (h, (hunter, n, ..)) in hunters.iter().enumerate() {
            let admitted: Vec<bool> = prey.iter().map(|(e, _)| {
                p.admits_meal(hunter, e, rules, &self.lineages)
            }).collect();
            let admitted_total = if p.port_feeding.is_some() {
                u64::try_from(weights.iter().zip(&admitted)
                    .filter_map(|(w, yes)| yes.then_some(*w)).sum::<u128>())
                    .map_err(|_| "admitted prey weigh too much to draw")?
            } else { total };
            if admitted_total == 0 {
                self.work.blocked += *n;
                continue;
            }
            for _ in 0..*n {
                let mut pick = u128::from(s.below(admitted_total));
                let state = weights
                    .iter()
                    .zip(&admitted)
                    .position(|(w, yes)| {
                        if !yes { return false; }
                        let here = pick < *w;
                        if !here {
                            pick -= w;
                        }
                        here
                    })
                    .expect("the pick falls within the total weight");
                let member = s.below(prey[state].1);
                landed.entry((state, member)).or_default().push(h);
            }
        }
        let mut moves: Vec<(Entity, Entity, Who)> = Vec::new();
        for ((state, _), eaters) in landed {
            let was = &prey[state].0;
            let mut offered = edible(&books(was), m.of);
            offered.retain(|k, _| crate::meaning::matter(rules, k));
            let held: u128 = offered.values().map(|v| u128::from(*v)).sum();
            let asked: u128 = eaters.iter().map(|&h| u128::from(hunters[h].2)).sum();
            let given: Vec<u64> = eaters
                .iter()
                .map(|&h| {
                    let take = hunters[h].2;
                    match asked <= held {
                        true => take,
                        false => (u128::from(take) * held / asked) as u64,
                    }
                })
                .collect();
            if asked > held {
                self.shortfalls += 1;
            }
            let mut left = share(&offered, rules, given.iter().sum());
            let mut bites: Vec<(Ledger, Option<PartId>)> = given
                .into_iter()
                .map(|g| {
                    let portion = share(&left, rules, g);
                    for (k, v) in &portion {
                        *left.get_mut(k).expect("a portion of what is left") -= v;
                    }
                    let bitten = match bodied(was) {
                        true => anatomy::bitten_with_rules(was, rules, m.of, s.below(u64::MAX)),
                        false => None,
                    };
                    (portion, bitten)
                })
                .collect();
            part_quotas(was, &mut bites);
            let mut after = was.clone();
            for (&h, (portion, bitten)) in eaters.iter().zip(bites) {
                let hunter = &hunters[h].0;
                let live = self.sites.get(&site).ok_or("a bin at an unknown site")?;
                let mut scratch = live.clone();
                let draws = BTreeMap::new();
                let a = aggregate::Act {
                    start: began,
                    count: 1,
                    tick: self.tick,
                    rules,
                    lineages: Some(&self.lineages),
                    draws: &draws,
                    seed: Some(self.world.genesis.seed),
                    meal: Some((was, &portion, bitten)),
                };
                let run = aggregate::Run::Free;
                let fed = aggregate::act(p, hunter, &mut scratch, run, a)?;
                let Some(fed) = fed.filter(|f| lands(&f.took, was, &mut after, bitten)) else {
                    self.work.blocked += 1;
                    continue;
                };
                self.sites.insert(site, scratch);
                self.learn(&fed.lessons);
                self.work.accepted += 1;
                let log = self.meals.entry(p.id.clone()).or_default();
                log.count += 1;
                log.held += mass(&books(was), rules);
                moves.push((hunter.clone(), fed.member, hunters[h].3));
            }
            moves.push((was.clone(), super::normalize(after), Who::Bin));
        }
        for (from, to, who) in moves {
            match who {
                Who::Bin => self.moved(&from, to, 1),
                Who::Kin(id) => {
                    self.insert_kin(id, to);
                },
            }
        }
        Ok(())
    }
}

fn lands(took: &Option<Took>, was: &Entity, after: &mut Entity, bitten: Option<PartId>) -> bool {
    let holds =
        |l: &Ledger, t: &Ledger| t.iter().all(|(k, v)| l.get(k).copied().unwrap_or(0) >= *v);
    match took {
        None => true,
        Some(Took::Whole(id)) => {
            let held = |e: &Entity| {
                let p = e
                    .parts
                    .get(id)
                    .map(|p| p.matter.clone())
                    .unwrap_or_default();
                p.into_iter().filter(|(_, v)| *v > 0).collect::<Ledger>()
            };
            if !after.parts.contains_key(id) || held(after) != held(was) {
                return false;
            }
            after.take_part(*id);
            if after.living().next().is_none() {
                after.alive = false;
            }
            true
        },
        Some(Took::Bite(taken)) => {
            let ledger = match bitten {
                Some(id) => match after.part_mut(&id) {
                    Some(part) => &mut part.matter,
                    None => return false,
                },
                None => &mut after.accounts,
            };
            if !holds(ledger, taken) {
                return false;
            }
            for (k, v) in taken {
                debit(ledger, k, *v).expect("checked above");
            }
            true
        },
    }
}

fn part_quotas(was: &Entity, bites: &mut [(Ledger, Option<PartId>)]) {
    let mut asked: BTreeMap<(PartId, Key), u128> = BTreeMap::new();
    for (portion, part) in bites.iter() {
        let Some(part) = part else { continue };
        for (k, v) in portion {
            *asked.entry((*part, k.clone())).or_default() += u128::from(*v);
        }
    }
    for (portion, part) in bites.iter_mut() {
        let Some(part) = part else { continue };
        let held = |k: &Key| was.parts.get(part).and_then(|p| p.matter.get(k)).copied().unwrap_or(0);
        for (k, v) in portion.iter_mut() {
            let wanted = asked[&(*part, k.clone())];
            if wanted > u128::from(held(k)) {
                *v = (u128::from(*v) * u128::from(held(k)) / wanted) as u64;
            }
        }
        portion.retain(|_, v| *v > 0);
    }
}

fn bodied(e: &Entity) -> bool {
    e.living().any(|(id, _)| e.bodied(id))
}

#[cfg(test)]
mod tests;
