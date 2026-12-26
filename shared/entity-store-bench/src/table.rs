use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use crate::mix::{Digest, Key, group_of, key, mix3, unit};
use crate::pack::{KindSets, MASS, Plan};
use crate::{KindId, Part, Store, WIDEST};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub waiting: u64,
    pub pool: i64,
    pub next: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: u64,
    pub parts: Vec<Part>,
}

#[derive(Clone, Debug)]
pub struct Arrival {
    pub key: Key,
    pub site: u32,
    pub group: u32,
    pub parts: Vec<Part>,
    pub noted: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Census {
    pub kind_sets: usize,
    pub kinds_mean: f64,
    pub kinds_least: usize,
    pub kinds_most: usize,
    pub carried: u64,
    pub holders: Vec<u64>,
    pub realized: u64,
}

impl Census {
    #[must_use]
    pub fn held(&self, plan: &Plan) -> Vec<(f64, f64)> {
        let mut classes: Vec<(f64, f64, u32)> = Vec::new();
        for (kind, declared) in plan.shares.iter().enumerate() {
            let held = self.holders[kind] as f64 / self.realized.max(1) as f64;
            match classes.iter_mut().find(|class| class.0.total_cmp(declared).is_eq()) {
                Some(class) => {
                    class.1 += held;
                    class.2 += 1;
                }
                None => classes.push((*declared, held, 1)),
            }
        }
        classes.sort_by(|a, b| b.0.total_cmp(&a.0));
        classes.into_iter().map(|(declared, held, kinds)| (declared, held / f64::from(kinds))).collect()
    }
}

pub struct Table<S: Store> {
    pub plan: Plan,
    pub store: S,
    pub groups: Vec<Group>,
    pub notes: BTreeMap<Key, Note>,
    pub away: BTreeMap<u32, Vec<Key>>,
    pub next_note: u64,
    pub sites: u32,
    pub followed: Vec<u32>,
    pub tick: u64,
    pub outcomes: Digest,
    pub outcome_count: u64,
    pub found: Vec<(Key, i64)>,
    pub returned: u64,
    pub matched: u64,
}

const DRAW_SALT: u64 = 0xD2A3;
const GROUP_SALT: u64 = 0x6209;
const VALUE_SALT: u64 = 0x7A1E;
const SHARE_SALT: u64 = 0x54A2;
const HELD_SALT: u64 = 0x4E1F;

impl<S: Store> Table<S> {
    #[must_use]
    pub fn new(plan: Plan, individuals: u64) -> Self {
        let followed = u32::try_from(individuals / u64::from(plan.pack.site_size)).unwrap_or(u32::MAX / 2).max(4);
        let waiting = individuals + 16;
        let pool = waiting.cast_signed() * plan.pack.member_mass;
        let groups = (0..plan.pack.groups).map(|_| Group { waiting, pool, next: 0 }).collect();
        let store = S::new(&plan.words, &plan.everywhere, plan.tracked);
        Self {
            plan,
            store,
            groups,
            notes: BTreeMap::new(),
            away: BTreeMap::new(),
            next_note: 0,
            sites: followed * 2,
            followed: (0..followed).collect(),
            tick: 0,
            outcomes: Digest::default(),
            outcome_count: 0,
            found: Vec::new(),
            returned: 0,
            matched: 0,
        }
    }

    pub fn arrive(&mut self, site: u32, at: u64) -> Arrival {
        let seed = self.plan.pack.seed;
        let hash = mix3(seed ^ DRAW_SALT, self.tick, at);
        let palette = u64::from(self.plan.pack.groups_a_site);
        let groups = self.groups.len() as u64;
        let group = (0..palette + groups)
            .map(|turn| {
                if turn < palette {
                    mix3(seed ^ GROUP_SALT, u64::from(site), (hash % palette + turn) % palette) % groups
                } else {
                    turn - palette
                }
            })
            .find(|group| self.groups[*group as usize].waiting > 0)
            .expect("somebody is waiting") as u32;
        let serial = self.groups[group as usize].next;
        self.groups[group as usize].next += 1;
        self.admit(key(group, serial), site)
    }

    pub fn admit(&mut self, drawn: Key, site: u32) -> Arrival {
        let group = group_of(drawn);
        let account = &mut self.groups[group as usize];
        assert!(account.waiting > 0, "group {group} has nobody waiting");
        let (parts, noted) = if let Some(note) = self.notes.get(&drawn) {
            account.pool -= note.parts[0].1[0];
            (note.parts.clone(), true)
        } else {
            let share = account.pool / account.waiting.cast_signed();
            account.pool -= share;
            let mut parts = fresh_parts(&self.plan, drawn);
            parts[0].1[0] = share;
            (parts, false)
        };
        account.waiting -= 1;
        assert!(parts.windows(2).all(|pair| pair[0].0 < pair[1].0), "{drawn} arrives with its kinds in rising order");
        Arrival { key: drawn, site, group, parts, noted }
    }

    pub fn spawn(&mut self, arrival: &Arrival) {
        self.store.spawn(arrival.key, arrival.site, arrival.group, &arrival.parts);
    }

    pub fn count_returned(&mut self, arrivals: &[Arrival]) {
        for arrival in arrivals.iter().filter(|arrival| arrival.noted) {
            self.returned += 1;
            if self.parts_of(arrival.key) == arrival.parts && self.store.site_of(arrival.key) == Some(arrival.site) {
                self.matched += 1;
            }
        }
    }

    pub fn fold(&mut self, folded: Key, clock: &mut Duration) {
        let noted = self.notes.contains_key(&folded);
        let start = Instant::now();
        let mut carried = Vec::new();
        self.store.carried(folded, &mut carried);
        carried.sort_unstable();
        for object in carried {
            self.store.set_carrier(object, None);
        }
        let kept =
            noted.then(|| (self.parts_of(folded), self.store.site_of(folded).expect("a realized key has a site")));
        let mut mass = [0i64];
        assert!(self.store.read(folded, MASS, &mut mass), "{folded} has no mass");
        assert!(self.store.despawn(folded), "{folded} was not realized");
        *clock += start.elapsed();
        if let Some((parts, site)) = kept {
            self.notes.get_mut(&folded).expect("checked").parts = parts;
            self.away.entry(site).or_default().push(folded);
        }
        let account = &mut self.groups[group_of(folded) as usize];
        account.pool += mass[0];
        account.waiting += 1;
    }

    pub fn note(&mut self, noted: Key, clock: &mut Duration) {
        if !self.notes.contains_key(&noted) {
            let start = Instant::now();
            let parts = self.parts_of(noted);
            *clock += start.elapsed();
            self.notes.insert(noted, Note { id: self.next_note, parts });
            self.next_note += 1;
        }
    }

    #[must_use]
    pub fn parts_of(&self, of: Key) -> Vec<Part> {
        let mut kinds = Vec::new();
        self.store.kinds_of(of, &mut kinds);
        kinds.sort_unstable();
        kinds
            .into_iter()
            .map(|kind| {
                let mut value = [0i64; WIDEST];
                let words = usize::from(self.plan.words[usize::from(kind)]);
                assert!(self.store.read(of, kind, &mut value[..words]), "{of} lost kind {kind}");
                (kind, value)
            })
            .collect()
    }

    #[must_use]
    pub fn sorted_keys(&self) -> Vec<Key> {
        let mut keys = Vec::with_capacity(self.store.len());
        self.store.keys(|found| keys.push(found));
        keys.sort_unstable();
        keys
    }

    #[must_use]
    pub fn mass(&self) -> i128 {
        let mut realized = 0i128;
        self.store.each_member(MASS, |_, _, words| realized += i128::from(words[0]));
        realized + self.groups.iter().map(|group| i128::from(group.pool)).sum::<i128>()
    }

    #[must_use]
    pub fn members(&self) -> u64 {
        self.store.len() as u64 + self.groups.iter().map(|group| group.waiting).sum::<u64>()
    }

    #[must_use]
    pub fn census(&self) -> Census {
        let mut sets = BTreeSet::new();
        let mut kinds = Vec::new();
        let mut census =
            Census { kinds_least: usize::MAX, holders: vec![0; self.plan.words.len()], ..Census::default() };
        let mut total = 0usize;
        let mut keys = Vec::with_capacity(self.store.len());
        self.store.keys(|found| keys.push(found));
        for found in &keys {
            kinds.clear();
            self.store.kinds_of(*found, &mut kinds);
            sets.insert(kinds.iter().fold(0u64, |set, kind| set | 1 << kind));
            total += kinds.len();
            census.kinds_most = census.kinds_most.max(kinds.len());
            census.kinds_least = census.kinds_least.min(kinds.len());
            kinds.iter().for_each(|kind| census.holders[usize::from(*kind)] += 1);
            census.carried += u64::from(self.store.carrier_of(*found).is_some());
        }
        census.kind_sets = sets.len();
        census.realized = keys.len() as u64;
        census.kinds_mean = total as f64 / keys.len().max(1) as f64;
        census
    }

    #[must_use]
    pub fn members_agree(&self) -> bool {
        let keys = self.sorted_keys();
        let mut holders: Vec<Vec<Key>> = vec![Vec::new(); self.plan.words.len()];
        let mut kinds = Vec::new();
        for found in &keys {
            kinds.clear();
            self.store.kinds_of(*found, &mut kinds);
            for kind in &kinds {
                holders[usize::from(*kind)].push(*found);
                if !self.store.has(*found, *kind) {
                    return false;
                }
            }
        }
        (0..self.plan.words.len()).all(|kind| {
            let mut seen = Vec::with_capacity(holders[kind].len());
            self.store.each_member(kind as KindId, |_, found, _| seen.push(found));
            seen.sort_unstable();
            seen == holders[kind]
        }) && holders[usize::from(MASS)].len() == self.store.len()
    }

    #[must_use]
    pub fn digest(&self) -> Digest {
        let mut digest = Digest::default();
        for found in self.sorted_keys() {
            digest.push(found);
            digest.push(u64::from(self.store.site_of(found).expect("a realized key has a site")));
            digest.push(u64::from(self.store.group_of(found).expect("a realized key has a group")));
            digest.push(self.store.carrier_of(found).unwrap_or(u64::MAX));
            for (kind, value) in self.parts_of(found) {
                digest.push(u64::from(kind));
                for word in &value[..usize::from(self.plan.words[usize::from(kind)])] {
                    digest.push_signed(*word);
                }
            }
        }
        for group in &self.groups {
            digest.push(group.waiting);
            digest.push_signed(group.pool);
            digest.push(group.next);
        }
        for (noted, note) in &self.notes {
            digest.push(*noted);
            digest.push(note.id);
            for (kind, value) in &note.parts {
                digest.push(u64::from(*kind));
                value.iter().for_each(|word| digest.push_signed(*word));
            }
        }
        for site in &self.followed {
            digest.push(u64::from(*site));
        }
        for (site, keys) in &self.away {
            digest.push(u64::from(*site));
            keys.iter().for_each(|found| digest.push(*found));
        }
        digest
    }

    pub fn collect_site(&mut self, site: u32, clock: &mut Duration) -> Vec<Key> {
        let mut keys = Vec::new();
        let start = Instant::now();
        self.store.keys_in_site(site, &mut keys);
        *clock += start.elapsed();
        keys.sort_unstable();
        for found in &keys {
            self.fold(*found, clock);
        }
        keys
    }

    #[must_use]
    pub fn held_by_harness(&self) -> u64 {
        let before = crate::measure::heap_bytes();
        let copy = (self.notes.clone(), self.away.clone());
        let held = crate::measure::heap_bytes().zip(before).map_or(0, |(with, without)| with.saturating_sub(without));
        drop(copy);
        held
    }

    pub fn returning(&mut self, site: u32, most: usize) -> Vec<Arrival> {
        let mut waiting = self.away.remove(&site).unwrap_or_default();
        waiting.sort_unstable();
        let rest = waiting.split_off(most.min(waiting.len()));
        if !rest.is_empty() {
            self.away.insert(site, rest);
        }
        waiting.into_iter().map(|back| self.admit(back, site)).collect()
    }

    pub fn readmit(&mut self, site: u32, keys: &[Key]) -> Vec<Arrival> {
        if let Some(waiting) = self.away.get_mut(&site) {
            waiting.retain(|found| keys.binary_search(found).is_err());
            if waiting.is_empty() {
                self.away.remove(&site);
            }
        }
        keys.iter().map(|back| self.admit(*back, site)).collect()
    }

    #[must_use]
    pub fn noted_in(&self, site: u32) -> usize {
        let mut keys = Vec::new();
        self.store.keys_in_site(site, &mut keys);
        keys.iter().filter(|found| self.notes.contains_key(found)).count()
    }
}

#[must_use]
pub fn fresh_parts(plan: &Plan, of: Key) -> Vec<Part> {
    let seed = plan.pack.seed;
    let source = match plan.pack.kind_sets {
        KindSets::Individual => of,
        KindSets::Group => u64::from(group_of(of)),
    };
    let palette: &[KindId] = &plan.palettes[group_of(of) as usize];
    let most = plan.pack.most_kinds - palette.len();
    let mut wanted: Vec<(f64, KindId, bool)> = plan
        .shares
        .iter()
        .enumerate()
        .map(|(at, share)| {
            let draw = unit(mix3(seed ^ SHARE_SALT, source, at as u64));
            (draw, at as KindId, draw < *share && !palette.contains(&(at as KindId)))
        })
        .collect();
    let have = wanted.iter().filter(|entry| entry.2).count();
    if have < plan.pack.least_kinds {
        let mut spare: Vec<usize> =
            (0..wanted.len()).filter(|at| !wanted[*at].2 && !palette.contains(&(*at as KindId))).collect();
        spare.sort_by(|a, b| wanted[*a].0.total_cmp(&wanted[*b].0).then(a.cmp(b)));
        for at in spare.into_iter().take(plan.pack.least_kinds - have) {
            wanted[at].2 = true;
        }
    } else if have > most {
        let mut extra: Vec<usize> = (0..wanted.len()).filter(|at| wanted[*at].2 && !plan.everywhere[*at]).collect();
        extra.sort_by(|a, b| wanted[*b].0.total_cmp(&wanted[*a].0).then(b.cmp(a)));
        for at in extra.into_iter().take(have - most) {
            wanted[at].2 = false;
        }
    }
    for kind in palette {
        wanted[usize::from(*kind)].2 = mix3(seed ^ HELD_SALT, of, u64::from(*kind)) & 1 == 1;
    }
    wanted
        .into_iter()
        .filter(|entry| entry.2)
        .map(|(_, kind, _)| (kind, fresh_value(plan, of, kind)))
        .collect()
}

#[must_use]
pub fn fresh_value(plan: &Plan, of: Key, kind: KindId) -> [i64; WIDEST] {
    let mut value = [0i64; WIDEST];
    for (word, slot) in value.iter_mut().enumerate().take(usize::from(plan.words[usize::from(kind)])) {
        *slot = (mix3(plan.pack.seed ^ VALUE_SALT, of, u64::from(kind) << 8 | word as u64) & 0xFFFF).cast_signed();
    }
    value
}
