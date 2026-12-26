use std::collections::BTreeMap;

use entity_store_bench::mix::key;
use entity_store_bench::pack::{MASS, Plan};
use entity_store_bench::{Key, KindId, Part, Store, WIDEST};

use super::{Kinds, Model, Row, drained, part, tidy_often};

const SITES: u32 = 3;
const A_SITE: u64 = 6;

fn id(at: u64) -> Key {
    key(1 + (at % 3) as u32, at)
}

fn original(plan: &Plan, kinds: Kinds, other: KindId) -> Model {
    (0..u64::from(SITES) * A_SITE)
        .map(|at| {
            let first = 100 * (at as i64 + 1);
            let mut parts = kinds.core(first);
            if at & 1 == 1 {
                parts.push(part(kinds.extra, first + 50));
            }
            if at & 2 == 2 {
                parts.push(part(other, first + 60));
            }
            if !plan.everywhere[usize::from(kinds.tracked)] && at % A_SITE == 5 {
                parts.retain(|part| part.0 != kinds.tracked);
            }
            let parts = parts
                .into_iter()
                .map(|(kind, mut value)| {
                    value[usize::from(plan.words[usize::from(kind)])..].fill(0);
                    (kind, value)
                })
                .collect();
            let carrier = match at % A_SITE {
                1 | 3 => Some(id(at - at % A_SITE)),
                4 => Some(id(at - 2)),
                _ => None,
            };
            (id(at), Row { site: (at / A_SITE) as u32, group: 1 + (at % 3) as u32, carrier, parts })
        })
        .collect()
}

fn spawn<S: Store>(store: &mut S, rows: &Model, keys: &[Key]) {
    for key in keys {
        let row = &rows[key];
        let parts: Vec<Part> = row.parts.iter().map(|(kind, value)| (*kind, *value)).collect();
        store.spawn(*key, row.site, row.group, &parts);
    }
    for key in keys {
        if let Some(carrier) = rows[key].carrier {
            store.set_carrier(*key, Some(carrier));
        }
    }
}

fn sorted(mut keys: Vec<Key>) -> Vec<Key> {
    keys.sort_unstable();
    keys
}

fn disagreement<S: Store>(store: &S, plan: &Plan, model: &Model, known: &[Key]) -> Option<String> {
    if store.len() != model.len() || store.is_empty() != model.is_empty() {
        return Some(format!("len {} and is_empty against {}", store.len(), model.len()));
    }
    let mut listed = Vec::new();
    store.keys(|key| listed.push(key));
    if sorted(listed) != model.keys().copied().collect::<Vec<_>>() {
        return Some("keys".into());
    }
    for key in known {
        let row = model.get(key);
        if store.contains(*key) != row.is_some()
            || store.site_of(*key) != row.map(|row| row.site)
            || store.group_of(*key) != row.map(|row| row.group)
        {
            return Some(format!("contains, site_of or group_of {key}"));
        }
        if store.carrier_of(*key) != row.and_then(|row| row.carrier) {
            return Some(format!("carrier_of {key} is {:?}", store.carrier_of(*key)));
        }
        let mut objects = Vec::new();
        store.carried(*key, &mut objects);
        let wanted: Vec<Key> =
            model.iter().filter(|(_, other)| other.carrier == Some(*key)).map(|(other, _)| *other).collect();
        if sorted(objects) != wanted {
            return Some(format!("carried by {key}"));
        }
        let mut kinds = Vec::new();
        store.kinds_of(*key, &mut kinds);
        kinds.sort_unstable();
        if kinds != row.map_or_else(Vec::new, |row| row.parts.keys().copied().collect()) {
            return Some(format!("kinds_of {key} is {kinds:?}"));
        }
        for kind in 0..plan.words.len() as KindId {
            let width = usize::from(plan.words[usize::from(kind)]);
            let value = row.and_then(|row| row.parts.get(&kind));
            if store.has(*key, kind) != value.is_some() {
                return Some(format!("has {key} kind {kind}"));
            }
            let mut words = [0i64; WIDEST];
            let found = store.read(*key, kind, &mut words[..width]);
            if found != value.is_some() || value.is_some_and(|value| value[..width] != words[..width]) {
                return Some(format!("read {key} kind {kind} is {found} {words:?} against {value:?}"));
            }
        }
    }
    for site in 0..SITES {
        let mut there = Vec::new();
        store.keys_in_site(site, &mut there);
        let wanted: Vec<Key> = model.iter().filter(|(_, row)| row.site == site).map(|(key, _)| *key).collect();
        if sorted(there) != wanted {
            return Some(format!("keys_in_site {site}"));
        }
    }
    for kind in 0..plan.words.len() as KindId {
        let mut members = Vec::new();
        store.each_member(kind, |group, key, words| members.push((key, group, words[0])));
        members.sort_unstable();
        let wanted: Vec<(Key, u32, i64)> = model
            .iter()
            .filter_map(|(key, row)| row.parts.get(&kind).map(|value| (*key, row.group, value[0])))
            .collect();
        if members != wanted {
            return Some(format!("each_member of kind {kind}"));
        }
    }
    None
}

fn holding(model: &Model, kinds: &[KindId], site: Option<u32>) -> Vec<Key> {
    model
        .iter()
        .filter(|(_, row)| site.is_none_or(|site| row.site == site))
        .filter(|(_, row)| kinds.iter().all(|kind| row.parts.contains_key(kind)))
        .map(|(key, _)| *key)
        .collect()
}

fn advance(model: &mut Model, keys: &[Key], kind: KindId) {
    for key in keys {
        model.get_mut(key).expect("a held key").parts.get_mut(&kind).expect("a held kind")[0] += 1;
    }
}

fn walk<S: Store>(store: &mut S, model: &mut Model, site: Option<u32>, write: KindId, read: KindId) -> Option<String> {
    let wanted = holding(model, &[write, read], site);
    let mut visited = Vec::new();
    let mut wrong_reads = false;
    let mut visit = |key: Key, words: &mut [i64], reads: &[&[i64]; 3]| {
        visited.push(key);
        wrong_reads |= model.get(&key).and_then(|row| row.parts.get(&read)).is_none_or(|value| value[0] != reads[0][0]);
        words[0] += 1;
    };
    match site {
        Some(site) => store.each_in_site(site, write, &[read], &mut visit),
        None => store.each(write, &[read], &mut visit),
    }
    let visited = sorted(visited);
    let wrong = visited != wanted || wrong_reads;
    advance(model, &wanted, write);
    wrong.then(|| format!("walking site {site:?} writing {write} reading {read}: {visited:?} against {wanted:?}"))
}

fn haul<S: Store>(store: &mut S, model: &mut Model, write: KindId, held: KindId) -> Option<String> {
    let wanted: Vec<Key> = model
        .iter()
        .filter(|(_, row)| row.parts.contains_key(&write))
        .filter(|(_, row)| row.carrier.is_some_and(|carrier| model[&carrier].parts.contains_key(&held)))
        .map(|(key, _)| *key)
        .collect();
    let mut visited = Vec::new();
    let mut wrong_reads = false;
    store.each_carried(write, held, |key, words, carrier| {
        visited.push(key);
        let from = model.get(&key).and_then(|row| row.carrier);
        let value = from.and_then(|from| model[&from].parts.get(&held));
        wrong_reads |= value.is_none_or(|value| value[0] != carrier[0]);
        words[0] += 1;
    });
    let visited = sorted(visited);
    let wrong = visited != wanted || wrong_reads;
    advance(model, &wanted, write);
    wrong.then(|| format!("each_carried writing {write} from {held}: {visited:?} against {wanted:?}"))
}

fn tracked_now(model: &Model, tracked: KindId) -> BTreeMap<Key, Option<i64>> {
    model.iter().map(|(key, row)| (*key, row.parts.get(&tracked).map(|value| value[0]))).collect()
}

fn unreported<S: Store>(
    store: &mut S,
    model: &Model,
    tracked: KindId,
    before: &BTreeMap<Key, Option<i64>>,
) -> Option<String> {
    let changes = drained(store);
    let missed: Vec<Key> = tracked_now(model, tracked)
        .into_iter()
        .filter(|(key, value)| before[key] != *value && !changes.contains(key))
        .map(|(key, _)| key)
        .collect();
    (!missed.is_empty()).then(|| format!("tracked writes not reported for {missed:?}"))
}

fn exercise<S: Store>(store: &mut S, kinds: Kinds, model: &mut Model) -> Vec<String> {
    let mut failed = Vec::new();
    macro_rules! reported {
        ($work:expr) => {
            drained(store);
            let before = tracked_now(model, kinds.tracked);
            failed.extend($work);
            failed.extend(unreported(store, model, kinds.tracked, &before));
        };
    }
    reported!(walk(store, model, None, kinds.vigor, kinds.extra));
    reported!(walk(store, model, None, kinds.tracked, MASS));
    for site in 0..SITES {
        reported!(walk(store, model, Some(site), kinds.form, kinds.extra));
        reported!(walk(store, model, Some(site), kinds.tracked, MASS));
    }
    reported!(haul(store, model, kinds.form, kinds.form));
    reported!(haul(store, model, kinds.tracked, kinds.vigor));
    failed
}

pub fn upkeep<S: Store>(plan: &Plan) -> Vec<String> {
    let kinds = Kinds::of(plan);
    let other = *plan
        .optional
        .iter()
        .find(|kind| **kind != kinds.extra && **kind != kinds.tracked)
        .expect("a third optional kind");
    let first = original(plan, kinds, other);
    let known: Vec<Key> = first.keys().copied().collect();
    let mut model = first.clone();
    let mut store = S::new(&plan.words, &plan.everywhere, kinds.tracked);
    let mut failed = Vec::new();
    macro_rules! settled {
        ($stage:literal) => {
            failed.extend(disagreement(&store, plan, &model, &known).map(|what| format!("{}: {what}", $stage)));
        };
    }
    macro_rules! worked {
        ($stage:literal) => {
            failed
                .extend(exercise(&mut store, kinds, &mut model).into_iter().map(|what| format!("{}: {what}", $stage)));
            settled!($stage);
        };
    }

    spawn(&mut store, &model, &known);
    settled!("after spawning");
    worked!("before any removal");

    let leaving: Vec<Key> = (0..u64::from(SITES) * A_SITE)
        .filter(|at| *at >= 2 * A_SITE || (*at >= A_SITE && at & 1 == 1))
        .map(id)
        .collect();
    for gone in &leaving {
        if !store.despawn(*gone) {
            failed.push(format!("{gone} did not despawn"));
        }
        model.remove(gone);
        for row in model.values_mut() {
            if row.carrier == Some(*gone) {
                row.carrier = None;
            }
        }
    }
    let kept: Vec<Key> = model.keys().copied().collect();
    for key in &kept {
        let moving = model[key].site == 1;
        let lost: &[KindId] = if moving { &[other, kinds.tracked] } else { &[kinds.extra] };
        for kind in lost {
            let held = model.get_mut(key).expect("kept").parts.remove(kind).is_some();
            if store.remove(*key, *kind) != held {
                failed.push(format!("remove of kind {kind} from {key}"));
            }
        }
        if moving {
            store.set_site(*key, 0);
            model.get_mut(key).expect("kept").site = 0;
        }
    }
    drained(&mut store);
    tidy_often(&mut store);
    settled!("after despawns, removals and tidying");
    worked!("walking after tidying");
    drained(&mut store);
    tidy_often(&mut store);
    settled!("after tidying again");

    for key in &kept {
        let was = first[key].clone();
        store.set_site(*key, was.site);
        model.get_mut(key).expect("kept").site = was.site;
        for (kind, value) in &was.parts {
            if !model[key].parts.contains_key(kind) {
                store.insert(*key, *kind, &value[..usize::from(plan.words[usize::from(*kind)])]);
                model.get_mut(key).expect("kept").parts.insert(*kind, *value);
            }
        }
    }
    model.extend(leaving.iter().map(|key| (*key, first[key].clone())));
    spawn(&mut store, &model, &leaving);
    for key in &kept {
        store.set_carrier(*key, first[key].carrier);
        model.get_mut(key).expect("kept").carrier = first[key].carrier;
    }
    settled!("after realizing the same kinds again");
    worked!("walking the realized again");

    for key in &known {
        if !store.despawn(*key) {
            failed.push(format!("{key} did not despawn"));
        }
    }
    model.clear();
    drained(&mut store);
    tidy_often(&mut store);
    settled!("emptied and tidied");
    model = first.clone();
    spawn(&mut store, &model, &known);
    settled!("filled again after emptying");
    worked!("walking after emptying");
    failed
}
