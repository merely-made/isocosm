// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! An edit's geometry whole (destructible volumes brief §6.1, §7, §12.3):
//! the hunks it carves, the store cells it writes, the rubble a heap
//! releases, the islands the cut leaves, what rested on a changed cell
//! losing its support, and the rubble cap. The sim prices and books what
//! these report; a sim-off board keeps them as they are. Both run these
//! steps, so the same edits make the same volume.

use super::{
    Carved, HunkTable, MatterTo, carve, heap, lift_islands, opened, over_cap, resting_cells,
    unsupported, weld,
};
use crate::edit::{Edit, Op};
use crate::store::{self, Patches, SiteStore};
use crate::{Atlas, Result, SiteId};
use isometer_core::hunk::{ActId, HunkContent, HunkId, Rest, Settings};
use std::collections::{BTreeMap, BTreeSet};

/// What an edit's geometry did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// The hunks the edit carved, when it is a carve.
    pub carved: Carved,
    /// The cells the store write was given, by site, with what it wrote.
    pub written: BTreeMap<SiteId, BTreeMap<[i64; 3], u8>>,
    /// What that write changed.
    pub patches: BTreeMap<SiteId, Patches>,
    /// The rubble a heap released.
    pub heaped: Carved,
    /// The islands the cut left.
    pub islands: Carved,
}

impl Applied {
    /// The sites whose hunks the edit carved, heaped or lifted: those the
    /// rubble cap is held on.
    pub fn touched(&self) -> BTreeSet<SiteId> {
        self.carved
            .cut
            .keys()
            .map(|(s, _)| *s)
            .chain(self.heaped.made.iter().map(|(s, _)| *s))
            .chain(self.islands.made.iter().map(|(s, _)| *s))
            .collect()
    }
}

/// Does `edit`, made in `site`, its carved matter going to `to`, on the
/// stores and tables: a carve cuts the hunks it meets (none for a
/// conjuration's expiry, `MatterTo::Source`, which cuts only store cells),
/// the store takes every cell no resting hunk holds, a heap releases what
/// the write opened, the islands the cut left are lifted, and what rested
/// on a changed cell or a moved hunk is released. `held` is an edit by
/// content's content; `weight` a material's mass for centroids.
///
/// # Errors
///
/// As the steps: content not held, a footprint overlap, a store refusal,
/// or a site counter run out. The stores and tables may be part-written
/// then, so callers work on copies.
#[allow(clippy::too_many_arguments)]
pub fn apply<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    edit: &Edit,
    held: Option<&HunkContent>,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
    to: MatterTo,
) -> Result<Applied> {
    let retain = settings.store_log as usize;
    let revisions: BTreeMap<SiteId, u64> = tables.iter().map(|(s, t)| (*s, t.revision)).collect();
    let mut out = Applied::default();
    if edit.op == Op::Carve && to != MatterTo::Source {
        out.carved = carve(
            a, site, edit, held, stores, tables, settings, weight, act, to,
        )?;
    }
    let mut cells = store::cells_holding(a, site, edit, held)?;
    for (s, c) in &mut cells {
        let resting = resting_cells(a, *s, tables, None, |at| c.contains_key(&at))?;
        c.retain(|at, _| !resting.contains_key(at));
    }
    out.written = cells.clone();
    out.patches = store::put(a, stores, cells, retain)?;
    let opened = opened(a, &out.patches)?;
    if to == MatterTo::Heap {
        out.heaped = heap(a, &opened, tables, settings, weight, act)?;
    }
    out.islands = lift_islands(a, &opened, stores, tables, settings, weight, act, retain)?;
    let changed: BTreeSet<SiteId> = out
        .patches
        .keys()
        .copied()
        .chain(
            tables
                .iter()
                .filter(|(s, t)| revisions.get(s) != Some(&t.revision))
                .map(|(s, _)| *s),
        )
        .collect();
    unsupported(a, &changed, stores, tables, act)?;
    Ok(out)
}

/// Holds `site` to its rubble cap (case 1310): the smallest rubble past it
/// welds where it lies, or, with welding off, leaves the table; moving
/// rubble waits until it rests. Hunks in `keep` (severed parts, which are a
/// body's matter) are left as they are. Returns each hunk taken, with its
/// weld's stamp when it welded.
///
/// # Errors
///
/// A hunk's content is not held, or the store refuses a weld.
pub fn cap<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    keep: &BTreeSet<HunkId>,
) -> Result<Vec<(HunkId, Option<Edit>)>> {
    let Some(table) = tables.get(&site) else {
        return Ok(Vec::new());
    };
    let rest: BTreeMap<HunkId, bool> = table
        .all(a, site)?
        .into_iter()
        .map(|(id, h)| (id, matches!(h.rest, Rest::Resting { .. })))
        .collect();
    let retain = settings.store_log as usize;
    let mut out = Vec::new();
    for id in over_cap(a, site, table, settings)?
        .into_iter()
        .filter(|id| !keep.contains(id))
    {
        let resting = rest.get(&id).copied().unwrap_or(false);
        match (settings.weld, resting) {
            (true, true) => {
                let (stamp, _) = weld(a, site, id, stores, tables, retain)?;
                out.push((id, Some(stamp)));
            },
            (false, _) => {
                tables
                    .get_mut(&site)
                    .ok_or("a site with no hunks")?
                    .remove(a, site, id)?;
                out.push((id, None));
            },
            (true, false) => {},
        }
    }
    Ok(out)
}
