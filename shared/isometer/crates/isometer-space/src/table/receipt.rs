// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! An act's receipt, made from the diff of the stores and tables, and
//! its undo.

use super::*;

/// Hunks by their site.
pub type Sited = Vec<(SiteId, HunkId)>;

impl Receipt {
    /// What changed from `before` to `after`, the stores and tables of the
    /// same world: every brick the after stores changed since the before
    /// revisions, cell by cell, and every hunk whose record differs.
    ///
    /// # Errors
    ///
    /// A store's log no longer reaches the before revision, or the atlas
    /// cannot answer a site.
    pub fn between<A: Atlas + ?Sized>(
        a: &A,
        before: (
            &BTreeMap<SiteId, SiteStore<u8>>,
            &BTreeMap<SiteId, HunkTable>,
        ),
        after: (
            &BTreeMap<SiteId, SiteStore<u8>>,
            &BTreeMap<SiteId, HunkTable>,
        ),
    ) -> Result<Self> {
        let mut out = Self::default();
        let empty = store::empty(0);
        for (site, now) in after.0 {
            let was = before.0.get(site).unwrap_or(&empty);
            let chunks = now
                .changes_since(was.revision())
                .map_err(|e| format!("a store log too short for a receipt: {e}"))?;
            if chunks.is_empty() {
                continue;
            }
            let baseline = Baseline::of(a, *site)?;
            let mut patches = Patches::new();
            for chunk in chunks {
                let old = was
                    .deviation(chunk)
                    .map_or_else(|| baseline.brick(chunk), <[u8]>::to_vec);
                let new = now
                    .deviation(chunk)
                    .map_or_else(|| baseline.brick(chunk), <[u8]>::to_vec);
                let changes: Vec<VoxelCellChange<u8>> = (0..old.len())
                    .filter(|i| old[*i] != new[*i])
                    .map(|i| VoxelCellChange {
                        cell: local(i),
                        previous: old[i],
                        value: new[i],
                    })
                    .collect();
                if changes.is_empty() {
                    continue;
                }
                patches.push((
                    chunk,
                    VoxelPatch {
                        previous_revision: was.revision(),
                        revision: now.revision(),
                        requested: changes.len(),
                        changes,
                        dirty_regions: Vec::new(),
                    },
                ));
            }
            if !patches.is_empty() {
                out.patches.insert(*site, patches);
            }
        }
        let none = HunkTable::default();
        let sites: BTreeSet<SiteId> = before.1.keys().chain(after.1.keys()).copied().collect();
        for site in sites {
            let (t0, t1) = (
                before.1.get(&site).unwrap_or(&none),
                after.1.get(&site).unwrap_or(&none),
            );
            if t0.revision == t1.revision && t0.next == t1.next {
                continue;
            }
            let (h0, h1) = (t0.all(a, site)?, t1.all(a, site)?);
            let ids: BTreeSet<HunkId> = h0.keys().chain(h1.keys()).copied().collect();
            let mut changed = BTreeMap::new();
            for id in ids {
                let (x, y) = (h0.get(&id), h1.get(&id));
                if x == y {
                    continue;
                }
                let before = match x {
                    Some(h) => Some((
                        h.clone(),
                        t0.content(a, h.content)
                            .ok_or("a hunk with no content")?
                            .clone(),
                    )),
                    None => None,
                };
                changed.insert(
                    id,
                    Change {
                        before,
                        after: y.map(|h| h.revision),
                    },
                );
            }
            if !changed.is_empty() {
                out.hunks.insert(site, changed);
            }
        }
        Ok(out)
    }

    /// Whether the act changed nothing.
    pub fn is_empty(&self) -> bool {
        self.patches.is_empty() && self.hunks.is_empty()
    }

    /// The hunks the act made, and those it took, by site.
    pub fn made_and_taken(&self) -> (Sited, Sited) {
        let (mut made, mut taken) = (Vec::new(), Vec::new());
        for (site, hunks) in &self.hunks {
            for (id, c) in hunks {
                match (&c.before, c.after) {
                    (None, Some(_)) => made.push((*site, *id)),
                    (Some(_), None) => taken.push((*site, *id)),
                    _ => {},
                }
            }
        }
        (made, taken)
    }
}

/// A brick cell's place in its brick, from its index in house order
/// (y-major, then z, then x).
fn local(i: usize) -> [u32; 3] {
    let e = store::EDGE as usize;
    [(i % e) as u32, (i / (e * e)) as u32, ((i / e) % e) as u32]
}

/// Undoes the act `receipt` kept (brief §12.3): refused as stale when a
/// brick or hunk it changed has changed since; else every cell takes its
/// previous value, each hunk it made is taken, each it changed is put back
/// as it was, and each it took is put back with its recorded content and
/// placement under a new id, since ids are never reused. Returns the new
/// ids of the hunks put back, by the id each was.
///
/// # Errors
///
/// Stale, a store refusal, or a site counter run out. Callers work on
/// copies.
pub fn undo<A: Atlas + ?Sized>(
    a: &A,
    receipt: &Receipt,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    act_id: Option<ActId>,
) -> Result<BTreeMap<(SiteId, HunkId), HunkId>> {
    for (site, patches) in &receipt.patches {
        let store = stores
            .get(site)
            .ok_or("stale: a store the act wrote is gone")?;
        for (chunk, patch) in patches {
            let changed = store
                .changes_since(patch.revision)
                .map_err(|_| "stale: the store moved past the act")?;
            if changed.contains(chunk) {
                return Err("stale: a brick the act wrote changed since".into());
            }
        }
    }
    let none = HunkTable::default();
    for (site, hunks) in &receipt.hunks {
        let table = tables.get(site).unwrap_or(&none);
        for (id, c) in hunks {
            if table.get(a, *site, *id)?.map(|h| h.revision) != c.after {
                return Err("stale: a hunk the act changed has changed since".into());
            }
        }
    }
    store::undo(a, stores, &receipt.patches, settings.store_log as usize)?;
    let mut renamed = BTreeMap::new();
    for (site, hunks) in &receipt.hunks {
        for (id, c) in hunks {
            let table = tables.entry(*site).or_default();
            match (&c.before, c.after) {
                (None, Some(_)) => {
                    table.remove(a, *site, *id)?;
                },
                (Some((was, content)), Some(_)) => {
                    table.put(a, *site, was.clone(), content.clone())?
                },
                (Some((was, content)), None) => {
                    let mut back = was.clone();
                    back.id = table.allocate()?;
                    back.revision = 0;
                    renamed.insert((*site, *id), back.id);
                    table.put(a, *site, back, content.clone())?;
                },
                (None, None) => {},
            }
        }
    }
    let sites: BTreeSet<SiteId> = receipt
        .patches
        .keys()
        .chain(receipt.hunks.keys())
        .copied()
        .collect();
    unsupported(a, &sites, stores, tables, act_id)?;
    Ok(renamed)
}
