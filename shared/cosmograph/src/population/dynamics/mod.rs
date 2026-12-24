//! Places nobody is watching settle once a day on the world's own cohorts
//! and site stocks; watched places stay on the minute scheduler.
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
mod commit;
mod compile;
mod day;
mod hosting;
mod merge;
mod rows;
#[cfg(test)]
mod tests;

pub(crate) static NOWHERE: BTreeSet<Id> = BTreeSet::new();

/// The founding's daily settlement. Absent, every place runs on the minute scheduler.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Daily {
    /// Ticks between settlements: 1,440 is a day at the one-minute tick.
    pub day: Tick,
    /// The most groups a settled place keeps; the closest in age merge past it.
    pub groups: u32,
    /// Members of a line at a place that feeding cannot find. The rules hide nobody, so nought.
    pub refuge: u64,
    /// Food at which an eater gets half its ask, in thousandths of the ask. Nought: every
    /// turn at the table bites while food stands, as the rules have it.
    pub search: u32,
}

impl Default for Daily {
    fn default() -> Self {
        Self { day: 1440, groups: 48, refuge: 0, search: 0 }
    }
}

impl Daily {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.day == 0 || self.groups == 0 {
            return Err("daily settlement needs a day and a group cap".into());
        }
        Ok(())
    }
}

/// What the settlements have done since the simulation was built. Derived, not saved.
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
    pub starved: u64,
    pub moved: u64,
    pub sown: u64,
    pub woke: u64,
    pub recycled: u64,
    pub merged: u64,
    pub over_cap: u64,
    /// Members a hosted stock entered, and the tissue hosted stocks took from bodies.
    pub entered: u64,
    pub drained: u64,
    pub released: u64,
    /// Places handed back to the minute scheduler because the day could not read a body there.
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
    /// The sample body's lit canopy and the canopy of a full rate: that share of its turns fix.
    fixing: (u64, u64),
    full: u64,
    /// How the canopy is read, when a fixing share gates the process: projected, and its budget.
    canopy: Option<(bool, u32)>,
}

/// A gate that closes once enough active members of the named lines stand in the place.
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
    /// Its line keeps a reserve beside its tissue.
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
    birth: Option<Key>,
    /// The place condition that scatters its young next door, a chance in a hundred.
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
    /// Which of fixing, trading and waking wait for a habitable place: [produce, exchange, wake].
    needs_habitable: [bool; 3],
    tuned: Tick,
    exchange: Tick,
    takes_dung: Tick,
    dung_cap: u64,
    leaves_dung: bool,
    rot: Tick,
    /// Ticks between its line's decision turns; one when the line decides every tick.
    decides: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ground {
    soil: [u64; 4],
    owed: [u64; 4],
    light: u64,
    dung: u64,
}

/// A member's mood as the rules' needs give it: what its body shows whatever it holds, and
/// the weight of each need that presses while it holds less than a threshold.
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

/// What one cohort's body says of it, kept while the body is unchanged.
#[derive(Clone, Debug)]
pub(super) struct Seen {
    body: Weak<Entity>,
    form: usize,
    life: Life,
    held: u64,
    room: u64,
    /// The share of a member's tissue one bite reaches, as a ratio.
    bite: [u64; 2],
    /// Its lit canopy at each holding of tissue; none when no canopy gates its fixing.
    lit: Option<Arc<Canopy>>,
    mood: Mood,
    /// The body apart from what it holds and when it was born. Like bodies join freely;
    /// its line and branch are the kind no join crosses.
    bare: Arc<Entity>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Plan {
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
    /// The mood below which a member may cross to a neighbouring place; none when the rules hold no move.
    motive: Option<i64>,
    /// The rules' moves, in the order the scheduler weighs them.
    moves: Vec<compile::Move>,
    /// The canopy curve of each body as laid out, by what a canopy and a lay read of it.
    canopies: BTreeMap<compile::Laid, Arc<Canopy>>,
}

#[derive(Clone, Debug, Default)]
pub struct Cache {
    plan: Option<std::result::Result<Plan, String>>,
    seen: HashMap<usize, Seen>,
    tally: Tally,
    /// Why each place the day could not read stayed on the minute scheduler at the last boundary.
    unread: BTreeMap<Id, String>,
}

impl Simulation {
    /// Why this world's places cannot settle by the day, if they cannot.
    pub fn daily_refusal(&mut self) -> Option<String> {
        self.genesis.rules.daily?;
        let genesis = Arc::clone(&self.genesis);
        self.daily.plan.get_or_insert_with(|| compile::plan(&genesis)).as_ref().err().cloned()
    }

    pub fn daily_tally(&self) -> Tally {
        self.daily.tally
    }

    /// The places the last day boundary left on the minute scheduler unread, and why.
    pub fn daily_unread(&self) -> &BTreeMap<Id, String> {
        &self.daily.unread
    }

    /// What the day has read so far: one line per body shape met and per food link among them.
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
        let day = self.genesis.rules.daily?.day.max(1);
        let since = now.saturating_sub(self.genesis.started);
        now.checked_add(day - since % day)
    }

    /// The places someone is following, as far as the cheap indices say: where a followed
    /// or posed life stands, and what an open window examines or pins.
    fn followed(&self) -> BTreeSet<Id> {
        let s = &self.state;
        let mut ids: BTreeSet<Id> = s.roots.clone();
        ids.extend(self.attention_roots());
        ids.extend(s.attention.buffered(s.tick));
        ids.extend(s.released.iter().filter(|(_, until)| **until > s.tick).map(|(id, _)| *id));
        let mut places: BTreeSet<Id> = s.spatial_poses.values().map(|r| r.site).collect();
        places.extend(ids.iter().filter_map(|id| s.population.get(*id)?.resident_site()));
        places.extend(s.attention.places(&s.locations));
        places
    }

    /// The places that stay on the minute scheduler: followed ones, and those holding an
    /// authored, directing or participant body.
    fn minute_places(&self) -> BTreeSet<Id> {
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

    /// Nothing is left for the minute scheduler: every place is settled and nobody is on the road.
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

    /// The last day boundary at or before now.
    fn day_began(&self, daily: Daily) -> Tick {
        let now = self.state.tick;
        now - now.saturating_sub(self.genesis.started) % daily.day.max(1)
    }

    /// A settled place someone began to follow goes back to the minute scheduler.
    pub(crate) fn release_watched(&mut self) -> Result<()> {
        if self.state.settled.is_empty() {
            return Ok(());
        }
        // A particular life that walked in takes the place off the day as surely as a follower.
        let turned: Vec<Id> = self.minute_places().intersection(&self.state.settled).copied().collect();
        self.leave_day(&turned)
    }

    /// Places leave the day: each is settled for the part of the day it has stood, then its
    /// groups become bodies holding their own shares.
    fn leave_day(&mut self, places: &[Id]) -> Result<()> {
        let Some(daily) = self.genesis.rules.daily.filter(|_| !places.is_empty()) else { return Ok(()) };
        let from = self.day_began(daily);
        let mut cache = std::mem::take(&mut self.daily);
        let done = self.step_places(daily, places, from, &mut cache);
        self.daily = cache;
        done?;
        let left: Vec<Id> = places.iter().copied().filter(|site| self.state.settled.contains(site)).collect();
        self.daily.tally.released += left.len() as u64;
        self.unsettle(&left)
    }

    /// At a day boundary: the settled places step one day, watched ones leave, and every
    /// unwatched place the day can read is settled from here on. At the world's first tick
    /// places are only admitted.
    pub(crate) fn settle_day(&mut self) -> Result<()> {
        let Some(daily) = self.genesis.rules.daily else { return Ok(()) };
        let Some(since) = self.state.tick.checked_sub(self.genesis.started) else { return Ok(()) };
        if since % daily.day.max(1) != 0 || self.daily_refusal().is_some() {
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
        }
        let watched = self.minute_places();
        let turned: Vec<Id> = watched.intersection(&self.state.settled).copied().collect();
        cache.tally.released += turned.len() as u64;
        let done = done.and_then(|()| self.unsettle(&turned)).and_then(|()| self.admit_places(&watched, &mut cache));
        self.daily = cache;
        done?;
        debug_assert_eq!(self.matter(), self.conserved, "a day's settlement moved matter in or out of the world");
        Ok(())
    }
}
