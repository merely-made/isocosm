// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A site's volume as stored (case 1312; destructible volumes brief §6.1):
//! the baseline the lift derives, never stored, and the bricks that differ
//! from it in a nisus [`SiteStore`] under one revision. An edit resolves to
//! cells once, when it is written; a read takes a brick's deviation or else
//! its baseline, and nothing is replayed. Undo writes a patch's previous
//! values back, and a brick that comes to equal its baseline is dropped.
//!
//! Store bricks are `Ground`'s 8³ in the site's own frame: chunk `c` holds
//! base cells `8c .. 8c + 8` on each axis, cells in house order (y, then z,
//! then x).

use std::collections::BTreeMap;

pub use nisus::{SiteStore, VoxelChunkError, VoxelPatch};
pub use read::{chunk, tally};

mod read;

use crate::edit::{Edit, SiteRule, written};
use crate::{Atlas, Result, SiteId};
use isometer_core::ground::BRICK;

/// A store brick's cells a side.
pub const EDGE: i64 = BRICK as i64;

/// What a store's bricks hold: base cells, `Ground`'s brick a side.
pub const EXTENT: [u32; 3] = [BRICK as u32; 3];

/// One write's effect on one site: each touched brick and its patch.
pub type Patches = Vec<([i64; 3], VoxelPatch<u8>)>;

/// A store holding no deviation, keeping `retain` log entries.
pub fn empty(retain: usize) -> SiteStore<u8> {
    SiteStore::new(EXTENT, retain).expect("Ground's brick is a store extent")
}

/// A site's unedited lift, cell by cell: what its store reads beneath the
/// deviations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Baseline {
    rule: SiteRule,
    side: i64,
}

impl Baseline {
    /// `site`'s baseline as `a` answers it now.
    ///
    /// # Errors
    ///
    /// `a` does not answer the site's skeleton or materials.
    pub fn of<A: Atlas + ?Sized>(a: &A, site: SiteId) -> Result<Self> {
        Ok(Self {
            rule: SiteRule::of(a, site)?,
            side: a.footprint().side as i64,
        })
    }

    /// Whether column `(x, z)` lies in the site.
    pub fn holds(&self, x: i64, z: i64) -> bool {
        (0..self.side).contains(&x) && (0..self.side).contains(&z)
    }

    /// The highest solid base cell of column `(x, z)`, in the site.
    pub fn top(&self, x: i64, z: i64) -> i64 {
        self.rule.top(x, z)
    }

    /// A cell's unedited material. A column outside the site reads as air:
    /// no write reaches it, so it only fills a store brick out.
    pub fn material(&self, [x, y, z]: [i64; 3]) -> u8 {
        if !self.holds(x, z) {
            return self.rule.m.air;
        }
        self.rule.rule(self.rule.top(x, z), y)
    }

    /// A store brick's unedited cells, in house order.
    pub fn brick(&self, chunk: [i64; 3]) -> Vec<u8> {
        let base = chunk.map(|c| c * EDGE);
        let mut tops = [None; (EDGE * EDGE) as usize];
        for z in 0..EDGE {
            for x in 0..EDGE {
                let (cx, cz) = (base[0] + x, base[2] + z);
                tops[(z * EDGE + x) as usize] = self.holds(cx, cz).then(|| self.rule.top(cx, cz));
            }
        }
        let mut cells = Vec::with_capacity((EDGE * EDGE * EDGE) as usize);
        for y in 0..EDGE {
            for z in 0..EDGE {
                for x in 0..EDGE {
                    cells.push(match tops[(z * EDGE + x) as usize] {
                        Some(top) => self.rule.rule(top, base[1] + y),
                        None => self.rule.m.air,
                    });
                }
            }
        }
        cells
    }
}

/// A cell as stored: its brick's deviation, else its baseline.
pub fn material(store: &SiteStore<u8>, baseline: &Baseline, cell: [i64; 3]) -> u8 {
    store
        .get(cell)
        .copied()
        .unwrap_or_else(|| baseline.material(cell))
}

/// The copies of `edit`, made in `made_in`, each in the frame of a site it
/// reaches: its own first, then each neighbour's across their border, in
/// side order (ruling 414).
pub fn copies<A: Atlas + ?Sized>(a: &A, made_in: SiteId, edit: &Edit) -> Vec<(SiteId, Edit)> {
    let footprint = a.footprint();
    let mut out = vec![(made_in, edit.clone())];
    for k in 0..footprint.sides {
        if let Some((to, border)) = a.border(made_in, k) {
            out.push((to, edit.across(border, footprint.side)));
        }
    }
    out
}

/// The cells `edit`, made in `made_in`, writes in each site it reaches,
/// each with the material it writes, the later copy deciding a cell two
/// copies reach. Only cells in a site's own columns are kept.
///
/// # Errors
///
/// An edit by content `a` does not hold.
pub fn cells<A: Atlas + ?Sized>(
    a: &A,
    made_in: SiteId,
    edit: &Edit,
) -> Result<BTreeMap<SiteId, BTreeMap<[i64; 3], u8>>> {
    cells_holding(a, made_in, edit, None)
}

/// [`cells`], an edit by content reading `held` when it is given rather
/// than asking `a`: a weld or a lift whose content no table holds yet, or
/// any longer.
///
/// # Errors
///
/// An edit by content neither given nor held by `a`.
pub fn cells_holding<A: Atlas + ?Sized>(
    a: &A,
    made_in: SiteId,
    edit: &Edit,
    held: Option<&isometer_core::hunk::HunkContent>,
) -> Result<BTreeMap<SiteId, BTreeMap<[i64; 3], u8>>> {
    let side = a.footprint().side as i64;
    let materials = a.materials()?;
    let mut out: BTreeMap<SiteId, BTreeMap<[i64; 3], u8>> = BTreeMap::new();
    for (site, copy) in copies(a, made_in, edit) {
        let [lo, hi] = copy.shape.extent_holding(a, held)?;
        let held = match held {
            Some(c) if matches!(copy.shape, crate::Shape::Content { .. }) => Some(c),
            _ => copy.shape.held(a)?,
        };
        let mut site_cells = BTreeMap::new();
        for x in lo[0].max(0)..hi[0].min(side) {
            for z in lo[2].max(0)..hi[2].min(side) {
                for ([y0, y1], m) in written(&copy, held, materials, x, z) {
                    site_cells.extend((y0..y1).map(|y| ([x, y, z], m)));
                }
            }
        }
        if !site_cells.is_empty() {
            out.entry(site).or_default().extend(site_cells);
        }
    }
    Ok(out)
}

/// Writes `edit`, made in `made_in`, into the store of every site it
/// reaches, a store `retain` log entries long made for a site that has none.
/// Returns each site's patches, which undo the write.
///
/// # Errors
///
/// An edit by content `a` does not hold, or a skeleton `a` does not answer;
/// nothing is written then.
pub fn write<A: Atlas + ?Sized>(
    a: &A,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    made_in: SiteId,
    edit: &Edit,
    retain: usize,
) -> Result<BTreeMap<SiteId, Patches>> {
    let resolved = cells(a, made_in, edit)?;
    put(a, stores, resolved, retain)
}

/// Puts back the previous value of every cell `patches` changed. Undoing
/// the newest write restores the volume it found; a brick that comes back
/// to its baseline is dropped.
///
/// # Errors
///
/// A skeleton `a` does not answer; nothing is written then.
pub fn undo<A: Atlas + ?Sized>(
    a: &A,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    patches: &BTreeMap<SiteId, Patches>,
    retain: usize,
) -> Result<BTreeMap<SiteId, Patches>> {
    let mut resolved: BTreeMap<SiteId, BTreeMap<[i64; 3], u8>> = BTreeMap::new();
    for (site, patches) in patches {
        let cells = resolved.entry(*site).or_default();
        for (chunk, patch) in patches {
            for change in &patch.changes {
                let at = [0, 1, 2].map(|k| chunk[k] * EDGE + i64::from(change.cell[k]));
                cells.insert(at, change.previous);
            }
        }
    }
    put(a, stores, resolved, retain)
}

/// Writes resolved cells into each site's store, every baseline taken
/// before any store changes.
/// Writes resolved cells, by site, into the stores, as [`write`] does once
/// it has resolved an edit; a store `retain` log entries long is made for a
/// site that has none. Returns each site's patches.
///
/// # Errors
///
/// A skeleton `a` does not answer; nothing is written then.
pub fn put<A: Atlas + ?Sized>(
    a: &A,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    resolved: BTreeMap<SiteId, BTreeMap<[i64; 3], u8>>,
    retain: usize,
) -> Result<BTreeMap<SiteId, Patches>> {
    let baselines = resolved
        .keys()
        .map(|site| Ok((*site, Baseline::of(a, *site)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    let mut out = BTreeMap::new();
    for (site, cells) in resolved {
        let baseline = &baselines[&site];
        let store = stores.entry(site).or_insert_with(|| empty(retain));
        let patches = store
            .apply_edits(store.revision(), usize::MAX, cells, |chunk| {
                Some(baseline.brick(chunk))
            })
            .map_err(|e| format!("the site store refused a write: {e}"))?;
        let changed: Patches = patches
            .into_iter()
            .filter(|(_, patch)| !patch.changes.is_empty())
            .collect();
        if !changed.is_empty() {
            out.insert(site, changed);
        }
    }
    Ok(out)
}

/// Every cell of `store` that differs from `baseline` in columns
/// `min..max`, as runs `[y0, y1)` of one material per column, lowest
/// first.
pub fn deviating(
    store: &SiteStore<u8>,
    baseline: &Baseline,
    min: [i64; 2],
    max: [i64; 2],
) -> BTreeMap<[i64; 2], Vec<([i64; 2], u8)>> {
    let mut out: BTreeMap<[i64; 2], Vec<([i64; 2], u8)>> = BTreeMap::new();
    for (chunk, cells) in store.deviations() {
        let base = chunk.map(|c| c * EDGE);
        if base[0] + EDGE <= min[0]
            || base[0] >= max[0]
            || base[2] + EDGE <= min[1]
            || base[2] >= max[1]
        {
            continue;
        }
        for z in 0..EDGE {
            for x in 0..EDGE {
                let (cx, cz) = (base[0] + x, base[2] + z);
                if !(min[0]..max[0]).contains(&cx) || !(min[1]..max[1]).contains(&cz) {
                    continue;
                }
                for y in 0..EDGE {
                    let value = cells[((y * EDGE + z) * EDGE + x) as usize];
                    let cy = base[1] + y;
                    if value == baseline.material([cx, cy, cz]) {
                        continue;
                    }
                    let runs = out.entry([cx, cz]).or_default();
                    match runs.last_mut() {
                        Some((run, m)) if *m == value && run[1] == cy => run[1] = cy + 1,
                        _ => runs.push(([cy, cy + 1], value)),
                    }
                }
            }
        }
    }
    // Chunks come in (x, y, z) order, so a column's runs from different
    // heights may arrive out of order: sort and join them.
    for runs in out.values_mut() {
        runs.sort_unstable_by_key(|(run, _)| run[0]);
        let mut joined: Vec<([i64; 2], u8)> = Vec::with_capacity(runs.len());
        for (run, m) in runs.drain(..) {
            match joined.last_mut() {
                Some((last, was)) if *was == m && last[1] == run[0] => last[1] = run[1],
                _ => joined.push((run, m)),
            }
        }
        *runs = joined;
    }
    out
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
