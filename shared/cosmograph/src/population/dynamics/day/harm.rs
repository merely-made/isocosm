use super::*;
use crate::{
    harm::{self as body, healing},
    meaning::{self, credit, debit},
    rules::{Amount, Expr, MAX_DRAW},
    schema::Ledger,
};

#[derive(Clone, Debug)]
pub(in crate::population::dynamics) struct Hazard {
    rate: u64,
    period: Tick,
    cells: u32,
    among: BTreeSet<Key>,
}

impl Hazard {
    pub(in crate::population::dynamics) fn read(p: &Process) -> Option<Self> {
        let [Effect::When { guard: Expr::AtLeast(top, _), then, .. }] = &p.effects[..] else { return None };
        let Expr::Const(limit) = **top else { return None };
        let rate = limit.checked_add(1)?;
        let [Effect::Wound { cells: Amount::Fixed(cells), .. }] = &then[..] else { return None };
        let among = p.target.as_ref()?.among.clone();
        let period = p.period.filter(|&n| n > 0)?;
        let mut expected = body::hazard::process(rate, *cells, among.clone());
        expected.period = Some(period);
        if !(0..=MAX_DRAW as i64).contains(&rate) || *cells == 0 || expected != *p
        {
            return None;
        }
        Some(Self { rate: rate as u64, period, cells: (*cells).try_into().ok()?, among })
    }

    fn eligible(&self, rules: &Rules, e: &Entity) -> bool {
        e.alive && !rules.dormant(e) && (self.among.is_empty() || self.among.contains(&e.lineage)) && body::cells(e) > 0
    }
}

fn rest(e: &mut Entity, rules: &Rules, heals: bool) -> Result<u64> {
    if !e.alive || !e.parts.values().any(|p| !p.losses.is_empty()) {
        return Ok(0);
    }
    let own = anatomy::own(rules, &e.lineage);
    let pay: Vec<Key> = own.reserve.into_iter().chain(own.tissue).collect();
    let mut paid = 0u64;
    while let Some((part, cell)) = healing::next(e) {
        let price = meaning::price(e.extent(part), rules, true, heals);
        let available = pay.iter().map(|k| anatomy::held(e, rules, k)).fold(0u64, u64::saturating_add);
        if available < price.saturating_add(meaning::REST_LEAVES) {
            break;
        }
        let mut left = price;
        for key in &pay {
            let n = left.min(anatomy::held(e, rules, key));
            if n == 0 { continue; }
            match anatomy::take(e, rules, key, n) {
                Some(taken) => { taken?; }
                None => debit(&mut e.accounts, key, n)?,
            }
            left -= n;
        }
        healing::restore(e, part, cell)?;
        paid = paid.checked_add(price).ok_or("rest cost overflow")?;
    }
    Ok(paid)
}

struct Target {
    first: Id,
    count: u64,
    mass: u128,
}

impl Target {
    fn of(first: Id, g: &Cohort, rules: &Rules) -> Self {
        Self { first, count: g.count, mass: meaning::mass(&anatomy::books(&g.entity), rules) }
    }

    fn draw(all: &[Self], draw: u64) -> Option<(usize, Id)> {
        let total: u128 = all.iter().map(|g| g.mass * u128::from(g.count)).sum();
        let mut pick = (u128::from(draw) * total) >> 64;
        for (i, g) in all.iter().enumerate() {
            let weight = g.mass * u128::from(g.count);
            if pick < weight {
                return Some((i, g.first + (pick / g.mass) as u64));
            }
            pick -= weight;
        }
        None
    }
}

impl Simulation {
    pub(in crate::population::dynamics) fn day_harm(
        &mut self, plan: &Plan, site: Id, firsts: &mut Vec<Id>, from: Tick, room: &mut u64, tally: &mut Tally,
    ) -> Result<()> {
        if plan.hazard.is_none() && (!plan.rest || !firsts.iter().any(|id| {
            self.state.population.groups[id].entity.parts.values().any(|part| !part.losses.is_empty())
        })) { return Ok(()); }
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let seed = genesis.dynamics_seed();
        let mut returns = Ledger::new();
        let mut targets = Vec::new();
        let mut residents = BTreeSet::new();
        for first in firsts.drain(..) {
            let g = &self.state.population.groups[&first];
            let e = &g.entity;
            let end = first + g.count;
            if e.kingdom == "kingdom:world" || !e.alive || rules.dormant(e) || crate::directing::is_participant(e) {
                residents.insert(first);
                continue;
            }
            if !g.pool.is_empty() {
                self.realise(first)?;
            }
            let groups: Vec<Id> = self.state.population.groups.range(first..end).map(|(&id, _)| id).collect();
            for id in groups {
                residents.insert(id);
                let g = &self.state.population.groups[&id];
                let rests = plan.rest && rules.processes.get(body::rest::ID).is_some_and(|p| !self.withheld(p, id, &g.entity));
                if rests && g.entity.parts.values().any(|part| !part.losses.is_empty()) {
                    let heals = self.state.lineages[&g.entity.lineage].traits.contains(body::HEAL);
                    self.log(id);
                    let g = self.state.population.groups.get_mut(&id).unwrap();
                    let paid = rest(g.entity_mut(), rules, heals)?;
                    tally.healing += paid * g.count;
                    if paid > 0 {
                        credit(&mut returns, "world:soil", paid.checked_mul(g.count).ok_or("rest cost overflow")?)?;
                    }
                }
                let g = &self.state.population.groups[&id];
                if plan.hazard.as_ref().is_some_and(|h| h.eligible(rules, &g.entity)) {
                    targets.push(Target::of(id, g, rules));
                }
            }
        }
        if let Some(h) = &plan.hazard {
            for turn in from / h.period + 1..=self.state.tick / h.period {
                let tick = turn * h.period;
                if targets.is_empty() { break; }
                let amount = |slot| body::hazard::draw(seed, site, tick, slot);
                if amount(0) % MAX_DRAW >= h.rate { continue; }
                if let Some(exposure) = rules.site_hazards
                    && !exposure.lands(targets.iter().map(|g| g.count).sum(), seed, site, tick)
                {
                    tally.missed += 1;
                    continue;
                }
                let draw = crate::draw(seed, "target:body:hazard", &[tick, site]);
                let Some((index, id)) = Target::draw(&targets, draw) else { break };
                let target = &targets[index];
                let first = target.first;
                let end = first + target.count;
                let mut e = (*self.state.population.groups[&first].entity).clone();
                let traits = &self.state.lineages[&e.lineage].traits;
                let part = body::part_at(&e, amount(1) % body::cells(&e)).ok_or("a wound outside the body")?;
                let hit = body::hurt(rules, &mut e, part, h.cells, tick, traits.contains(body::FRAGMENT))?;
                if hit.fragment.is_some() && *room == 0 { continue; }
                tally.hits += 1;
                for (key, n) in &hit.wounded.spilled {
                    credit(&mut returns, key, *n)?;
                }
                if plan.rest {
                    let paid = rest(&mut e, rules, traits.contains(body::HEAL))?;
                    tally.healing += paid;
                    if paid > 0 { credit(&mut returns, "world:soil", paid)?; }
                }
                if hit.wounded.died {
                    tally.deaths += 1;
                    tally.killed_by_wounds += 1;
                }
                if let Some(fragment) = hit.fragment {
                    let alive = fragment.child.alive;
                    let child = self.state.population.next_id;
                    self.log(child);
                    self.state.population.insert(fragment.child, 1)?;
                    residents.insert(child);
                    *room -= 1;
                    tally.births += u64::from(alive);
                }
                self.log(first);
                if first != id { self.log(id); }
                if id + 1 < end { self.log(id + 1); }
                *self.state.population.lift(id)? = e;
                let mut changed = Vec::with_capacity(3);
                for (&at, group) in self.state.population.groups.range(first..end) {
                    residents.insert(at);
                    if h.eligible(rules, &group.entity) {
                        changed.push(Target::of(at, group, rules));
                    }
                }
                targets.splice(index..=index, changed);
            }
        }
        firsts.extend(residents);
        if !returns.is_empty() {
            let ground = self.state.sites.get_mut(&site).ok_or("a settled place is missing")?;
            if let Some(j) = &mut self.journal { j.site(site, ground); }
            for (key, n) in returns {
                credit(&mut ground.accounts, &key, n)?;
            }
        }
        Ok(())
    }
}
