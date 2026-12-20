use super::split::neighbours;
use crate::store::{self, Baseline, EDGE, SiteStore};
use crate::{Atlas, Result, SiteId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn lowest(store: &SiteStore<u8>) -> BTreeMap<[i64; 2], i64> {
    let mut out: BTreeMap<[i64; 2], i64> = BTreeMap::new();
    for (chunk, _) in store.deviations() {
        let at = out.entry([chunk[0], chunk[2]]).or_insert(chunk[1]);
        *at = (*at).min(chunk[1]);
    }
    out
}

pub fn islands<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    store: &SiteStore<u8>,
    cut: &[[i64; 3]],
    connectivity: u8,
    budget: u64,
) -> Result<Vec<Vec<([i64; 3], u8)>>> {
    let baseline = Baseline::of(a, site)?;
    let m = a.materials()?;
    let side = a.footprint().side as i64;
    let low = lowest(store);
    let read = |at: [i64; 3]| store::material(store, &baseline, at);
    let solid = |x: u8| x != m.air && x != m.water;
    let anchored = |at: [i64; 3]| {
        if at[0] <= 0 || at[2] <= 0 || at[0] >= side - 1 || at[2] >= side - 1 {
            return true;
        }
        let column = [at[0].div_euclid(EDGE), at[2].div_euclid(EDGE)];
        low.get(&column).is_none_or(|lowest| at[1] < lowest * EDGE)
    };
    let steps = neighbours(connectivity);
    let mut seen: BTreeSet<[i64; 3]> = BTreeSet::new();
    let mut seeds: BTreeSet<[i64; 3]> = BTreeSet::new();
    for c in cut {
        for d in &steps {
            let n = [0, 1, 2].map(|k| c[k] + d[k]);
            if solid(read(n)) {
                seeds.insert([n[1], n[2], n[0]]);
            }
        }
    }
    let mut out = Vec::new();
    for key in seeds {
        let seed = [key[2], key[0], key[1]];
        if seen.contains(&seed) {
            continue;
        }
        let mut found: Vec<([i64; 3], u8)> = Vec::new();
        let mut queue = VecDeque::from([seed]);
        let mut here = BTreeSet::from([seed]);
        let mut held = false;
        while let Some(at) = queue.pop_front() {
            if anchored(at) || here.len() as u64 > budget {
                held = true;
                break;
            }
            found.push((at, read(at)));
            for d in &steps {
                let n = [0, 1, 2].map(|k| at[k] + d[k]);
                if !here.contains(&n) && solid(read(n)) {
                    here.insert(n);
                    queue.push_back(n);
                }
            }
        }
        seen.extend(here);
        if !held {
            found.sort_unstable_by_key(|(at, _)| [at[1], at[2], at[0]]);
            out.push(found);
        }
    }
    out.sort_by_key(|cells| {
        let at = cells[0].0;
        [at[1], at[2], at[0]]
    });
    Ok(out)
}
