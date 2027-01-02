use super::{day::{Place, Way}, hosting::{Guest, span}, rows::Row, *};
use crate::genome::Vitals;
use crate::meaning::{credit, debit, mass, matter};

pub(super) fn pool_tissue(pool: &mut Pool, tissue: &str, total: u64, count: u64, held: u64) {
    let delta = i128::from(total) - i128::from(count) * i128::from(held);
    if delta == 0 {
        pool.remove(tissue);
    } else {
        pool.insert(tissue.into(), delta);
    }
}

pub(super) fn set(ledger: &mut crate::schema::Ledger, key: &str, was: u64, now: u64) {
    if was != now {
        ledger.insert(key.into(), now);
    }
}

struct Stepping<'a> {
    daily: &'a Daily,
    stood: BTreeMap<Id, Tick>,
    pinned: BTreeSet<Id>,
    guests: Vec<Guest>,
    room: u64,
}

impl Simulation {
    pub(super) fn log(&mut self, first: Id) {
        if let Some(j) = &mut self.journal {
            j.group(first, self.state.population.groups.get(&first));
        }
    }

    pub(super) fn put(&mut self, first: Id, group: Cohort) {
        self.log(first);
        self.state.population.groups.insert(first, group);
    }

    pub(super) fn step_places(&mut self, daily: &Daily, places: &[Id], from: Tick, cache: &mut Cache) -> Result<()> {
        let now = self.state.tick;
        if places.is_empty() || now <= from {
            return Ok(());
        }
        let begun: BTreeMap<Id, Tick> =
            places.iter().map(|site| (*site, self.state.through.get(site).map_or(from, |t| from.max(*t)))).collect();
        let from = begun.values().copied().min().unwrap_or(from);
        if now <= from {
            return Ok(());
        }
        let Some(Ok(plan)) = cache.plan.as_mut() else { return Err("the world has no daily plan".into()) };
        if plan.forms.len() > 4096 {
            plan.forget();
            cache.seen.clear();
        }
        let limit = self.state.population.groups.len().max(256).saturating_mul(2);
        if cache.seen.len() > limit || plan.canopies.len() > limit {
            let live: std::collections::HashSet<_> = self.state.population.groups.values()
                .map(|g| Arc::as_ptr(&g.entity) as usize).collect();
            cache.seen.retain(|at, _| live.contains(at));
            plan.canopies.retain(|_, canopy| Arc::strong_count(canopy) > 1);
        }
        let roots = self.kept();
        match &mut self.journal {
            Some(j) => self.state.population.restrict_logged(&roots, &mut |first, was| j.group(first, was)),
            None => self.state.population.restrict(&roots),
        }
        let guests = self.guests();
        let turn = self.genesis.rules.hosting.as_ref().filter(|_| !guests.is_empty()).map(|rule| rule.period.max(1));
        let stops: Vec<Tick> = turn.map_or_else(Vec::new, |every| (from / every + 1..=now / every).map(|n| n * every).filter(|t| *t < now).collect());
        let mut stepping = Stepping {
            daily,
            stood: begun.clone(),
            pinned: self.band_identities(true),
            guests,
            room: self.genesis.rules.limits.entities.saturating_sub(self.state.population.count()),
        };
        let mut done = Ok(());
        for end in stops.into_iter().chain([now]) {
            self.state.tick = end;
            done = self.step_span(places, &mut stepping, end == now, cache);
            if done.is_ok() && turn.is_some_and(|every| end % every == 0) {
                let turning: Vec<Id> = places.iter().copied().filter(|site| begun[site] < end).collect();
                done = self.turn_places(&turning, &stepping.guests, cache);
            }
            if done.is_err() {
                break;
            }
        }
        self.state.tick = now;
        for site in places.iter().filter(|site| self.state.settled.contains(site)) {
            self.state.through.insert(*site, now);
        }
        done
    }

    fn step_span(&mut self, places: &[Id], stepping: &mut Stepping, last: bool, cache: &mut Cache) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let now = self.state.tick;
        let Cache { plan, seen, tally, unread } = cache;
        let Some(Ok(plan)) = plan.as_mut() else { return Err("the world has no daily plan".into()) };
        let Stepping { daily, pinned, guests, stood, room, .. } = stepping;
        let seed = genesis.dynamics_seed();
        let mut at = rows::residents(self);
        let every = plan.sun_every.max(1);
        let mut credits: Vec<(Tick, u64)> = Vec::new();
        let mut nights = BTreeMap::new();
        for &site in places {
            if !self.state.settled.contains(&site) {
                continue;
            }
            let mut firsts = at.remove(&site).unwrap_or_default();
            if !last && !self.stirred(site, &firsts, guests) {
                continue;
            }
            let from = stood.insert(site, now).unwrap_or(now);
            if from >= now {
                stood.insert(site, from);
                continue;
            }
            let credit = match credits.iter().find(|(since, _)| *since == from) {
                Some((_, credit)) => *credit,
                None => {
                    let lit = (from + 1..=now).filter(|t| t % every == 0);
                    let credit = lit.map(|t| self.sun.credit(rules, t, plan.sunlight)).fold(0u64, u64::saturating_add);
                    credits.push((from, credit));
                    credit
                },
            };
            self.day_harm(plan, site, &mut firsts, from, room, tally)?;
            let mut rows = match self.read_place(plan, seen, &firsts, pinned, from) {
                Ok(rows) => rows,
                Err(why) => {
                    self.unsettle(&[site])?;
                    tally.refused += 1;
                    unread.insert(site, why);
                    continue;
                },
            };
            let s = &self.state.sites[&site];
            let was = compile::ground(s);
            let mut ground = was;
            let routes: Vec<crate::schema::Route> =
                s.routes.iter().filter(|r| self.state.sites.contains_key(&r.to)).cloned().collect();
            let key = crate::draw(seed, "daily", &[now, site]);
            let ways: Vec<Way> = plan.moves.iter().filter_map(|m| m.way(s)).filter(|w| self.state.sites.contains_key(&w.to)).collect();
            let around = self.around(site, from, now);
            let lit = around.as_ref().map_or_else(|| Arc::from([]), |_| self.lit_steps(from, now, &mut nights));
            let place = Place {
                plan,
                rules,
                daily,
                key,
                from,
                now,
                habitable: s.conditions.get("world:habitable").copied().unwrap_or(0) > 0,
                conditions: &s.conditions,
                routes: &routes,
                ways: &ways,
                seed,
                credit,
                around: around.as_ref(),
                lit: &lit,
            };
            place.settle(&mut ground, &mut rows, room, tally)?;
            self.exhale(site, &rows, lit.len() as u64);
            let (standing, husks) = self.write_rows(&rows, plan, guests)?;
            ground.soil[0] = ground.soil[0].checked_add(husks).ok_or("soil overflow")?;
            tally.recycled += husks;
            self.write_ground(site, was, ground, &plan.clocks, from)?;
            self.cap(daily, key, standing, pinned, guests, plan, seen, tally)?;
            tally.places += u64::from(last);
        }
        Ok(())
    }

    fn turn_places(&mut self, places: &[Id], guests: &[Guest], cache: &mut Cache) -> Result<()> {
        let Cache { plan, seen, tally, unread } = cache;
        let Some(Ok(plan)) = plan.as_mut() else { return Err("the world has no daily plan".into()) };
        let mut at = rows::residents(self);
        for &site in places {
            let firsts = at.remove(&site).unwrap_or_default();
            if !self.state.settled.contains(&site) {
                continue;
            }
            if let Err(why) = self.host_turn(plan, seen, guests, site, &firsts, tally) {
                self.unsettle(&[site])?;
                tally.refused += 1;
                unread.insert(site, why);
            }
        }
        Ok(())
    }

    pub(super) fn admit_places(&mut self, watched: &BTreeSet<Id>, fresh: bool, cache: &mut Cache) -> Result<()> {
        let Cache { plan, seen, unread, .. } = cache;
        let Some(Ok(plan)) = plan.as_mut() else { return Err("the world has no daily plan".into()) };
        let open: Vec<Id> = self
            .state
            .sites
            .keys()
            .filter(|id| !watched.contains(id) && !self.state.settled.contains(id) && !unread.contains_key(id))
            .copied()
            .collect();
        if open.is_empty() {
            return Ok(());
        }
        let now = self.state.tick;
        let mut at = rows::residents(self);
        for site in open {
            match self.read_place(plan, seen, &at.remove(&site).unwrap_or_default(), &NOWHERE, now) {
                Ok(_) => {
                    self.state.settled.insert(site);
                    if !fresh {
                        self.state.through.insert(site, now);
                    }
                },
                Err(why) => drop(unread.insert(site, why)),
            }
        }
        Ok(())
    }

    fn read_place(
        &self,
        plan: &mut Plan,
        seen: &mut HashMap<usize, Seen>,
        firsts: &[Id],
        pinned: &BTreeSet<Id>,
        from: Tick,
    ) -> Result<Vec<Row>> {
        let rows = rows::read(self, plan, seen, firsts, pinned, from)?;
        let mut present: Vec<usize> = rows.iter().map(|r| r.form).collect();
        present.dedup();
        plan.relate(&self.genesis.rules, &self.state.lineages, &present)?;
        Ok(rows)
    }

    fn write_ground(&mut self, id: Id, was: Ground, g: Ground, clocks: &[(Key, i64, Tick)], from: Tick) -> Result<()> {
        let now = self.state.tick;
        let fired = |every: Tick| now / every.max(1) - from / every.max(1);
        let shifts: Vec<(&Key, i64, u64)> =
            clocks.iter().map(|(k, d, every)| (k, *d, fired(*every))).filter(|(_, d, n)| *d != 0 && *n > 0).collect();
        if was == g && shifts.is_empty() {
            return Ok(());
        }
        let site = self.state.sites.get(&id).ok_or("a settled place is missing")?;
        if let Some(j) = &mut self.journal {
            j.site(id, site);
        }
        let site = self.state.sites.get_mut(&id).ok_or("a settled place is missing")?;
        for a in 0..4 {
            set(&mut site.accounts, &ecology::axis(a as u32), was.soil[a], g.soil[a]);
            if was.owed[a] != g.owed[a] {
                site.conditions.insert(format!("nutrients:owed-{a}"), i64::try_from(g.owed[a]).unwrap_or(i64::MAX));
            }
        }
        set(&mut site.accounts, "sim:energy", was.light, g.light);
        set(&mut site.accounts, ecology::DUNG, was.dung, g.dung);
        for (key, delta, times) in shifts {
            crate::meaning::shift(&mut site.conditions, key, delta, times)?;
        }
        Ok(())
    }

    fn write_rows(&mut self, rows: &[Row], plan: &Plan, guests: &[Guest]) -> Result<(Vec<Id>, u64)> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let now = self.state.tick;
        let mut standing = Vec::with_capacity(rows.len());
        let mut husks = 0u128;
        for r in rows {
            if !r.changed() {
                if r.vitals.is_some() && self.state.population.groups.get(&r.first).is_some_and(|g| g.vitals != r.vitals) {
                    self.log(r.first);
                    if let Some(g) = self.state.population.groups.get_mut(&r.first) {
                        g.vitals.clone_from(&r.vitals);
                    }
                }
                standing.push(r.first);
                continue;
            }
            let b = &plan.forms[r.form];
            let was = self.state.population.groups.get(&r.first).cloned().ok_or("a settled cohort is missing")?;
            self.log(r.first);
            self.state.population.groups.remove(&r.first);
            if r.life == Life::Dead {
                let mut g = was;
                pool_tissue(&mut g.pool, &b.tissue, r.matter, g.count, r.held);
                if r.husk {
                    let own = anatomy::books(&g.entity);
                    let plain = crate::spread::ledger_mass(&own, rules, &self.state.spreads) == mass(&own, rules);
                    let pooled: i128 = g.pool.iter().filter(|(k, _)| matter(rules, k)).map(|(_, v)| *v).sum();
                    let left = mass(&own, rules) as i128 * i128::from(g.count) + pooled;
                    husks += u128::try_from(left).map_err(|_| "a husk owes matter")?;
                    let stocks: Pool = guests.iter().filter_map(|guest| Some((guest.key.clone(), *g.pool.get(&guest.key)?))).collect();
                    if plain && stocks.is_empty() && !r.pinned {
                        continue;
                    }
                    g.pool = own
                        .iter()
                        .filter(|(k, v)| matter(rules, k) && **v > 0)
                        .map(|(k, v)| (k.clone(), -(i128::from(*v) * i128::from(g.count))))
                        .chain(stocks)
                        .collect();
                }
                self.state.population.groups.insert(r.first, g);
                standing.push(r.first);
                continue;
            }
            let mut rest = was.pool.clone();
            rest.remove(&b.tissue);
            let mut offspring = was.offspring.clone();
            let mut next = r.first;
            let mut part = |sim: &mut Self, count: u64, total: u64, entity: Arc<Entity>| -> Option<Id> {
                if count == 0 {
                    return None;
                }
                let at = next - r.first;
                let mut pool: Pool =
                    rest.iter().map(|(k, v)| (k.clone(), span(*v, at, at + count, was.count))).filter(|(_, v)| *v != 0).collect();
                pool_tissue(&mut pool, &b.tissue, total, count, r.held);
                let first = next;
                next += count;
                sim.put(first, Cohort { count, entity, pool, offspring: offspring.take(), vitals: r.vitals.clone() });
                Some(first)
            };
            let mut body = Arc::clone(&was.entity);
            if let (true, Some(d)) = (r.lived.sleeps, &rules.dormancy) {
                Arc::make_mut(&mut body).traits.insert(d.key.clone());
            }
            standing.extend(part(self, r.count, r.matter, body));
            for &(to, members, matter) in &r.left {
                let mut e = (*was.entity).clone();
                if r.movement.is_some() {
                    e.visits.push(crate::schema::Visit { place: e.place, from: e.arrived, until: now });
                }
                e.place = to;
                e.patch = None;
                e.arrived = now;
                if let (Some(first), false) = (part(self, members, matter, Arc::new(e)), self.state.settled.contains(&to)) {
                    self.realise(first)?;
                }
            }
            if r.woke > 0 {
                let mut e = (*was.entity).clone();
                if let Some(d) = &rules.dormancy {
                    e.traits.remove(&d.key);
                    if d.renew {
                        e.born = now;
                    }
                }
                standing.extend(part(self, r.woke, r.woke_matter, Arc::new(e)));
            }
            if r.dead > 0 {
                let mut e = (*was.entity).clone();
                e.alive = false;
                e.died = rules.spoilage.is_some().then_some(now);
                standing.extend(part(self, r.dead, r.dead_matter, Arc::new(e)));
            }
            debug_assert_eq!(next - r.first, was.count, "a row's parts are its members");
            let sown: u64 = r.sown.iter().map(|(_, young)| young).sum();
            if r.young > sown {
                for (young, vitals) in self.litters(r, r.young - sown, 0) {
                    standing.push(self.bear(&was.entity, b, young, None, vitals)?);
                }
            }
            for &(to, young) in &r.sown {
                for (young, vitals) in self.litters(r, young, to) {
                    let first = self.bear(&was.entity, b, young, Some(to), vitals)?;
                    if !self.state.settled.contains(&to) {
                        self.realise(first)?;
                    }
                }
            }
        }
        Ok((standing, u64::try_from(husks).map_err(|_| "husk overflow")?))
    }

    fn bear(&mut self, parent: &Entity, b: &Biology, young: u64, to: Option<Id>, vitals: Option<Box<Vitals>>) -> Result<Id> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let now = self.state.tick;
        let id = self.state.population.next_id;
        let mut child = parent.clone();
        child.accounts.clear();
        if !crate::inherit::rebody_child(self, id, &mut child)? {
            for part in child.parts.values_mut().filter(|p| !p.matter.is_empty() || p.nourishment.is_some()) {
                let part = Arc::make_mut(part);
                part.matter.clear();
                part.nourishment = None;
            }
        }
        if let Some(to) = to {
            child.place = to;
            child.patch = None;
        }
        child.born = now;
        child.arrived = now;
        child.places = None;
        child.visits.clear();
        child.skills.clear();
        child.inherit_birth();
        self.inherit_movement(&mut child, id);
        child.authored = None;
        child.learned = crate::directing::inherited(&child.learned, rules, now);
        if let (true, Some(d)) = (b.seed, &rules.dormancy) {
            child.traits.insert(d.key.clone());
        }
        let mut fed = child.clone();
        match anatomy::give(&mut fed, rules, &b.tissue, b.child) {
            Some(Ok(_)) => child = fed,
            Some(Err(_)) => {},
            None => credit(&mut child.accounts, &b.tissue, b.child)?,
        }
        let mut pool: Pool = anatomy::books(&child)
            .iter()
            .filter(|(k, v)| matter(rules, k) && **v > 0)
            .map(|(k, v)| (k.clone(), -(i128::from(*v) * i128::from(young))))
            .collect();
        *pool.entry(b.tissue.clone()).or_default() += i128::from(b.child) * i128::from(young);
        pool.retain(|_, v| *v != 0);
        let first = self.state.population.insert(child, young)?;
        if let Some(j) = &mut self.journal {
            j.group(first, None);
        }
        let group = self.state.population.groups.get_mut(&first).expect("inserted above");
        (group.pool, group.vitals) = (pool, vitals);
        Ok(first)
    }

    pub(super) fn unsettle(&mut self, sites: &[Id]) -> Result<()> {
        if sites.is_empty() {
            return Ok(());
        }
        let wanted: BTreeSet<Id> = sites.iter().copied().collect();
        let firsts: Vec<Id> = self
            .state
            .population
            .groups
            .iter()
            .filter(|(_, g)| !g.pool.is_empty() && g.entity.resident_site().is_some_and(|s| wanted.contains(&s)))
            .map(|(first, _)| *first)
            .collect();
        for first in firsts {
            self.realise(first)?;
        }
        for site in sites {
            self.state.settled.remove(site);
            self.state.through.remove(site);
        }
        Ok(())
    }

    pub(super) fn realise(&mut self, first: Id) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let was = self.state.population.groups[&first].clone();
        let mut pieces = vec![(was.count, Arc::clone(&was.entity), was.pool.clone())];
        for key in was.pool.keys() {
            let mut next = Vec::with_capacity(pieces.len() + 1);
            for (count, entity, mut pool) in pieces {
                let delta = pool.get(key).copied().unwrap_or(0);
                let held = i128::from(anatomy::held(&entity, rules, key));
                let total = held * i128::from(count) + delta;
                let shaped = |each: i128| -> Option<Arc<Entity>> {
                    if each == held {
                        return Some(Arc::clone(&entity));
                    }
                    let mut e = (*entity).clone();
                    let n = u64::try_from((each - held).abs()).ok()?;
                    let moved = if each > held { anatomy::give(&mut e, rules, key, n) } else { anatomy::take(&mut e, rules, key, n) };
                    match moved {
                        Some(Ok(_)) => {},
                        Some(Err(_)) => return None,
                        None if each > held => credit(&mut e.accounts, key, n).ok()?,
                        None => debit(&mut e.accounts, key, n).ok()?,
                    }
                    (i128::from(anatomy::held(&e, rules, key)) == each).then(|| Arc::new(e))
                };
                let (each, over) = (total.div_euclid(i128::from(count)), total.rem_euclid(i128::from(count)) as u64);
                let bodies = (delta != 0 && total >= 0)
                    .then(|| Some((if over > 0 { Some(shaped(each + 1)?) } else { None }, shaped(each)?)))
                    .flatten();
                let Some((more, plain)) = bodies else {
                    next.push((count, entity, pool));
                    continue;
                };
                pool.remove(key);
                match more {
                    None => next.push((count, plain, pool)),
                    Some(more) => {
                        let mine: Pool = pool
                            .iter()
                            .map(|(k, v)| (k.clone(), v * i128::from(over) / i128::from(count)))
                            .filter(|(_, v)| *v != 0)
                            .collect();
                        for (k, v) in &mine {
                            *pool.entry(k.clone()).or_default() -= v;
                        }
                        pool.retain(|_, v| *v != 0);
                        next.push((over, more, mine));
                        next.push((count - over, plain, pool));
                    },
                }
            }
            pieces = next;
        }
        if pieces.len() == 1 && pieces[0].2 == was.pool {
            return Ok(());
        }
        self.log(first);
        self.state.population.groups.remove(&first);
        let mut at = first;
        let (mut offspring, vitals) = (was.offspring, was.vitals);
        for (count, entity, pool) in pieces {
            self.put(at, Cohort { count, entity, pool, offspring: offspring.take(), vitals: vitals.clone() });
            at += count;
        }
        Ok(())
    }
}
