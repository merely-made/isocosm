use crate::{
    Result, anatomy, ecology,
    population::{Cohort, Pool},
    rules::{Aging, Binding, Effect, Process, Query, Rules},
    schema::{Entity, Id, Key, Lineage, Method, Site, Tick},
    simulation::{Genesis, Simulation},
};
use allocate::{Claims, fraction, mix, reached, share};
use compile::Canopy;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{Arc, Weak},
};

mod allocate;
mod bands;
mod bodies;
mod clock;
mod commit;
mod compile;
mod day;
mod hosting;
mod merge;
mod rings;
mod rows;
#[cfg(test)]
mod tests;

pub use bands::{Band, Doing, Residents};
pub use clock::Clock;
pub use rings::{Ring, SiteTier};

pub(crate) static NOWHERE: BTreeSet<Id> = BTreeSet::new();

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Daily {
    pub day: Tick,
    pub groups: u32,
    pub refuge: u64,
    pub search: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rings: Vec<Ring>,
}

impl Default for Daily {
    fn default() -> Self {
        Self { day: 1440, groups: 64, refuge: 0, search: 0, rings: vec![Ring { hops: 2, step: 60 }] }
    }
}

impl Daily {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.day == 0 || self.groups == 0 {
            return Err("daily settlement needs a day and a group cap".into());
        }
        rings::validate(self.day, &self.rings)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tally {
    pub days: u64,
    pub places: u64,
    pub groups: u64,
    pub asked: u64,
    pub eaten: u64,
    pub fixed: u64,
    pub births: u64,
    pub deaths: u64,
    pub killed_by_wounds: u64,
    pub starved: u64,
    pub hits: u64,
    pub healing: u64,
    pub upkeep: u64,
    pub provisioned: u64,
    pub missed: u64,
    pub moved: u64,
    pub sown: u64,
    pub woke: u64,
    pub recycled: u64,
    pub merged: u64,
    pub over_cap: u64,
    pub entered: u64,
    pub drained: u64,
    pub released: u64,
    pub ringed: u64,
    pub refused: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Life {
    Active,
    Dormant,
    Dead,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Uptake {
    light: u64,
    cost: [u64; 4],
    fixing: (u64, u64),
    full: u64,
    canopy: Option<(bool, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Crowd {
    among: Arc<BTreeSet<Key>>,
    amount: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Biology {
    lineage: Key,
    line: u64,
    tissue: Key,
    reserve: bool,
    held: u64,
    upkeep: u64,
    upkeep_period: Tick,
    feed_period: Tick,
    feed_paced: bool,
    meal: u64,
    fullness: u64,
    gate: u64,
    child: u64,
    brood: u32,
    birth: Option<Key>,
    scatter: Option<Key>,
    birth_period: Tick,
    breeds_below: Option<Crowd>,
    maturity: Tick,
    semelparous: bool,
    seed: bool,
    wake: u64,
    wake_period: Tick,
    wakes_below: Option<Crowd>,
    resting_period: Tick,
    lifespan: Tick,
    hazard_start: Tick,
    hazard: u64,
    hazard_period: Tick,
    aging: Option<Aging>,
    production_period: Tick,
    production: Uptake,
    trade: Uptake,
    needs_habitable: [bool; 3],
    tuned: Tick,
    exchange: Tick,
    takes_dung: Tick,
    dung_cap: u64,
    leaves_dung: bool,
    rot: Tick,
    decides: Tick,
    cells: u64,
    limb: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ground {
    soil: [u64; 4],
    owed: [u64; 4],
    light: u64,
    dung: u64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Mood {
    base: i64,
    below: Arc<[(u64, i64)]>,
}

impl Mood {
    fn at(&self, holds: u64) -> i64 {
        self.below.iter().filter(|(below, _)| holds < *below).fold(self.base, |mood, (_, weight)| mood.saturating_add(*weight))
    }
}

#[derive(Clone, Debug)]
pub(super) struct Seen {
    body: Weak<Entity>,
    form: usize,
    life: Life,
    held: u64,
    room: u64,
    bite: [u64; 2],
    lit: Option<Arc<Canopy>>,
    mood: Mood,
    bare: Arc<Entity>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Plan {
    hazard: Option<day::Hazard>,
    rest: bool,
    sunlight: u64,
    sun_every: Tick,
    light_limit: u64,
    clocks: Vec<(Key, i64, Tick)>,
    dung_rot: Option<(Tick, u64)>,
    rot: [u64; 2],
    sorts: Vec<(usize, u64, Tick)>,
    forms: Vec<Biology>,
    samples: Vec<Arc<Entity>>,
    index: BTreeMap<compile::FormKey, usize>,
    links: BTreeMap<(usize, usize), [u64; 2]>,
    partners: BTreeMap<(usize, usize), bool>,
    harms: BTreeMap<(usize, usize), [Option<crate::mosaic::ports::admission::Cause>; 2]>,
    motive: Option<i64>,
    moves: Vec<compile::Move>,
    canopies: BTreeMap<compile::Laid, Arc<Canopy>>,
}

#[derive(Clone, Debug, Default)]
pub struct Cache {
    plan: Option<std::result::Result<Plan, String>>,
    seen: HashMap<usize, Seen>,
    tally: Tally,
    unread: BTreeMap<Id, String>,
}

impl Simulation {
    pub fn daily_refusal(&mut self) -> Option<String> {
        self.genesis.rules.daily.as_ref()?;
        let genesis = Arc::clone(&self.genesis);
        self.daily.plan.get_or_insert_with(|| compile::plan(&genesis)).as_ref().err().cloned()
    }

    pub fn daily_tally(&self) -> Tally {
        self.daily.tally
    }

    pub fn daily_unread(&self) -> &BTreeMap<Id, String> {
        &self.daily.unread
    }

    pub fn daily_readout(&self) -> Vec<String> {
        let Some(Ok(plan)) = &self.daily.plan else { return Vec::new() };
        let mut out: Vec<String> = plan.forms.iter().enumerate().map(|(i, b)| format!("{i}: {b:?}")).collect();
        let fed = plan.links.iter().filter(|(_, weights)| **weights != [0, 0]);
        out.extend(fed.map(|((eater, food), [live, dead])| format!("{eater} eats {food}: living {live}, dead {dead}")));
        out
    }

    pub fn settled_places(&self) -> &BTreeSet<Id> {
        &self.state.settled
    }

    pub(crate) fn settles(&self, e: &Entity) -> bool {
        let settled = &self.state.settled;
        !settled.is_empty() && e.resident_site().is_some_and(|s| settled.contains(&s))
    }

    pub(crate) fn next_settlement(&self, now: Tick) -> Option<Tick> {
        let day = self.genesis.rules.daily.as_ref()?.day.max(1);
        let since = now.saturating_sub(self.genesis.started);
        now.checked_add(day - since % day)
    }

    fn followed(&self) -> BTreeSet<Id> {
        let s = &self.state;
        let mut ids: BTreeSet<Id> = s.roots.clone();
        ids.extend(self.attention_roots());
        ids.extend(s.attention.buffered(s.tick));
        ids.extend(s.released.iter().filter(|(_, until)| **until > s.tick).map(|(id, _)| *id));
        let mut places = BTreeSet::new();
        if self.places_bands() {
            ids.extend(s.relations.iter().filter(|r| r.kind == crate::directing::PLAYS).map(|r| r.object));
        } else {
            places.extend(s.spatial_poses.values().map(|r| r.site));
        }
        places.extend(ids.iter().filter_map(|id| s.population.get(*id)?.resident_site()));
        places.extend(s.attention.places(&s.locations));
        places
    }

    pub(crate) fn minute_places(&self) -> BTreeSet<Id> {
        let mut places = self.followed();
        for g in self.state.population.groups.values() {
            let e = &g.entity;
            let particular = e.authored.is_some() || matches!(e.method, Method::Normative) || crate::directing::is_participant(e);
            if particular && e.alive
                && let Some(site) = e.resident_site()
            {
                places.insert(site);
            }
        }
        places
    }

    pub(crate) fn quiet(&mut self) -> bool {
        if self.genesis.rules.daily.is_none() || self.state.settled.len() != self.state.sites.len()
            || self.state.settled.is_empty()
        {
            return false;
        }
        self.refresh_attention();
        self.minute_places().is_empty()
            && self.state.population.groups.values().all(|g| g.entity.journey.is_none())
    }

    fn day_began(&self, daily: &Daily) -> Tick {
        let now = self.state.tick;
        now - now.saturating_sub(self.genesis.started) % daily.day.max(1)
    }

    pub(crate) fn release_watched(&mut self) -> Result<()> {
        if self.daily_running() == Some(false) || self.state.settled.is_empty() {
            return Ok(());
        }
        let turned: Vec<Id> = self.minute_places().intersection(&self.state.settled).copied().collect();
        self.leave_day(&turned)
    }

    pub(crate) fn preview_wake(&self, site: Id) -> Result<Self> {
        let mut view = self.clone();
        if view.state.settled.contains(&site) {
            view.leave_day(&[site])?;
        }
        Ok(view)
    }

    fn leave_day(&mut self, places: &[Id]) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let Some(daily) = genesis.rules.daily.as_ref().filter(|_| !places.is_empty()) else { return Ok(()) };
        let from = self.day_began(daily);
        let mut cache = std::mem::take(&mut self.daily);
        let done = self.step_places(daily, places, from, &mut cache);
        self.daily = cache;
        done?;
        let left: Vec<Id> = places.iter().copied().filter(|site| self.state.settled.contains(site)).collect();
        self.daily.tally.released += left.len() as u64;
        self.wake_places(&left)
    }

    pub(crate) fn settle_day(&mut self) -> Result<()> {
        let genesis = Arc::clone(&self.genesis);
        let Some(daily) = &genesis.rules.daily else { return Ok(()) };
        let Some(since) = self.state.tick.checked_sub(self.genesis.started) else { return Ok(()) };
        if since % daily.day.max(1) != 0 {
            return self.settle_rings(daily, since);
        }
        if self.daily_refusal().is_some() {
            return Ok(());
        }
        let _span = crate::profile::Span::new("daily.settle");
        let places: Vec<Id> = self.state.settled.iter().copied().collect();
        let mut cache = std::mem::take(&mut self.daily);
        cache.unread.clear();
        let mut done = Ok(());
        if since > 0 {
            done = self.step_places(daily, &places, self.state.tick - daily.day.max(1), &mut cache);
            cache.tally.days += 1;
            self.state.through.clear();
        }
        let watched = self.minute_places();
        if since == 0 {
            for site in &watched {
                self.seat_founders(*site);
            }
        }
        let turned: Vec<Id> = watched.intersection(&self.state.settled).copied().collect();
        cache.tally.released += turned.len() as u64;
        let done = done.and_then(|()| self.wake_places(&turned)).and_then(|()| self.admit_places(&watched, true, &mut cache));
        self.daily = cache;
        done?;
        debug_assert_eq!(self.matter(), self.conserved, "a day's settlement moved matter in or out of the world");
        Ok(())
    }
}
