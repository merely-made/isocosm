use super::split::neighbours;
use crate::store::{self, Baseline, EDGE, SiteStore};
use crate::{Atlas, Result, SiteId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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
    let mut low = BTreeMap::new();
    let read = |at: [i64; 3]| store::material(store, &baseline, at);
    let solid = |x: u8| x != m.air && x != m.water;
    let mut anchored = |at: [i64; 3]| {
        if at[0] <= 0 || at[2] <= 0 || at[0] >= side - 1 || at[2] >= side - 1 {
            return true;
        }
        let [x, z] = [at[0], at[2]].map(|v| v.div_euclid(EDGE));
        low.entry([x, z])
            .or_insert_with(|| {
                store
                    .deviations_in([x, i64::MIN, z], [x + 1, i64::MAX, z + 1])
                    .map(|(at, _)| at[1])
                    .min()
            })
            .is_none_or(|bottom| at[1].div_euclid(EDGE) < bottom)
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
                    held |= seen.contains(&n);
                    here.insert(n);
                    queue.push_back(n);
                }
            }
            if held {
                break;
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
