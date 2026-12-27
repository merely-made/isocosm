use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ring {
    pub hops: u32,
    pub step: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SiteTier {
    Minute,
    Ring(usize),
    Day,
}

pub(super) fn validate(day: Tick, rings: &[Ring]) -> Result<()> {
    let (mut hops, mut step) = (0, 1);
    for ring in rings {
        if ring.hops <= hops {
            return Err("each ring of settled places reaches further than the one inside it".into());
        }
        if ring.step < step || !day.is_multiple_of(ring.step) {
            return Err("a ring's step divides the day and is no shorter than the step inside it".into());
        }
        (hops, step) = (ring.hops, ring.step);
    }
    Ok(())
}

impl Simulation {
    pub fn site_tiers(&self) -> BTreeMap<Id, SiteTier> {
        let ringed = self.genesis.rules.daily.as_ref().map(|d| self.ringed(&d.rings)).unwrap_or_default();
        self.state.sites.keys().map(|&site| {
            let tier = if self.state.settled.contains(&site) {
                ringed.get(&site).map_or(SiteTier::Day, |&ring| SiteTier::Ring(ring))
            } else { SiteTier::Minute };
            (site, tier)
        }).collect()
    }

    pub fn site_tier(&self, site: Id) -> Option<SiteTier> {
        if !self.state.sites.contains_key(&site) {
            return None;
        }
        if !self.state.settled.contains(&site) {
            return Some(SiteTier::Minute);
        }
        let rings = &self.genesis.rules.daily.as_ref()?.rings;
        Some(self.ringed(rings).get(&site).map_or(SiteTier::Day, |ring| SiteTier::Ring(*ring)))
    }

    pub(super) fn ringed(&self, rings: &[Ring]) -> BTreeMap<Id, usize> {
        let mut out = BTreeMap::new();
        let mut edge: Vec<Id> = self.followed().into_iter().collect();
        let mut seen: BTreeSet<Id> = edge.iter().copied().collect();
        let mut hop = 0;
        for (at, ring) in rings.iter().enumerate() {
            while hop < ring.hops && !edge.is_empty() {
                hop += 1;
                let mut next = Vec::new();
                for route in edge.iter().filter_map(|site| self.state.sites.get(site)).flat_map(|s| &s.routes) {
                    if self.state.sites.contains_key(&route.to) && seen.insert(route.to) {
                        out.insert(route.to, at);
                        next.push(route.to);
                    }
                }
                edge = next;
            }
        }
        out
    }

    pub(super) fn settle_rings(&mut self, daily: &Daily, since: Tick) -> Result<()> {
        let turning = |ring: &Ring| since.is_multiple_of(ring.step);
        if !daily.rings.iter().any(turning) || self.daily_refusal().is_some() {
            return Ok(());
        }
        let _span = crate::profile::Span::new("daily.rings");
        let ringed = self.ringed(&daily.rings);
        let places: Vec<Id> = ringed
            .into_iter()
            .filter(|(site, ring)| turning(&daily.rings[*ring]) && self.state.settled.contains(site))
            .map(|(site, _)| site)
            .collect();
        let watched = self.minute_places();
        let from = self.day_began(daily);
        let mut cache = std::mem::take(&mut self.daily);
        cache.tally.ringed += places.len() as u64;
        let done = self
            .step_places(daily, &places, from, &mut cache)
            .and_then(|()| self.admit_places(&watched, false, &mut cache));
        self.daily = cache;
        done?;
        debug_assert_eq!(self.matter(), self.conserved, "a ring's settlement moved matter in or out of the world");
        Ok(())
    }
}
