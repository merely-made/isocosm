use super::{day::{Place, Way}, hosting::{Guest, span}, rows::Row, *};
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

/// What the spans of one stepping share.
struct Stepping {
    daily: Daily,
    /// The tick the window opens after, and the tick each place has since been stepped to.
    from: Tick,
    stood: BTreeMap<Id, Tick>,
    pinned: BTreeSet<Id>,
    guests: Vec<Guest>,
    /// Bodies the world still has room for.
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

    /// Steps each of `places` across the ticks after `from` up to now, on the cohorts and stocks
    /// standing there. A place a hosted stock stirs is stepped from one of the stocks' turns to
    /// the next, so each turn meets the bodies as they then stand; every other place takes the
    /// window whole.
    pub(super) fn step_places(&mut self, daily: Daily, places: &[Id], from: Tick, cache: &mut Cache) -> Result<()> {
        let now = self.state.tick;
        if places.is_empty() || now <= from {
            return Ok(());
        }
        let Some(Ok(plan)) = cache.plan.as_mut() else { return Err("the world has no daily plan".into()) };
        if plan.forms.len() > 4096 {
            plan.forget();
            cache.seen.clear();
        }
        // Both execution modes read the same groups: adjacent like bodies stand together.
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
            from,
            pinned: self.band_identities(true),
            guests,
            stood: BTreeMap::new(),
            room: self.genesis.rules.limits.entities.saturating_sub(self.state.population.count()),
        };
        let mut done = Ok(());
        for end in stops.into_iter().chain([now]) {
            // Each span is stepped as the day stood at its end.
            self.state.tick = end;
            done = self.step_span(places, &mut stepping, end == now, cache);
            if done.is_ok() && turn.is_some_and(|every| end % every == 0) {
                done = self.turn_places(places, &stepping.guests, cache);
            }
            if done.is_err() {
                break;
            }
        }
        self.state.tick = now;
        done
    }

    /// One span of the window, up to now, for the places due it: every place as the window
    /// closes, and before that those a hosted stock stirs.
    fn step_span(&mut self, places: &[Id], stepping: &mut Stepping, last: bool, cache: &mut Cache) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let now = self.state.tick;
        let Cache { plan, seen, tally, unread } = cache;
        let Some(Ok(plan)) = plan.as_mut() else { return Err("the world has no daily plan".into()) };
        let Stepping { daily, pinned, guests, stood, room, .. } = stepping;
        let seed = genesis.dynamics_seed();
        let mut at = rows::residents(self);
        // The sun credits each tick its process fires, as the minute scheduler would have called it.
        let every = plan.sun_every.max(1);
        let mut credits: Vec<(Tick, u64)> = Vec::new();
        for &site in places {
            if !self.state.settled.contains(&site) {
                continue;
            }
            let firsts = at.remove(&site).unwrap_or_default();
            if !last && !self.stirred(site, &firsts, guests) {
                continue;
            }
            let from = stood.insert(site, now).unwrap_or(stepping.from);
            let credit = match credits.iter().find(|(since, _)| *since == from) {
                Some((_, credit)) => *credit,
                None => {
                    let lit = (from + 1..=now).filter(|t| t % every == 0);
                    let credit = lit.map(|t| self.sun.credit(rules, t, plan.sunlight)).fold(0u64, u64::saturating_add);
                    credits.push((from, credit));
                    credit
                },
            };
            // A body the day cannot read sends its place back to the minute scheduler as it stands.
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
            let place = Place {
                plan,
                rules,
                daily: *daily,
                key,
                from,
                now,
                habitable: s.conditions.get("world:habitable").copied().unwrap_or(0) > 0,
                conditions: &s.conditions,
                routes: &routes,
                ways: &ways,
                seed,
                credit,
            };
            place.settle(&mut ground, &mut rows, room, tally)?;
            let (standing, husks) = self.write_rows(&rows, plan, guests)?;
            ground.soil[0] = ground.soil[0].checked_add(husks).ok_or("soil overflow")?;
            tally.recycled += husks;
            self.write_ground(site, was, ground, &plan.clocks, from)?;
            self.cap(*daily, key, standing, pinned, guests, plan, seen, tally)?;
            tally.places += u64::from(last);
        }
        Ok(())
    }

    /// The hosted stocks' turn at this tick, in each place where one has a turn to take.
    fn turn_places(&mut self, places: &[Id], guests: &[Guest], cache: &mut Cache) -> Result<()> {
        let Cache { plan, seen, tally, unread } = cache;
        let Some(Ok(plan)) = plan.as_mut() else { return Err("the world has no daily plan".into()) };
        let mut at = rows::residents(self);
        for &site in places {
            let firsts = at.remove(&site).unwrap_or_default();
            if !self.state.settled.contains(&site) {
                continue;
            }
            // A stock beside a body the day cannot read sends the place back as it stands.
            if let Err(why) = self.host_turn(plan, seen, guests, site, &firsts, tally) {
                self.unsettle(&[site])?;
                tally.refused += 1;
                unread.insert(site, why);
            }
        }
        Ok(())
    }

    /// Settles every place off the minute scheduler's hands that the day can read.
    pub(super) fn admit_places(&mut self, watched: &BTreeSet<Id>, cache: &mut Cache) -> Result<()> {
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
                Ok(_) => drop(self.state.settled.insert(site)),
                Err(why) => drop(unread.insert(site, why)),
            }
        }
        Ok(())
    }

    /// The rows standing at a place and the links among their forms, or why the day cannot read them.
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

    /// Writes each changed row back as cohorts; returns those standing here and the husk matter
    /// owed to the soil. Each part holds its own share of the pool, and the dead keep their
    /// hosted stocks until the stocks' next turn. Those who land in a place on the minute
    /// scheduler arrive as bodies holding their own share.
    fn write_rows(&mut self, rows: &[Row], plan: &Plan, guests: &[Guest]) -> Result<(Vec<Id>, u64)> {
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let now = self.state.tick;
        let mut standing = Vec::with_capacity(rows.len());
        let mut husks = 0u128;
        for r in rows {
            if !r.changed() {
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
                    // A husk still holding a hosted stock lies until the stock's turn frees it.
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
                sim.put(first, Cohort { count, entity, pool, offspring: offspring.take() });
                Some(first)
            };
            standing.extend(part(self, r.count, r.matter, Arc::clone(&was.entity)));
            for &(to, members, matter) in &r.left {
                let mut e = (*was.entity).clone();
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
                standing.push(self.bear(&was.entity, b, r.young - sown, None)?);
            }
            for &(to, young) in &r.sown {
                let first = self.bear(&was.entity, b, young, Some(to))?;
                if !self.state.settled.contains(&to) {
                    self.realise(first)?;
                }
            }
        }
        Ok((standing, u64::try_from(husks).map_err(|_| "husk overflow")?))
    }

    /// One cohort of newborns from one parent body, each provisioned with the birth's tissue,
    /// at home or in the neighbouring place they were sown into.
    fn bear(&mut self, parent: &Entity, b: &Biology, young: u64, to: Option<Id>) -> Result<Id> {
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
        self.state.population.groups.get_mut(&first).expect("inserted above").pool = pool;
        Ok(first)
    }

    /// Settled places go back to the minute scheduler with each body holding its own share.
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
        }
        Ok(())
    }

    fn realise(&mut self, first: Id) -> Result<()> {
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
        let mut offspring = was.offspring;
        for (count, entity, pool) in pieces {
            self.put(at, Cohort { count, entity, pool, offspring: offspring.take() });
            at += count;
        }
        Ok(())
    }
}
