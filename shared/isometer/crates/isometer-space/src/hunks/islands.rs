// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Islands in the ground (destructible volumes brief §7, "Islands in
//! `Ground`"): after a carve of store solid, a flood over solid from the
//! cells bordering the cut finds the components that reach neither
//! anchored ground nor the site's lateral bounds. The flood reads the store
//! alone, so its answer is the site's and never a window's, a view's or a
//! device's. A flood that reaches its budget counts as anchored, so a
//! search limit never makes a collapse.
//!
//! **Anchored ground.** A solid cell below every deviation brick of its
//! column of bricks is the baseline's, which is solid from its column's top
//! down without end: the flood stops anchored on reaching one. This is the
//! site's datum layer, read column by column, so undisturbed ground anchors
//! at once and a deep mine elsewhere costs nothing.

use super::split::neighbours;
use crate::store::{self, Baseline, EDGE, SiteStore};
use crate::{Atlas, Result, SiteId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The lowest deviation brick of each column of bricks, by `[x, z]` brick.
fn lowest(store: &SiteStore<u8>) -> BTreeMap<[i64; 2], i64> {
    let mut out: BTreeMap<[i64; 2], i64> = BTreeMap::new();
    for (chunk, _) in store.deviations() {
        let at = out.entry([chunk[0], chunk[2]]).or_insert(chunk[1]);
        *at = (*at).min(chunk[1]);
    }
    out
}

/// The islands `cut` left in `site`'s store: each a component of store
/// solid bordering a cut cell that reaches no anchored ground and no edge
/// column of the site under `budget` cells, as its cells with their materials
/// in house order. Islands run by their first cell in house order.
///
/// # Errors
///
/// `a` does not answer the site.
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
        // A cell on the site's edge columns may hold on through the
        // neighbour's ground: the lateral bound anchors.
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
