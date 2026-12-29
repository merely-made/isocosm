use std::collections::BTreeMap;

pub use nisus::{VoxelChunkError, VoxelPatch};
mod page;
pub use page::SitePage;
pub type SiteStore<T> = SitePage<nisus::SiteStore<T>>;
pub use read::{chunk, tally};

mod read;

use crate::edit::{Edit, SiteRule, written};
use crate::{Atlas, Result, SiteId};
use isometer_core::ground::BRICK;

pub const EDGE: i64 = BRICK as i64;

pub const EXTENT: [u32; 3] = [BRICK as u32; 3];

pub type Patches = Vec<([i64; 3], VoxelPatch<u8>)>;

pub fn empty(retain: usize) -> SiteStore<u8> {
    SitePage::from(nisus::SiteStore::new(EXTENT, retain).expect("Ground's brick is a store extent"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Baseline {
    rule: SiteRule,
    side: i64,
}

impl Baseline {
    pub fn of<A: Atlas + ?Sized>(a: &A, site: SiteId) -> Result<Self> {
        Ok(Self {
            rule: SiteRule::of(a, site)?,
            side: a.footprint().side as i64,
        })
    }

    pub fn holds(&self, x: i64, z: i64) -> bool {
        (0..self.side).contains(&x) && (0..self.side).contains(&z)
    }

    pub fn top(&self, x: i64, z: i64) -> i64 {
        self.rule.top(x, z)
    }

    pub fn material(&self, [x, y, z]: [i64; 3]) -> u8 {
        if !self.holds(x, z) {
            return self.rule.m.air;
        }
        self.rule.rule(self.rule.top(x, z), y)
    }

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

pub fn material(store: &SiteStore<u8>, baseline: &Baseline, cell: [i64; 3]) -> u8 {
    store
        .get(cell)
        .copied()
        .unwrap_or_else(|| baseline.material(cell))
}

pub fn copies<A: Atlas + ?Sized>(a: &A, made_in: SiteId, edit: &Edit) -> Result<Vec<(SiteId, Edit)>> {
    let footprint = a.footprint();
    let mut out = vec![(made_in, edit.clone())];
    for k in 0..footprint.sides {
        if let Some((to, border)) = a.border(made_in, k) {
            out.push((to, edit.across(border, footprint.side)?));
        }
    }
    Ok(out)
}

pub fn cells<A: Atlas + ?Sized>(
    a: &A,
    made_in: SiteId,
    edit: &Edit,
) -> Result<BTreeMap<SiteId, BTreeMap<[i64; 3], u8>>> {
    cells_holding(a, made_in, edit, None)
}

pub fn cells_holding<A: Atlas + ?Sized>(
    a: &A,
    made_in: SiteId,
    edit: &Edit,
    held: Option<&isometer_core::hunk::HunkContent>,
) -> Result<BTreeMap<SiteId, BTreeMap<[i64; 3], u8>>> {
    let side = a.footprint().side as i64;
    let materials = a.materials()?;
    let mut out: BTreeMap<SiteId, BTreeMap<[i64; 3], u8>> = BTreeMap::new();
    for (site, copy) in copies(a, made_in, edit)? {
        let [lo, hi] = copy.shape.extent_holding(a, held)?;
        let held = match held {
            Some(c) if matches!(copy.shape, crate::Shape::Content { .. }) => Some(c),
            _ => copy.shape.held(a)?,
        };
        let mut site_cells = Vec::new();
        for x in lo[0].max(0)..hi[0].min(side) {
            for z in lo[2].max(0)..hi[2].min(side) {
                for ([y0, y1], m) in written(&copy, held, materials, x, z) {
                    site_cells.extend((y0..y1).map(|y| ([x, y, z], m)));
                }
            }
        }
        if !site_cells.is_empty() {
            let mut site_cells: BTreeMap<_, _> = site_cells.into_iter().collect();
            out.entry(site).or_default().append(&mut site_cells);
        }
    }
    Ok(out)
}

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
        let revision = store.revision();
        let patches = store
            .apply_edits(revision, usize::MAX, cells, |chunk| {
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

pub fn deviating(
    store: &SiteStore<u8>,
    baseline: &Baseline,
    min: [i64; 2],
    max: [i64; 2],
) -> BTreeMap<[i64; 2], Vec<([i64; 2], u8)>> {
    let mut out: BTreeMap<[i64; 2], Vec<([i64; 2], u8)>> = BTreeMap::new();
    if min[0] >= max[0] || min[1] >= max[1] {
        return out;
    }
    let [x0, z0] = min.map(|v| v.div_euclid(EDGE));
    let [x1, z1] = max.map(|v| (v - 1).div_euclid(EDGE) + 1);
    for (chunk, cells) in store.deviations_in([x0, i64::MIN, z0], [x1, i64::MAX, z1]) {
        let base = chunk.map(|c| c * EDGE);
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
