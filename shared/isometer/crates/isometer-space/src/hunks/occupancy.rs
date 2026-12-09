// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The occupancy view (destructible volumes brief §6.4): the store, the
//! footprints of resting hunks and the fluid cells, composed into one
//! volume that places, the sight ray and embodiment read where they read
//! `Ground` before. A cell reads as air, solid of a material, or fluid of a
//! material at an amount. Moving and held hunks are outside it.
//!
//! **Resting invariant.** Resting footprints are disjoint from each other
//! and from store solid; composing a view that breaks it fails, and
//! [`admit`] refuses a placement that would.

use super::{HunkTable, around, footprint};
use crate::edit::{Shape, content_cells, reaching};
use crate::store::{self, Baseline, SiteStore};
use crate::volume::Volume;
use crate::{Atlas, Result, SiteId};
use isometer_core::hunk::{Hunk, HunkContent, HunkId};
use std::collections::BTreeMap;

/// Fluid cells, which are the sim's state (case 1311): the view reads them
/// through this as the lift reads `Atlas`. A board with the sim off holds
/// none, and reads `()`.
pub trait Fluids {
    /// Bumps whenever a fluid cell changes.
    fn revision(&self) -> u64;

    /// The fluid cells of `site` in base columns `min..max`, each with its
    /// material and its amount in ledger units.
    fn cells(&self, site: SiteId, min: [i64; 2], max: [i64; 2]) -> Vec<([i64; 3], u8, u64)>;
}

impl Fluids for () {
    fn revision(&self) -> u64 {
        0
    }

    fn cells(&self, _: SiteId, _: [i64; 2], _: [i64; 2]) -> Vec<([i64; 3], u8, u64)> {
        Vec::new()
    }
}

/// What the view lays over a store cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Laid {
    Hunk(HunkId, u8),
    Fluid(u8, u64),
}

impl Laid {
    fn material(self) -> u8 {
        match self {
            Laid::Hunk(_, m) | Laid::Fluid(m, _) => m,
        }
    }
}

/// A window's occupancy view.
#[derive(Clone, Debug)]
pub struct Occupancy {
    volume: Volume,
    laid: BTreeMap<[i64; 3], Laid>,
    revision: [u64; 3],
}

impl Occupancy {
    /// The view over `volume`, a window of `store`: the fluid cells and
    /// every resting footprint reaching it, from its own site's hunks and
    /// its neighbours' across their borders. The volume's dirty bricks are
    /// drained, so places derive from the composed whole.
    ///
    /// # Errors
    ///
    /// The resting invariant does not hold, a hunk's content is not held, or
    /// a laid cell lies below the window's datum.
    pub fn over<A: Atlas + ?Sized, F: Fluids + ?Sized>(
        a: &A,
        volume: Volume,
        store: &SiteStore<u8>,
        tables: &BTreeMap<SiteId, HunkTable>,
        fluids: &F,
    ) -> Result<Self> {
        let mut view = Self {
            volume,
            laid: BTreeMap::new(),
            revision: [0; 3],
        };
        view.update(a, store, tables, fluids)?;
        view.volume.drain_dirty();
        Ok(view)
    }

    /// Lays the view again after its hunks or fluids changed: cells left
    /// return to what the store holds, cells reached take their hunk's or
    /// fluid's material, and only those are written, so the volume's dirty
    /// bricks are the change's and places re-derive from them alone.
    ///
    /// # Errors
    ///
    /// As [`Occupancy::over`].
    pub fn update<A: Atlas + ?Sized, F: Fluids + ?Sized>(
        &mut self,
        a: &A,
        store: &SiteStore<u8>,
        tables: &BTreeMap<SiteId, HunkTable>,
        fluids: &F,
    ) -> Result<()> {
        let site = self.volume.site;
        let baseline = Baseline::of(a, site)?;
        let mut want = BTreeMap::new();
        for (at, material, amount) in fluids.cells(site, self.volume.min, self.volume.max) {
            if self.volume.holds(at[0], at[2]) {
                want.insert(at, Laid::Fluid(material, amount));
            }
        }
        let volume = &self.volume;
        for (at, (id, material)) in
            resting_cells(a, site, tables, None, |at| volume.holds(at[0], at[2]))?
        {
            want.insert(at, Laid::Hunk(id, material));
        }
        let m = self.volume.materials;
        for (at, laid) in &want {
            let under = store::material(store, &baseline, *at);
            if under != m.air && under != m.water {
                return Err(match laid {
                    Laid::Hunk(..) => "a resting footprint in store solid",
                    Laid::Fluid(..) => "a fluid cell in store solid",
                }
                .into());
            }
        }
        let mut cells: Vec<_> = self
            .laid
            .keys()
            .filter(|at| !want.contains_key(*at))
            .map(|at| (*at, store::material(store, &baseline, *at)))
            .collect();
        cells.extend(
            want.iter()
                .filter(|(at, laid)| self.laid.get(*at) != Some(*laid))
                .map(|(at, laid)| (*at, laid.material())),
        );
        self.volume.lay(cells)?;
        self.laid = want;
        let hunks = around(a, site)
            .iter()
            .filter_map(|s| tables.get(s))
            .map(|t| t.revision)
            .sum();
        self.revision = [store.revision(), hunks, fluids.revision()];
        Ok(())
    }

    /// The composed volume, which places and the sight ray read.
    pub fn volume(&self) -> &Volume {
        &self.volume
    }

    pub fn into_volume(self) -> Volume {
        self.volume
    }

    /// The bricks changed since the last drain, as `Volume::drain_dirty`.
    pub fn drain_dirty(&mut self) -> Vec<[[i64; 3]; 2]> {
        self.volume.drain_dirty()
    }

    /// The view's revision: the store's, the hunk set's and the fluids'.
    pub fn revision(&self) -> [u64; 3] {
        self.revision
    }

    /// The resting hunk occupying a cell.
    pub fn hunk_at(&self, at: [i64; 3]) -> Option<HunkId> {
        match self.laid.get(&at) {
            Some(Laid::Hunk(id, _)) => Some(*id),
            _ => None,
        }
    }

    /// A fluid cell's material and amount.
    pub fn fluid_at(&self, at: [i64; 3]) -> Option<(u8, u64)> {
        match self.laid.get(&at) {
            Some(Laid::Fluid(m, amount)) => Some((*m, *amount)),
            _ => None,
        }
    }
}

/// The cells of `site` that resting footprints occupy, each with its hunk
/// and material, from the site's own hunks and its neighbours' read across
/// their borders; only cells `within` accepts, and never those of `skip`,
/// a hunk of the site it names (ids are a site's own).
///
/// # Errors
///
/// Two footprints overlap, or a hunk's content is not held.
pub fn resting_cells<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    tables: &BTreeMap<SiteId, HunkTable>,
    skip: Option<(SiteId, HunkId)>,
    within: impl Fn([i64; 3]) -> bool,
) -> Result<BTreeMap<[i64; 3], (HunkId, u8)>> {
    let empty = HunkTable::default();
    let mut out = BTreeMap::new();
    for s in around(a, site) {
        let table = tables.get(&s).unwrap_or(&empty);
        for hunk in table.all(a, s)?.into_values() {
            if Some((s, hunk.id)) == skip {
                continue;
            }
            let Some(edit) = footprint(&hunk) else {
                continue;
            };
            let content = table
                .content(a, hunk.content)
                .ok_or("a hunk whose content its site does not hold")?;
            for (at, material) in cells_in(a, site, s, edit, content) {
                if within(at) && out.insert(at, (hunk.id, material)).is_some() {
                    return Err("two resting footprints overlap".into());
                }
            }
        }
    }
    Ok(out)
}

/// The cells a footprint made in `made` lands on in `site`'s frame.
pub(super) fn cells_in<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    made: SiteId,
    edit: crate::edit::Edit,
    content: &HunkContent,
) -> Vec<([i64; 3], u8)> {
    reaching(a, site, &[(made, edit)])
        .into_iter()
        .flat_map(|copy| match copy.shape {
            Shape::Content {
                at,
                rotation,
                flipped,
                ..
            } => content_cells(content, at, rotation, flipped),
            _ => Vec::new(),
        })
        .collect()
}

/// The geometric half of admitting `hunk` with `content` to `site`: a
/// resting footprint must lie clear of store solid and of every other
/// resting footprint, in its own site and in each neighbour it reaches
/// across a border. A hunk that is not resting has no footprint and is
/// admitted here. Support and the ledger are checked elsewhere.
///
/// # Errors
///
/// The hunk breaks the resting rule, or its footprint is not clear.
pub fn admit<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &BTreeMap<SiteId, HunkTable>,
    hunk: &Hunk,
    content: &HunkContent,
) -> Result<()> {
    if !hunk.keeps_rest() {
        return Err("a resting hunk off the grid".into());
    }
    let Some(edit) = footprint(hunk) else {
        return Ok(());
    };
    let side = a.footprint().side as i64;
    let inside = |at: [i64; 3]| (0..side).contains(&at[0]) && (0..side).contains(&at[2]);
    let empty = store::empty(0);
    let m = a.materials()?;
    for s in around(a, site) {
        let cells: Vec<_> = cells_in(a, s, site, edit.clone(), content)
            .into_iter()
            .filter(|(at, _)| inside(*at))
            .collect();
        if cells.is_empty() {
            continue;
        }
        let held = stores.get(&s).unwrap_or(&empty);
        let baseline = Baseline::of(a, s)?;
        let others = resting_cells(a, s, tables, Some((site, hunk.id)), inside)?;
        for (at, _) in cells {
            let under = store::material(held, &baseline, at);
            if under != m.air && under != m.water {
                return Err("a resting footprint in store solid".into());
            }
            if others.contains_key(&at) {
                return Err("a resting footprint over another".into());
            }
        }
    }
    Ok(())
}
