use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::mix::Key;
use crate::pack::{KindSets, Plan, Via};
use crate::play::{Times, carried_once_settled, tick};
use crate::script::Scripts;
use crate::table::{Arrival, Census, Table};
use crate::{Store, WIDEST};

#[cfg(target_os = "macos")]
#[must_use]
pub fn heap_bytes() -> Option<u64> {
    let mut statistics = std::mem::MaybeUninit::<libc::malloc_statistics_t>::zeroed();
    unsafe { libc::malloc_zone_statistics(std::ptr::null_mut(), statistics.as_mut_ptr()) };
    Some(unsafe { statistics.assume_init() }.size_in_use as u64)
}

#[cfg(not(target_os = "macos"))]
#[must_use]
pub fn heap_bytes() -> Option<u64> {
    None
}

#[cfg(target_os = "macos")]
#[must_use]
pub fn footprint_bytes() -> Option<u64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v2>::zeroed();
    let pid = libc::c_int::try_from(std::process::id()).ok()?;
    if unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, usage.as_mut_ptr().cast()) } != 0 {
        return None;
    }
    Some(unsafe { usage.assume_init() }.ri_phys_footprint)
}

#[cfg(all(unix, not(target_os = "macos")))]
#[must_use]
pub fn footprint_bytes() -> Option<u64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) } != 0 {
        return None;
    }
    u64::try_from(unsafe { usage.assume_init() }.ru_maxrss).ok().map(|peak| peak * 1024)
}

#[cfg(not(unix))]
#[must_use]
pub fn footprint_bytes() -> Option<u64> {
    None
}

#[derive(Clone, Debug, Serialize)]
pub struct StepTime {
    pub name: String,
    pub via: Via,
    pub scripted: bool,
    pub milliseconds_a_tick: f64,
    pub rows_a_tick: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Mark {
    pub tick: u64,
    pub store_milliseconds: f64,
    pub heap_bytes_an_individual: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Share {
    pub declared: f64,
    pub held_at_start: f64,
    pub held_at_end: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Parts {
    pub native_each: f64,
    pub scripted_gather: f64,
    pub scripted_scatter: f64,
    pub site: f64,
    pub carried: f64,
    pub members: f64,
    pub note: f64,
    pub kind_change: f64,
    pub relation_change: f64,
    pub fold: f64,
    pub collect: f64,
    pub realize: f64,
    pub realize_links: f64,
    pub draw: f64,
    pub track: f64,
    pub tidy: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    pub store: String,
    pub kinds: String,
    pub relations: String,
    pub tracking: String,
    pub kind_sets_from: String,
    pub tracked_kind: String,
    pub individuals: u64,
    pub realized_at_start: u64,
    pub realized_at_end: u64,
    pub followed_sites: u32,
    pub ticks_asked: u64,
    pub ticks: u64,
    pub warm_ticks: u64,
    pub scripted: bool,
    pub checked: bool,
    pub stopped: String,
    pub populate_seconds: f64,
    pub spawns_a_second_at_start: f64,
    pub heap_bytes_an_individual_at_start: Option<f64>,
    pub heap_bytes_an_individual_at_end: Option<f64>,
    pub footprint_bytes_an_individual_at_start: Option<f64>,
    pub footprint_bytes_an_individual_at_end: Option<f64>,
    pub store_milliseconds_a_tick: f64,
    pub store_milliseconds_mean: f64,
    pub store_milliseconds_first_quarter: f64,
    pub store_milliseconds_last_quarter: f64,
    pub store_milliseconds_slowest_tick: f64,
    pub script_milliseconds_a_tick: f64,
    pub select_milliseconds_a_tick: f64,
    pub kind_changes_a_second: f64,
    pub relation_changes_a_second: f64,
    pub folds_a_second: f64,
    pub spawns_a_second: f64,
    pub collect_site_milliseconds: f64,
    pub realize_site_milliseconds: f64,
    pub tracked_a_tick: f64,
    pub differing_a_tick: Option<f64>,
    pub kind_sets_at_start: usize,
    pub kind_sets_at_end: usize,
    pub kinds_mean_at_start: f64,
    pub kinds_mean_at_end: f64,
    pub kinds_least_at_end: usize,
    pub kinds_most_at_end: usize,
    pub carried_at_start: u64,
    pub carried_at_end: u64,
    pub noted: u64,
    pub notes_returned: u64,
    pub notes_matched: u64,
    pub sites_turned: u64,
    pub mass_conserved: Option<bool>,
    pub members_conserved: Option<bool>,
    pub site_comes_back: Option<bool>,
    pub members_agree: Option<bool>,
    pub tracking_complete: Option<bool>,
    pub outcomes: u64,
    pub outcome_digest: String,
    pub state_digest: String,
    pub parts: Parts,
    pub shares: Vec<Share>,
    pub marks: Vec<Mark>,
    pub steps: Vec<StepTime>,
}

const MARKS: [u64; 9] = [25, 50, 100, 200, 400, 800, 1600, 3200, 6400];

fn milliseconds(time: Duration, ticks: u64) -> f64 {
    time.as_secs_f64() * 1000.0 / ticks.max(1) as f64
}

fn a_second(count: u64, time: Duration) -> f64 {
    if time.is_zero() { 0.0 } else { count as f64 / time.as_secs_f64() }
}

fn each_of(count: u64, bytes: Option<u64>, before: Option<u64>, less: u64) -> Option<f64> {
    let grown = bytes?.saturating_sub(before?).saturating_sub(less);
    Some(grown as f64 / count.max(1) as f64)
}

fn median(samples: &[f64]) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.0)
}

#[derive(Clone, Debug, Default)]
pub struct Run {
    pub individuals: u64,
    pub ticks: u64,
    pub warm: u64,
    pub scripted: bool,
    pub checked: bool,
    pub budget: Option<Duration>,
    pub heap_limit: Option<u64>,
}

impl Run {
    fn over(&self, clock: &Instant) -> Option<&'static str> {
        if self.budget.is_some_and(|budget| clock.elapsed() > budget) {
            return Some("out of time");
        }
        self.heap_limit.zip(heap_bytes()).is_some_and(|(limit, held)| held > limit).then_some("out of memory")
    }
}

#[must_use]
pub fn tracked_values<S: Store>(table: &Table<S>) -> BTreeMap<Key, [i64; WIDEST]> {
    let width = usize::from(table.plan.words[usize::from(table.plan.tracked)]);
    table
        .sorted_keys()
        .into_iter()
        .filter_map(|key| {
            let mut value = [0i64; WIDEST];
            table.store.read(key, table.plan.tracked, &mut value[..width]).then_some((key, value))
        })
        .collect()
}

pub fn play<S: Store>(plan: &Plan, run: &Run) -> Result<Report, String> {
    let heap_before = heap_bytes();
    let footprint_before = footprint_bytes();
    let clock = Instant::now();
    let mut table = Table::<S>::new(plan.clone(), run.individuals);
    let mass = table.mass();
    let members = table.members();
    let mut report = opening::<S>(plan, run, table.followed.len());

    let (spawn, stop) = populate(&mut table, run, &clock);
    report.populate_seconds = clock.elapsed().as_secs_f64();
    report.realized_at_start = table.store.len() as u64;
    report.realized_at_end = report.realized_at_start;
    report.spawns_a_second_at_start = a_second(report.realized_at_start, spawn);
    let mut changes: Vec<Key> = Vec::new();
    table.store.drain_changes(&mut changes);
    changes = Vec::new();
    report.heap_bytes_an_individual_at_start = each_of(report.realized_at_start, heap_bytes(), heap_before, 0);
    report.footprint_bytes_an_individual_at_start =
        each_of(report.realized_at_start, footprint_bytes(), footprint_before, 0);
    if let Some(reason) = stop {
        report.stopped = format!("{reason} while populating");
        return Ok(report);
    }
    let start = table.census();

    let before_scripts = heap_bytes();
    let mut scripts = Scripts::load(plan, run.scripted)?;
    let scripts_held = heap_bytes().zip(before_scripts).map_or(0, |(with, without)| with.saturating_sub(without));
    let weighs = !report.scripted && !run.checked;
    let mut mirror = run.checked.then(|| tracked_values(&table));
    let mut complete = true;
    let mut differing = 0u64;
    let mut times = Times::sized(plan.steps.len());
    let mut warming = Times::sized(plan.steps.len());
    let mut marked = 0;
    for turn in 0..run.warm + run.ticks {
        let measured = turn >= run.warm;
        tick(&mut table, &mut scripts, if measured { &mut times } else { &mut warming }, &mut changes)?;
        if let Some(before) = mirror.as_mut() {
            let (unlike, reported) = differences(before, tracked_values(&table), &changes);
            differing += if measured { unlike } else { 0 };
            complete &= reported;
        }
        let stop = run.over(&clock).filter(|_| turn + 1 < run.warm + run.ticks);
        let last = turn + 1 == run.warm + run.ticks || stop.is_some();
        if measured && (MARKS.contains(&times.ticks) || last) {
            let heap = weighs
                .then(|| {
                    let listed = (changes.capacity() * size_of::<Key>()) as u64;
                    let held = table.held_by_harness() + scripts_held + listed;
                    each_of(table.store.len() as u64, heap_bytes(), heap_before, held)
                })
                .flatten();
            report.marks.push(Mark {
                tick: times.ticks,
                store_milliseconds: median(&times.samples[marked..]),
                heap_bytes_an_individual: heap,
            });
            marked = times.samples.len();
        }
        if let Some(reason) = stop {
            report.stopped = format!("{reason} after {} of {} ticks", turn + 1, run.warm + run.ticks);
            break;
        }
    }
    report.ticks = times.ticks;
    shape(&mut report, plan, &start, &table.census());
    report.realized_at_end = table.store.len() as u64;
    let mass_after_ticks = table.mass() == mass;
    let members_after_ticks = table.members() == members;
    report.members_agree = run.checked.then(|| table.members_agree());
    report.tracking_complete = run.checked.then_some(complete);
    report.state_digest = if run.checked { format!("{:016x}", table.digest().0) } else { String::new() };
    report.differing_a_tick = run.checked.then(|| differing as f64 / times.ticks.max(1) as f64);

    let has_script: Vec<bool> = (0..plan.steps.len()).map(|at| scripts.has(at)).collect();
    drop(scripts);
    drop(changes);
    drop(mirror);
    let held = table.held_by_harness();
    report.heap_bytes_an_individual_at_end = each_of(report.realized_at_end, heap_bytes(), heap_before, held);
    report.footprint_bytes_an_individual_at_end =
        each_of(report.realized_at_end, footprint_bytes(), footprint_before, 0);

    report.site_comes_back = Some(site_comes_back(&mut table));
    report.mass_conserved = Some(mass_after_ticks && table.mass() == mass);
    report.members_conserved = Some(members_after_ticks && table.members() == members);

    timings(&mut report, plan, &times, &has_script);
    report.noted = table.notes.len() as u64;
    report.notes_returned = table.returned;
    report.notes_matched = table.matched;
    report.outcomes = table.outcome_count;
    report.outcome_digest = format!("{:016x}", table.outcomes.0);
    Ok(report)
}

fn opening<S: Store>(plan: &Plan, run: &Run, followed_sites: usize) -> Report {
    Report {
        store: S::NAME.into(),
        kinds: S::KINDS.into(),
        relations: S::RELATIONS.into(),
        tracking: S::TRACKING.into(),
        kind_sets_from: if plan.pack.kind_sets == KindSets::Group { "group" } else { "individual" }.into(),
        tracked_kind: plan.pack.tracked.clone(),
        individuals: run.individuals,
        followed_sites: followed_sites as u32,
        ticks_asked: run.ticks,
        warm_ticks: run.warm,
        scripted: run.scripted && cfg!(feature = "script"),
        checked: run.checked,
        ..Report::default()
    }
}

fn populate<S: Store>(table: &mut Table<S>, run: &Run, clock: &Instant) -> (Duration, Option<&'static str>) {
    let mut spawn = Duration::ZERO;
    let mut relations = Duration::ZERO;
    let carried = carried_once_settled(&table.plan.pack.rates);
    let followed = table.followed.clone();
    let each = run.individuals / followed.len() as u64;
    let extra = run.individuals % followed.len() as u64;
    let mut at = 0;
    for (index, site) in followed.iter().enumerate() {
        let count = each + u64::from((index as u64) < extra);
        let arrivals: Vec<Arrival> = (0..count)
            .map(|_| {
                at += 1;
                table.arrive(*site, at)
            })
            .collect();
        table.settle(&arrivals, (0, carried), &mut spawn, &mut relations);
        if let Some(reason) = run.over(clock).filter(|_| at < run.individuals) {
            return (spawn, Some(reason));
        }
    }
    (spawn, None)
}

fn differences(
    before: &mut BTreeMap<Key, [i64; WIDEST]>,
    after: BTreeMap<Key, [i64; WIDEST]>,
    changes: &[Key],
) -> (u64, bool) {
    let reported: BTreeSet<Key> = changes.iter().copied().collect();
    let changed = before.iter().filter(|(key, value)| after.get(key) != Some(value)).map(|(key, _)| key);
    let unlike: Vec<&Key> = changed.chain(after.keys().filter(|key| !before.contains_key(key))).collect();
    let found = (unlike.len() as u64, unlike.iter().all(|key| reported.contains(key)));
    *before = after;
    found
}

fn shape(report: &mut Report, plan: &Plan, start: &Census, end: &Census) {
    report.kind_sets_at_start = start.kind_sets;
    report.kinds_mean_at_start = start.kinds_mean;
    report.carried_at_start = start.carried;
    report.kind_sets_at_end = end.kind_sets;
    report.kinds_mean_at_end = end.kinds_mean;
    report.kinds_least_at_end = end.kinds_least;
    report.kinds_most_at_end = end.kinds_most;
    report.carried_at_end = end.carried;
    report.shares = start
        .held(plan)
        .into_iter()
        .zip(end.held(plan))
        .map(|((declared, held_at_start), (_, held_at_end))| Share { declared, held_at_start, held_at_end })
        .collect();
}

fn timings(report: &mut Report, plan: &Plan, times: &Times, has_script: &[bool]) {
    let ticks = times.ticks;
    let class = |via: Via, scripted: bool| {
        let total: Duration = (0..plan.steps.len())
            .filter(|at| plan.steps[*at].via == via && has_script[*at] == scripted)
            .map(|at| times.steps[at])
            .sum();
        milliseconds(total, ticks)
    };
    let quarter = (times.samples.len() / 4).max(1).min(times.samples.len());
    report.store_milliseconds_a_tick = median(&times.samples);
    report.store_milliseconds_mean = times.samples.iter().sum::<f64>() / times.samples.len().max(1) as f64;
    report.store_milliseconds_first_quarter = median(&times.samples[..quarter]);
    report.store_milliseconds_last_quarter = median(&times.samples[times.samples.len() - quarter..]);
    report.store_milliseconds_slowest_tick = times.samples.iter().copied().fold(0.0, f64::max);
    report.script_milliseconds_a_tick = milliseconds(times.vm, ticks);
    report.select_milliseconds_a_tick = milliseconds(times.select, ticks);
    report.kind_changes_a_second = a_second(times.kind_changes, times.kinds);
    report.relation_changes_a_second = a_second(times.relation_changes, times.relations);
    report.folds_a_second = a_second(times.folded + times.collected, times.fold + times.collect);
    report.spawns_a_second = a_second(times.drawn + times.realized, times.draw + times.realize);
    report.collect_site_milliseconds = milliseconds(times.collect, times.turned);
    report.realize_site_milliseconds = milliseconds(times.realize + times.realize_links, times.turned);
    report.tracked_a_tick = times.tracked as f64 / ticks.max(1) as f64;
    report.sites_turned = times.turned;
    report.parts = Parts {
        native_each: class(Via::Each, false),
        scripted_gather: milliseconds(times.gather, ticks),
        scripted_scatter: milliseconds(times.scatter, ticks),
        site: class(Via::Site, false),
        carried: class(Via::Carried, false),
        members: class(Via::Members, false),
        note: milliseconds(times.note, ticks),
        kind_change: milliseconds(times.kinds, ticks),
        relation_change: milliseconds(times.relations, ticks),
        fold: milliseconds(times.fold, ticks),
        collect: milliseconds(times.collect, ticks),
        realize: milliseconds(times.realize, ticks),
        realize_links: milliseconds(times.realize_links, ticks),
        draw: milliseconds(times.draw, ticks),
        track: milliseconds(times.track, ticks),
        tidy: milliseconds(times.tidy, ticks),
    };
    report.steps = (0..plan.steps.len())
        .map(|at| StepTime {
            name: plan.steps[at].name.clone(),
            via: plan.steps[at].via,
            scripted: has_script[at],
            milliseconds_a_tick: milliseconds(times.steps[at], ticks),
            rows_a_tick: times.rows[at] as f64 / ticks.max(1) as f64,
        })
        .collect();
}

fn site_comes_back<S: Store>(table: &mut Table<S>) -> bool {
    let site = *followed_site_with_most_notes(table);
    let mut unclocked = Duration::ZERO;
    let keys = table.collect_site(site, &mut unclocked);
    let arrivals = table.readmit(site, &keys);
    for arrival in &arrivals {
        table.spawn(arrival);
    }
    table.count_returned(&arrivals);
    let mut back = Vec::new();
    table.store.keys_in_site(site, &mut back);
    back.sort_unstable();
    back == keys
}

fn followed_site_with_most_notes<S: Store>(table: &Table<S>) -> &u32 {
    table
        .followed
        .iter()
        .max_by_key(|site| (table.noted_in(**site), std::cmp::Reverse(**site)))
        .expect("at least one site is followed")
}

#[macro_export]
macro_rules! with_store {
    ($name:expr, $call:ident, $($argument:expr),*) => {
        match $name {
            "maps" => Some($call::<$crate::stores::maps::Maps>($($argument),*)),
            "paged" => Some($call::<$crate::stores::paged::Paged>($($argument),*)),
            #[cfg(feature = "hecs")]
            "hecs" => Some($call::<$crate::stores::hecs::Hecs>($($argument),*)),
            #[cfg(feature = "shipyard")]
            "shipyard" => Some($call::<$crate::stores::shipyard::Shipyard>($($argument),*)),
            #[cfg(feature = "bevy")]
            "bevy" => Some($call::<$crate::stores::bevy::Bevy<false>>($($argument),*)),
            #[cfg(feature = "bevy")]
            "bevy-sparse" => Some($call::<$crate::stores::bevy::Bevy<true>>($($argument),*)),
            #[cfg(feature = "edict")]
            "edict" => Some($call::<$crate::stores::edict::Edict>($($argument),*)),
            #[cfg(feature = "flecs")]
            "flecs" => Some($call::<$crate::stores::flecs::Flecs<false, true>>($($argument),*)),
            #[cfg(feature = "flecs")]
            "flecs-sparse" => Some($call::<$crate::stores::flecs::Flecs<true, true>>($($argument),*)),
            #[cfg(feature = "flecs")]
            "flecs-no-sweep" => Some($call::<$crate::stores::flecs::Flecs<false, false>>($($argument),*)),
            _ => None,
        }
    };
}

#[must_use]
pub fn built() -> Vec<&'static str> {
    let mut names = vec!["maps", "paged"];
    if cfg!(feature = "hecs") {
        names.push("hecs");
    }
    if cfg!(feature = "shipyard") {
        names.push("shipyard");
    }
    if cfg!(feature = "bevy") {
        names.extend(["bevy", "bevy-sparse"]);
    }
    if cfg!(feature = "edict") {
        names.push("edict");
    }
    if cfg!(feature = "flecs") {
        names.extend(["flecs", "flecs-sparse", "flecs-no-sweep"]);
    }
    names
}
