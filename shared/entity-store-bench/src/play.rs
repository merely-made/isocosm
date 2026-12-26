use std::time::{Duration, Instant};

use crate::mix::{Key, chosen, group_of, mix, mix3, unit};
use crate::pack::Via;
use crate::script::Scripts;
use crate::table::{Arrival, Table, fresh_value};
use crate::{KindId, Store};

const SELECT_SALT: u64 = 0x5E1E;
const NOTE_SALT: u64 = 0x407E;
const KIND_SALT: u64 = 0x61D5;
const CARRY_SALT: u64 = 0xCA22;
const HELD_SALT: u64 = 0x4E1D;
const PLACE_SALT: u64 = 0x91AC;
const OBJECT_SALT: u64 = 0x0B1E;
const TURN_SALT: u64 = 0x7C2B;
const ENTER_SALT: u64 = 0xE27E;
const OBJECT_SHARE: f64 = 0.2;
pub const CARRIED_ON_ARRIVAL: f64 = 0.5;

#[must_use]
pub fn carried_once_settled(rates: &crate::pack::Rates) -> f64 {
    let arriving = rates.fold + rates.turnover;
    (rates.carry + arriving * CARRIED_ON_ARRIVAL) / (rates.fold + 2.0 * rates.carry + arriving)
}

#[derive(Clone, Debug, Default)]
pub struct Times {
    pub steps: Vec<Duration>,
    pub rows: Vec<u64>,
    pub gather: Duration,
    pub vm: Duration,
    pub scatter: Duration,
    pub select: Duration,
    pub note: Duration,
    pub kinds: Duration,
    pub relations: Duration,
    pub fold: Duration,
    pub collect: Duration,
    pub realize: Duration,
    pub realize_links: Duration,
    pub draw: Duration,
    pub track: Duration,
    pub tidy: Duration,
    pub samples: Vec<f64>,
    pub ticks: u64,
    pub noted: u64,
    pub kind_changes: u64,
    pub relation_changes: u64,
    pub folded: u64,
    pub collected: u64,
    pub realized: u64,
    pub realize_linked: u64,
    pub drawn: u64,
    pub tracked: u64,
    pub turned: u64,
}

impl Times {
    #[must_use]
    pub fn sized(steps: usize) -> Self {
        Self { steps: vec![Duration::ZERO; steps], rows: vec![0; steps], ..Self::default() }
    }

    #[must_use]
    pub fn store(&self) -> Duration {
        self.steps.iter().sum::<Duration>()
            + self.note
            + self.kinds
            + self.relations
            + self.fold
            + self.collect
            + self.realize
            + self.realize_links
            + self.draw
            + self.track
            + self.tidy
    }
}

#[must_use]
pub fn is_object(seed: u64, of: Key) -> bool {
    chosen(mix(seed ^ OBJECT_SALT, of), OBJECT_SHARE)
}

impl<S: Store> Table<S> {
    fn carriers_in(&self, site: u32, near: &mut Vec<Key>) {
        let seed = self.plan.pack.seed;
        near.clear();
        self.store.keys_in_site(site, near);
        near.retain(|found| !is_object(seed, *found));
        near.sort_unstable();
    }

    pub fn settle(
        &mut self,
        arrivals: &[Arrival],
        (salt, share): (u64, f64),
        spawn: &mut Duration,
        relations: &mut Duration,
    ) -> u64 {
        let start = Instant::now();
        for arrival in arrivals {
            self.spawn(arrival);
        }
        *spawn += start.elapsed();
        self.count_returned(arrivals);
        let seed = self.plan.pack.seed;
        let mut near = Vec::new();
        let mut listed = None;
        let mut carried = 0;
        for arrival in arrivals {
            if !is_object(seed, arrival.key) || !chosen(mix3(seed ^ HELD_SALT, salt, arrival.key), share) {
                continue;
            }
            if listed != Some(arrival.site) {
                self.carriers_in(arrival.site, &mut near);
                listed = Some(arrival.site);
            }
            if near.is_empty() {
                continue;
            }
            let carrier = near[(mix3(seed ^ CARRY_SALT, salt, arrival.key) % near.len() as u64) as usize];
            let start = Instant::now();
            self.store.set_carrier(arrival.key, Some(carrier));
            *relations += start.elapsed();
            carried += 1;
        }
        carried
    }

    fn relocate(&mut self, moved: Key) -> bool {
        if self.store.carrier_of(moved).is_some() {
            return false;
        }
        let site = self.store.site_of(moved).expect("a realized key has a site");
        let at = self.followed.binary_search(&site).expect("a realized key is in a followed site");
        let count = self.followed.len();
        let step = if mix3(self.plan.pack.seed ^ SELECT_SALT, moved, self.tick) & 1 == 0 { 1 } else { count - 1 };
        let next = self.followed[(at + step) % count];
        self.store.set_site(moved, next);
        let mut carried = Vec::new();
        self.store.carried(moved, &mut carried);
        carried.sort_unstable();
        for object in carried {
            self.store.set_site(object, next);
        }
        true
    }

    fn change_carrier(&mut self, object: Key, near: &mut Vec<Key>, relations: &mut Duration) -> bool {
        let seed = self.plan.pack.seed;
        if !is_object(seed, object) {
            return false;
        }
        let carrier = if self.store.carrier_of(object).is_some() {
            None
        } else {
            self.carriers_in(self.store.site_of(object).expect("a realized key has a site"), near);
            if near.is_empty() {
                return false;
            }
            Some(near[(mix3(seed ^ CARRY_SALT, self.tick, object) % near.len() as u64) as usize])
        };
        let start = Instant::now();
        self.store.set_carrier(object, carrier);
        *relations += start.elapsed();
        true
    }

    fn kind_change(&self, changed: Key, kinds: &mut Vec<KindId>) -> Option<(KindId, bool)> {
        let pack = &self.plan.pack;
        kinds.clear();
        self.store.kinds_of(changed, kinds);
        let have = kinds.iter().fold(0u64, |set, kind| set | 1 << kind);
        let can_gain = kinds.len() < pack.most_kinds;
        let can_lose = kinds.len() > pack.least_kinds;
        let hash = mix3(pack.seed ^ KIND_SALT, self.tick, changed);
        let optional = &self.plan.optional;
        if pack.palette > 0 {
            let palette = &self.plan.palettes[group_of(changed) as usize];
            let kind = *palette.get((hash % palette.len().max(1) as u64) as usize)?;
            let present = have >> kind & 1 == 1;
            return (if present { can_lose } else { can_gain }).then_some((kind, !present));
        }
        let weight = |kind: KindId| {
            let share = self.plan.shares[usize::from(kind)];
            match (have >> kind & 1 == 1, can_lose, can_gain) {
                (true, true, _) => 1.0 - share,
                (false, _, true) => share,
                _ => 0.0,
            }
        };
        let total: f64 = optional.iter().map(|kind| weight(*kind)).sum();
        let mut mark = unit(hash) * total;
        let mut last = None;
        for kind in optional {
            let here = weight(*kind);
            if here > 0.0 {
                last = Some((*kind, have >> *kind & 1 == 0));
                if mark < here {
                    return last;
                }
                mark -= here;
            }
        }
        last
    }
}

struct Picks {
    fold: Vec<Key>,
    kinds: Vec<Key>,
    relocate: Vec<Key>,
    carry: Vec<Key>,
    note: Vec<Key>,
    changes: Vec<(Key, KindId, Option<[i64; crate::WIDEST]>)>,
}

fn select<S: Store>(table: &Table<S>) -> Picks {
    let rates = table.plan.pack.rates;
    let seed = table.plan.pack.seed;
    let tick = table.tick;
    let fold = rates.fold;
    let kinds = fold + rates.kind_change;
    let relocate = kinds + rates.relocate;
    let carry = relocate + rates.carry;
    let mut picks = Picks {
        fold: Vec::new(),
        kinds: Vec::new(),
        relocate: Vec::new(),
        carry: Vec::new(),
        note: Vec::new(),
        changes: Vec::new(),
    };
    table.store.keys(|found| {
        let roll = unit(mix3(seed ^ SELECT_SALT, tick, found));
        if roll < fold {
            picks.fold.push(found);
        } else if roll < kinds {
            picks.kinds.push(found);
        } else if roll < relocate {
            picks.relocate.push(found);
        } else if roll < carry {
            picks.carry.push(found);
        }
        if chosen(mix3(seed ^ NOTE_SALT, tick, found), rates.note) {
            picks.note.push(found);
        }
    });
    for list in [&mut picks.fold, &mut picks.kinds, &mut picks.relocate, &mut picks.carry, &mut picks.note] {
        list.sort_unstable();
    }
    let mut kinds = Vec::new();
    for changed in &picks.kinds {
        if let Some((kind, gain)) = table.kind_change(*changed, &mut kinds) {
            picks.changes.push((*changed, kind, gain.then(|| fresh_value(&table.plan, *changed, kind))));
        }
    }
    picks
}

fn timed<T>(into: &mut Duration, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = work();
    *into += start.elapsed();
    result
}

fn turn_sites<S: Store>(table: &mut Table<S>, times: &mut Times, at: &mut u64) {
    let seed = table.plan.pack.seed;
    let rate = table.plan.pack.rates.turnover;
    let tick = table.tick;
    let leaving: Vec<u32> = table
        .followed
        .iter()
        .copied()
        .filter(|site| chosen(mix3(seed ^ TURN_SALT, tick, u64::from(*site)), rate))
        .collect();
    for site in leaving {
        let free: Vec<u32> = (0..table.sites).filter(|other| table.followed.binary_search(other).is_err()).collect();
        if free.is_empty() {
            break;
        }
        let entering = free[(mix3(seed ^ ENTER_SALT, tick, u64::from(site)) % free.len() as u64) as usize];
        let keys = table.collect_site(site, &mut times.collect);
        times.collected += keys.len() as u64;
        let place = table.followed.binary_search(&site).expect("a leaving site is followed");
        table.followed.remove(place);
        let place = table.followed.binary_search(&entering).expect_err("an entering site is not followed");
        table.followed.insert(place, entering);
        let mut arrivals = table.returning(entering, keys.len());
        while arrivals.len() < keys.len() {
            *at += 1;
            arrivals.push(table.arrive(entering, *at));
        }
        times.realized += arrivals.len() as u64;
        times.realize_linked +=
            table.settle(&arrivals, (tick, CARRIED_ON_ARRIVAL), &mut times.realize, &mut times.realize_links);
        times.turned += 1;
    }
}

pub fn tick<S: Store>(
    table: &mut Table<S>,
    scripts: &mut Scripts,
    times: &mut Times,
    changes: &mut Vec<Key>,
) -> Result<(), String> {
    table.tick += 1;
    let seed = table.plan.pack.seed;
    let before = times.store();
    times.steps.resize(table.plan.steps.len(), Duration::ZERO);
    times.rows.resize(table.plan.steps.len(), 0);
    for at in 0..table.plan.steps.len() {
        let rows = if table.plan.steps[at].via == Via::Each && scripts.has(at) {
            scripts.run_each(table, at, times)?
        } else {
            crate::process::run_native(table, at, &mut times.steps[at])
        };
        times.rows[at] += rows;
    }
    let picks = timed(&mut times.select, || select(table));
    picks.note.iter().for_each(|noted| table.note(*noted, &mut times.note));
    times.noted += picks.note.len() as u64;
    timed(&mut times.kinds, || {
        for (changed, kind, gained) in &picks.changes {
            if let Some(value) = gained {
                table.store.insert(*changed, *kind, &value[..usize::from(table.plan.words[usize::from(*kind)])]);
            } else {
                table.store.remove(*changed, *kind);
            }
        }
    });
    times.kind_changes += picks.changes.len() as u64;
    times.relation_changes +=
        timed(&mut times.relations, || picks.relocate.iter().filter(|moved| table.relocate(**moved)).count()) as u64;
    let mut near = Vec::new();
    for object in &picks.carry {
        times.relation_changes += u64::from(table.change_carrier(*object, &mut near, &mut times.relations));
    }
    picks.fold.iter().for_each(|folded| table.fold(*folded, &mut times.fold));
    times.folded += picks.fold.len() as u64;
    let mut at = 0;
    turn_sites(table, times, &mut at);
    let arrivals: Vec<Arrival> = (0..picks.fold.len())
        .map(|_| {
            at += 1;
            let place = mix3(seed ^ PLACE_SALT, table.tick, at) % table.followed.len() as u64;
            table.arrive(table.followed[place as usize], at)
        })
        .collect();
    times.drawn += arrivals.len() as u64;
    times.relation_changes +=
        table.settle(&arrivals, (table.tick, CARRIED_ON_ARRIVAL), &mut times.draw, &mut times.relations);
    changes.clear();
    timed(&mut times.track, || table.store.drain_changes(changes));
    timed(&mut times.tidy, || table.store.tidy());
    changes.sort_unstable();
    changes.dedup();
    times.tracked += changes.len() as u64;
    times.ticks += 1;
    times.samples.push((times.store() - before).as_secs_f64() * 1000.0);
    Ok(())
}
