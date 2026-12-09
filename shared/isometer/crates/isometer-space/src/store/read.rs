// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Reads over the stores: what an edit would move, and a chunk at any level
//! with its stored cells as exceptions.

use super::{Baseline, SiteStore, cells, deviating, material};
use crate::edit::Moved;
use crate::lift::{CHUNK, Chunk, Exception};
use crate::{Atlas, Edit, Result, SiteId};
use std::collections::BTreeMap;

/// The cells of each material `edit`, made in `site`, would move if written
/// over `stores` now: cells the volume loses less cells it gains, over every
/// site it reaches, air left out (ruling 412).
///
/// # Errors
///
/// An edit by content `a` does not hold, or a skeleton it does not answer.
pub fn tally<A: Atlas + ?Sized>(
    a: &A,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    site: SiteId,
    edit: &Edit,
) -> Result<Moved> {
    let mut moved = Moved::new();
    for (at, written) in cells(a, site, edit)? {
        let baseline = Baseline::of(a, at)?;
        let store = stores.get(&at);
        for (cell, after) in written {
            let before = match store {
                Some(store) => material(store, &baseline, cell),
                None => baseline.material(cell),
            };
            *moved.entry(before).or_default() += 1;
            *moved.entry(after).or_default() -= 1;
        }
    }
    let air = a.materials()?.air;
    moved.retain(|m, n| *m != air && *n != 0);
    Ok(moved)
}

/// Chunk `at` of `site` at `level` with every stored cell that differs from
/// the baseline as an exception, point-sampled at each coarse cell's origin
/// as a coarse lift samples.
///
/// # Errors
///
/// A skeleton `a` does not answer.
pub fn chunk<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    level: u8,
    at: [u32; 2],
    store: Option<&SiteStore<u8>>,
) -> Result<Chunk> {
    let mut chunk = a.lift(site, level, at)?;
    let Some(store) = store.filter(|s| s.deviation_count() > 0) else {
        return Ok(chunk);
    };
    let step = 1i64 << level;
    let origin = at.map(|v| i64::from(v) * i64::from(CHUNK));
    let side = a.footprint().side as i64;
    let min = origin.map(|o| o * step);
    let max = [0, 1].map(|k| ((origin[k] + i64::from(chunk.columns[k])) * step).min(side));
    let baseline = Baseline::of(a, site)?;
    let up = |v: i64| v + (step - v.rem_euclid(step)) % step;
    for ([x, z], runs) in deviating(store, &baseline, min, max) {
        if x.rem_euclid(step) != 0 || z.rem_euclid(step) != 0 {
            continue;
        }
        let column = [(x / step - origin[0]) as u32, (z / step - origin[1]) as u32];
        for ([y0, y1], m) in runs {
            for y in (up(y0)..y1).step_by(step as usize) {
                let y = y.div_euclid(step);
                if m != chunk.rule(column[0], column[1], y) {
                    chunk.exceptions.push(Exception {
                        column,
                        y,
                        material: m,
                    });
                }
            }
        }
    }
    chunk.exceptions.sort_unstable();
    Ok(chunk)
}
