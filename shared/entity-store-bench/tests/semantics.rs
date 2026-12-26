use std::collections::BTreeMap;

use entity_store_bench::measure::built;
use entity_store_bench::mix::key;
use entity_store_bench::pack::{KindSets, MASS, Plan, generate};
use entity_store_bench::{Key, KindId, Part, Store, WIDEST, with_store};

mod upkeep;

#[derive(Clone, Copy)]
struct Kinds {
    pose: KindId,
    vigor: KindId,
    form: KindId,
    extra: KindId,
    tracked: KindId,
}

impl Kinds {
    fn of(plan: &Plan) -> Self {
        let mut held =
            (0..plan.words.len() as KindId).filter(|kind| *kind != MASS && plan.everywhere[usize::from(*kind)]);
        let pose = held.next().expect("a kind everyone has");
        let vigor = held.next().expect("a second kind everyone has");
        let form = held.next().expect("a third kind everyone has");
        let extra = *plan
            .optional
            .iter()
            .find(|kind| **kind != plan.tracked && plan.words[usize::from(**kind)] == 1)
            .expect("a one-word optional kind");
        Self { pose, vigor, form, extra, tracked: plan.tracked }
    }

    fn core(self, first: i64) -> Vec<Part> {
        let mut parts = vec![
            part(MASS, first),
            part(self.pose, first + 10),
            part(self.vigor, first + 20),
            part(self.form, first + 30),
        ];
        if self.tracked != self.pose {
            parts.push(part(self.tracked, first + 40));
        }
        parts.sort_by_key(|part| part.0);
        parts
    }
}

fn part(kind: KindId, first: i64) -> Part {
    (kind, [first, first + 1, first + 2, first + 3])
}

fn with(mut parts: Vec<Part>, more: Part) -> Vec<Part> {
    parts.push(more);
    parts.sort_by_key(|part| part.0);
    parts
}

fn without(mut parts: Vec<Part>, kind: KindId) -> Vec<Part> {
    parts.retain(|part| part.0 != kind);
    parts
}

fn drained<S: Store>(store: &mut S) -> Vec<Key> {
    let mut changes = Vec::new();
    store.drain_changes(&mut changes);
    changes.sort_unstable();
    changes.dedup();
    changes
}

fn first_word<S: Store>(store: &S, plan: &Plan, key: Key, kind: KindId) -> Option<i64> {
    let mut words = [0i64; WIDEST];
    store.read(key, kind, &mut words[..usize::from(plan.words[usize::from(kind)])]).then_some(words[0])
}

fn tidy_often<S: Store>(store: &mut S) {
    for _ in 0..5 {
        store.tidy();
    }
}

struct Failures {
    about: String,
    found: Vec<String>,
}

impl Failures {
    fn check(&mut self, holds: bool, what: &str) {
        if !holds {
            self.found.push(format!("{}: {what}", self.about));
        }
    }
}

fn kinds_and_changes<S: Store>(store: &mut S, plan: &Plan, failures: &mut Failures) {
    let mut check = |holds: bool, what: &str| failures.check(holds, what);
    let kinds_used = Kinds::of(plan);
    let Kinds { vigor, extra, tracked, .. } = kinds_used;
    let width = usize::from(plan.words[usize::from(tracked)]);
    let (a, b, c, _, gone) = (key(1, 0), key(1, 1), key(2, 0), key(2, 1), key(3, 9));
    let core = |first: i64| kinds_used.core(first);
    store.spawn(a, 0, 1, &core(10));
    store.spawn(b, 0, 1, &with(core(11), part(extra, 51)));
    store.spawn(c, 1, 2, &core(12));
    let changes = drained(store);
    check([a, b, c].iter().all(|key| changes.contains(key)), "a spawn with the tracked kind is reported");
    check(drained(store).is_empty(), "a second drain is empty");
    check(store.len() == 3 && store.contains(a) && !store.contains(gone), "len and contains");
    check(!store.is_empty(), "a store with individuals is not empty");
    check(
        store.site_of(c) == Some(1) && store.group_of(c) == Some(2) && store.site_of(gone).is_none(),
        "site and group",
    );

    let mut out = Vec::new();
    store.set_carrier(b, Some(gone));
    store.carried(gone, &mut out);
    check(store.carrier_of(b).is_none() && out.is_empty(), "an unrealized carrier is no carrier");
    store.set_carrier(b, Some(a));
    store.carried(a, &mut out);
    check(store.carrier_of(b) == Some(a) && out == [b], "a carrier is set and listed");

    let mut word = [0i64];
    check(store.has(b, extra) && !store.has(a, extra) && !store.has(gone, extra), "has");
    check(store.read(b, extra, &mut word) && word[0] == 51, "read");
    store.insert(b, extra, &[77]);
    let mut kinds = Vec::new();
    store.kinds_of(b, &mut kinds);
    check(
        store.read(b, extra, &mut word) && word[0] == 77 && kinds.len() == core(0).len() + 1,
        "an insert over a kind replaces it",
    );
    store.insert(gone, extra, &[1]);
    check(!store.contains(gone), "an insert on an unrealized key does nothing");
    check(store.remove(b, extra) && !store.remove(b, extra), "remove says whether the kind was there");
    check(!store.has(b, extra) && !store.read(b, extra, &mut word), "a removed kind is gone");

    store.insert(a, extra, &[5]);
    let mut seen = Vec::new();
    store.each(vigor, &[extra], |key, words, reads| {
        seen.push((key, reads[0][0]));
        words[0] += 1;
    });
    check(seen == [(a, 5)], "each visits only keys with every kind");
    check(first_word(store, plan, a, vigor) == Some(31), "each writes");
    check(first_word(store, plan, b, vigor) == Some(31), "each leaves the others alone");
    let mut holders = Vec::new();
    store.each_member(extra, |group, key, words| holders.push((group, key, words[0])));
    check(holders == [(1, a, 5)], "each_member visits the holders of a kind");
    drained(store);

    store.each(tracked, &[vigor], |_, words, _| words[0] += 1);
    let changes = drained(store);
    check([a, b, c].iter().all(|key| changes.contains(key)), "a write to the tracked kind is reported");
    check(store.remove(c, tracked) && drained(store).contains(&c), "a removal of the tracked kind is reported");
    store.insert(c, tracked, &[1, 2, 3, 4][..width]);
    check(drained(store).contains(&c), "an insert of the tracked kind is reported");
    check(drained(store).is_empty(), "a drain after no change is empty");
}

fn sites_and_carriers<S: Store>(store: &mut S, plan: &Plan, failures: &mut Failures) {
    let mut check = |holds: bool, what: &str| failures.check(holds, what);
    let kinds_used = Kinds::of(plan);
    let Kinds { vigor, form, .. } = kinds_used;
    let mass = MASS;
    let (a, b, c, _, _) = (key(1, 0), key(1, 1), key(2, 0), key(2, 1), key(3, 9));
    let core = |first: i64| kinds_used.core(first);
    let mut out = Vec::new();
    store.set_site(c, 0);
    out.clear();
    store.keys_in_site(0, &mut out);
    out.sort_unstable();
    check(out == [a, b, c] && store.site_of(c) == Some(0), "set_site moves a key");
    out.clear();
    store.keys_in_site(1, &mut out);
    check(out.is_empty(), "the site it left no longer lists it");
    let mut inside = Vec::new();
    store.each_in_site(0, form, &[mass], |key, _, reads| inside.push((key, reads[0][0])));
    inside.sort_unstable();
    check(inside == [(a, 10), (b, 11), (c, 12)], "each_in_site visits the site");

    let mut held = Vec::new();
    store.each_carried(vigor, vigor, |key, words, carrier| {
        held.push((key, carrier[0]));
        words[0] = 99;
    });
    check(held == [(b, 31)], "each_carried hands the carrier's value");
    check(first_word(store, plan, b, vigor) == Some(99), "each_carried writes the carried");
    check(first_word(store, plan, a, vigor) == Some(31), "each_carried leaves the carrier alone");

    check(store.despawn(a) && !store.despawn(a), "despawn says whether the key was realized");
    check(
        !store.contains(a) && store.carrier_of(b).is_none() && store.len() == 2,
        "a despawned carrier carries nothing",
    );
    check(drained(store).contains(&a), "a despawn is reported");
    check(drained(store).is_empty(), "a drain after a despawn is empty");
    store.spawn(a, 1, 1, &core(10));
    out.clear();
    store.carried(a, &mut out);
    check(
        store.site_of(a) == Some(1) && store.carrier_of(a).is_none() && out.is_empty(),
        "a key can be realized again",
    );
    let mut all = Vec::new();
    store.keys(|key| all.push(key));
    all.sort_unstable();
    check(all == [a, b, c], "keys lists the realized");
}

fn carried_and_emptied<S: Store>(store: &mut S, plan: &Plan, failures: &mut Failures) {
    let mut check = |holds: bool, what: &str| failures.check(holds, what);
    let kinds_used = Kinds::of(plan);
    let Kinds { vigor, tracked, .. } = kinds_used;
    let mass = MASS;
    let (a, b, c, d, gone) = (key(1, 0), key(1, 1), key(2, 0), key(2, 1), key(3, 9));
    let core = |first: i64| kinds_used.core(first);
    let mut out = Vec::new();
    store.spawn(d, 0, 2, &without(core(13), tracked));
    store.set_carrier(b, Some(a));
    store.set_carrier(d, Some(a));
    drained(store);
    let before = [a, b, c].map(|key| first_word(store, plan, key, tracked));
    let mut visited = Vec::new();
    store.each_in_site(0, tracked, &[mass], |key, words, _| {
        visited.push(key);
        words[0] += 1;
    });
    visited.sort_unstable();
    check(visited == [b, c], "each_in_site over the tracked kind visits its holders in the site");
    let changes = drained(store);
    check([b, c].iter().all(|key| changes.contains(key)), "an each_in_site write to the tracked kind is reported");
    let after = [a, b, c].map(|key| first_word(store, plan, key, tracked));
    check(
        after == [before[0], before[1].map(|value| value + 1), before[2].map(|value| value + 1)],
        "each_in_site writes the tracked kind in its site only",
    );
    let mut hauled = Vec::new();
    store.each_carried(tracked, vigor, |key, words, _| {
        hauled.push(key);
        words[0] += 1;
    });
    check(hauled == [b], "each_carried over the tracked kind visits the carried that hold it");
    check(drained(store).contains(&b), "an each_carried write to the tracked kind is reported");
    check(
        first_word(store, plan, b, tracked) == after[1].map(|value| value + 1),
        "each_carried writes the tracked kind",
    );
    check(first_word(store, plan, d, tracked).is_none(), "a kind never given is not there");

    store.set_carrier(b, None);
    out.clear();
    store.carried(a, &mut out);
    check(store.carrier_of(b).is_none() && out == [d], "set_carrier with nobody puts one thing down");
    store.set_carrier(b, None);
    check(store.carrier_of(b).is_none() && store.carrier_of(d) == Some(a), "putting down twice changes nothing");
    store.set_carrier(d, None);
    out.clear();
    store.carried(a, &mut out);
    check(store.carrier_of(d).is_none() && out.is_empty(), "set_carrier with nobody empties the carrier");
    let mut hauled = 0;
    store.each_carried(vigor, vigor, |_, _, _| hauled += 1);
    check(hauled == 0, "each_carried visits nothing once all is put down");
    store.set_carrier(gone, None);
    check(!store.contains(gone) && store.len() == 4, "set_carrier on an unrealized key does nothing");

    drained(store);
    check(store.remove(c, tracked) && store.despawn(c), "a key loses the tracked kind and is despawned");
    check(drained(store).contains(&c), "a removal and a despawn before one drain are reported");
    store.spawn(c, 0, 2, &core(12));

    for key in [a, b, c, d] {
        check(store.despawn(key), "every individual despawns");
    }
    drained(store);
    tidy_often(store);
    check(store.is_empty() && store.len() == 0, "a store emptied is empty");
    store.spawn(a, 0, 1, &core(10));
    check(!store.is_empty() && first_word(store, plan, a, mass) == Some(10), "an emptied store is used again");
}

fn semantics<S: Store>(plan: &Plan) -> Vec<String> {
    let mut failures = Failures { about: format!("{} tracking kind {}", S::NAME, plan.tracked), found: Vec::new() };
    let mut store = S::new(&plan.words, &plan.everywhere, plan.tracked);
    failures.check(store.is_empty() && store.len() == 0, "a new store is empty");
    kinds_and_changes(&mut store, plan, &mut failures);
    sites_and_carriers(&mut store, plan, &mut failures);
    carried_and_emptied(&mut store, plan, &mut failures);
    let mut failed = failures.found;
    failed.extend(
        upkeep::upkeep::<S>(plan).into_iter().map(|what| format!("{} tracking kind {}: {what}", S::NAME, plan.tracked)),
    );
    failed
}

fn plans() -> [Plan; 2] {
    let dense = Plan::resolve(generate(9, KindSets::Individual)).expect("the generated pack resolves");
    assert!(dense.everywhere[usize::from(dense.tracked)], "the pack tracks a kind everyone has");
    let extra = Kinds::of(&dense).extra;
    let few = *dense
        .optional
        .iter()
        .filter(|kind| **kind != extra)
        .max_by_key(|kind| (dense.words[usize::from(**kind)], std::cmp::Reverse(**kind)))
        .expect("a second optional kind");
    let sparse = dense.tracking(&dense.pack.kinds[usize::from(few)].name).expect("the kind is in the pack");
    assert!(!sparse.everywhere[usize::from(sparse.tracked)]);
    [dense, sparse]
}

#[test]
fn every_store_keeps_the_stated_semantics() {
    let mut failed = Vec::new();
    for plan in plans() {
        for store in built() {
            failed.extend(with_store!(store, semantics, &plan).expect("a built store"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

type Model = BTreeMap<Key, Row>;

#[derive(Clone)]
struct Row {
    site: u32,
    group: u32,
    carrier: Option<Key>,
    parts: BTreeMap<KindId, [i64; WIDEST]>,
}
