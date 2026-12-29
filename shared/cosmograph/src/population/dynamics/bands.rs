use super::{rows::Row, *};

const MEMBERS: u64 = 8;
const LEG: Tick = 360;
const SPAN: i64 = 1 << 16;
const REACH: i64 = SPAN / 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Doing {
    Growing,
    Feeding,
    Searching,
    Resting,
    Dormant,
    Dead,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Band {
    pub first: Id,
    pub count: u64,
    pub lineage: Key,
    pub at: [u16; 2],
    pub doing: Doing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Residents {
    pub placed: u64,
    pub unplaced: u64,
}

fn spread(seed: u64, domain: &str, keys: &[u64], reach: i64) -> i64 {
    (crate::draw(seed, domain, keys) % (2 * reach as u64 + 1)) as i64 - reach
}

fn stands(seed: u64, site: Id, block: u64, now: Tick, roams: bool) -> [u16; 2] {
    let (leg, gone) = (now / LEG, (now % LEG) as i64);
    std::array::from_fn(|axis| {
        let axis = axis as u64;
        let home = (crate::draw(seed, "band:home", &[site, block, axis]) % SPAN as u64) as i64;
        let stop = |leg: u64| (home + spread(seed, "band:stop", &[site, block, axis, leg], REACH)).clamp(0, SPAN - 1);
        let at = if roams { stop(leg) + (stop(leg + 1) - stop(leg)) * gone / LEG as i64 } else { home };
        at as u16
    })
}

impl Row {
    fn doing(&self, b: &Biology, motive: Option<i64>) -> Doing {
        let holds = self.matter / self.count.max(1);
        match self.life {
            Life::Dead => Doing::Dead,
            Life::Dormant => Doing::Dormant,
            Life::Active if b.meal == 0 || b.feed_period == 0 => Doing::Growing,
            Life::Active if motive.is_some_and(|motive| self.mood.at(holds) < motive) => Doing::Searching,
            Life::Active if holds < b.fullness => Doing::Feeding,
            Life::Active => Doing::Resting,
        }
    }
}

impl Simulation {
    pub fn residents_at(&self, site: Id, known: &crate::directing::readings::View) -> Residents {
        let mut result = Residents::default();
        for (&id, &count) in &known.things {
            let Some(e) = self.state.population.get(id) else { continue };
            if !e.alive || e.resident_site() != Some(site) || self.genesis.rules.dormant(e) {
                continue;
            }
            let placed = self.state.spatial_poses.range(id..id.saturating_add(count))
                .filter(|(_, p)| p.site == site && p.arrived == e.arrived).count() as u64;
            result.placed += placed;
            result.unplaced += count - placed;
        }
        result
    }

    pub(crate) fn occupied_stands(&self) -> Option<Vec<(Id, Id, [i64; 3])>> {
        if self.genesis.rules.spatial_templates.as_ref()?.version < crate::spatial::embodiment::RETRY_STANDS
            || !self.places_bands() || !self.tiering() {
            return None;
        }
        Some(self.state.spatial_poses.iter().map(|(&id, p)| (id, p.site, p.pose.at)).collect())
    }

    pub(crate) fn retry_stands(&mut self, before: &[(Id, Id, [i64; 3])], since: Tick) -> Result<()> {
        let mut changed = BTreeSet::new();
        for &(id, site, at) in before {
            if self.state.spatial_poses.get(&id).is_none_or(|p| p.site != site || p.pose.at != at) {
                changed.insert(site);
            }
        }
        let leg = since / LEG != self.state.tick / LEG;
        if !leg && changed.is_empty() { return Ok(()); }
        let here = self.followed();
        if leg { changed.extend(&here); }
        changed.retain(|site| here.contains(site) && !self.state.settled.contains(site));
        if changed.is_empty() { return Ok(()); }
        let missing: BTreeSet<_> = self.state.population.groups.iter().filter_map(|(&id, g)| {
            let site = g.entity.resident_site()?;
            (changed.contains(&site) && g.entity.alive && g.entity.body.is_some()
                && (g.count > 1 || !self.state.spatial_poses.contains_key(&id))).then_some(site)
        }).collect();
        for (site, bands) in self.bands_in(&missing)? {
            self.place_bands(site, &bands);
        }
        Ok(())
    }

    pub(super) fn wake_places(&mut self, sites: &[Id]) -> Result<()> {
        if sites.is_empty() || !self.places_bands() || !self.tiering() {
            return self.unsettle(sites);
        }
        let bands = self.bands_in(&sites.iter().copied().collect())?;
        self.unsettle(sites)?;
        for (site, residents) in bands {
            self.place_bands(site, &residents);
        }
        Ok(())
    }

    pub fn bands_in(&self, sites: &BTreeSet<Id>) -> Result<BTreeMap<Id, Vec<Band>>> {
        if sites.is_empty() || self.genesis.rules.daily.is_none() { return Ok(BTreeMap::new()); }
        let mut cache = Cache { plan: Some(Ok(compile::plan(&self.genesis)?)), ..Default::default() };
        let mut firsts = BTreeMap::<Id, Vec<Id>>::new();
        for (&id, g) in &self.state.population.groups {
            if let Some(site) = g.entity.resident_site().filter(|s| sites.contains(s)) {
                firsts.entry(site).or_default().push(id);
            }
        }
        let mut out = BTreeMap::new();
        for (site, groups) in firsts {
            out.insert(site, self.band_rows(site, &groups, &mut cache)?);
        }
        Ok(out)
    }

    pub fn bands(&mut self, site: Id) -> Result<Vec<Band>> {
        if let Some(why) = self.daily_refusal() {
            return Err(why);
        }
        let mut cache = std::mem::take(&mut self.daily);
        let read = self.banded(site, &mut cache);
        self.daily = cache;
        read
    }

    fn banded(&self, site: Id, cache: &mut Cache) -> Result<Vec<Band>> {
        let firsts: Vec<Id> = self
            .state
            .population
            .groups
            .iter()
            .filter(|(_, g)| g.entity.resident_site() == Some(site))
            .map(|(first, _)| *first)
            .collect();
        self.band_rows(site, &firsts, cache)
    }

    fn band_rows(&self, site: Id, firsts: &[Id], cache: &mut Cache) -> Result<Vec<Band>> {
        let Cache { plan, seen, .. } = cache;
        let Some(Ok(plan)) = plan.as_mut() else { return Err("the world has no daily plan".into()) };
        let now = self.biological_tick();
        let seed = self.genesis.dynamics_seed();
        let mut out = Vec::new();
        for r in rows::read(self, plan, seen, firsts, &NOWHERE, now)? {
            let b = &plan.forms[r.form];
            let doing = r.doing(b, plan.motive);
            let roams = matches!(doing, Doing::Feeding | Doing::Searching | Doing::Resting);
            let end = r.first + r.count;
            let mut first = r.first;
            while first < end {
                let block = first / MEMBERS;
                let count = ((block + 1) * MEMBERS).min(end) - first;
                out.push(Band { first, count, lineage: b.lineage.clone(), at: stands(seed, site, block, now, roams), doing });
                first += count;
            }
        }
        out.sort_by_key(|band| band.first);
        Ok(out)
    }
}
