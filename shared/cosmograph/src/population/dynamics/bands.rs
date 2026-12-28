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
