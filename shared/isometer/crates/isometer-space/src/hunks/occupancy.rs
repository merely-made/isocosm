use super::{HunkTable, around, footprint};
use crate::edit::{Shape, content_cells, reaching};
use crate::store::{self, Baseline, SiteStore};
use crate::volume::Volume;
use crate::{Atlas, Result, SiteId};
use isometer_core::hunk::{Hunk, HunkContent, HunkId};
use std::collections::BTreeMap;

pub trait Fluids {
    fn revision(&self) -> u64;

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

#[derive(Clone, Debug)]
pub struct Occupancy {
    volume: Volume,
    laid: BTreeMap<[i64; 3], Laid>,
    revision: [u64; 3],
}

impl Occupancy {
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

    pub fn volume(&self) -> &Volume {
        &self.volume
    }

    pub fn into_volume(self) -> Volume {
        self.volume
    }

    pub fn drain_dirty(&mut self) -> Vec<[[i64; 3]; 2]> {
        self.volume.drain_dirty()
    }

    pub fn revision(&self) -> [u64; 3] {
        self.revision
    }

    pub fn hunk_at(&self, at: [i64; 3]) -> Option<HunkId> {
        match self.laid.get(&at) {
            Some(Laid::Hunk(id, _)) => Some(*id),
            _ => None,
        }
    }

    pub fn fluid_at(&self, at: [i64; 3]) -> Option<(u8, u64)> {
        match self.laid.get(&at) {
            Some(Laid::Fluid(m, amount)) => Some((*m, *amount)),
            _ => None,
        }
    }
}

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
