// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Carving hunks, heaping cut matter and lifting islands (destructible
//! volumes brief §7). A carve stays a shape in site frame: a
//! resting hunk's voxels meet it by the cell test, since each is a cell; a
//! moving or held hunk's by each voxel's world centre at 1/`MOTION_SCALE`.
//! What is left splits by component; under `MatterTo::Heap` what was cut
//! is released as moving hunks itself.

use super::islands::islands;
use super::occupancy::resting_cells;
use super::split::{Child, Split, split, voxel};
use super::{HunkTable, MatterTo};
use crate::edit::{Edit, Op, Shape, inside};
use crate::store::{self, Baseline, Patches, SiteStore};
use crate::{Atlas, Result, SiteId};
use isometer_core::ground::AIR;
use isometer_core::hunk::{
    ActId, Anchor, CubeRotation, Hunk, HunkContent, HunkId, MOTION_SCALE, Orientation, Placement,
    Rest, Settings,
};
use std::collections::{BTreeMap, BTreeSet};

/// What a carve or a lift did to a site's hunks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carved {
    /// Voxels cut from each hunk, counted by material.
    pub cut: BTreeMap<(SiteId, HunkId), BTreeMap<u8, u64>>,
    /// Hunks that came to be: children with new ids, heaped matter, islands.
    pub made: Vec<(SiteId, HunkId)>,
    /// Hunks carved to nothing.
    pub gone: Vec<(SiteId, HunkId)>,
    /// What each carved hunk left of itself: its children, the one keeping
    /// its id first when one does.
    pub children: BTreeMap<(SiteId, HunkId), Vec<HunkId>>,
    /// Each child's offset in its parent's content: a child's voxel `v`
    /// was its parent's `v + offset`.
    pub offsets: BTreeMap<(SiteId, HunkId), [u32; 3]>,
    /// The hunks each carved hunk's cut matter was heaped into.
    pub heaped: BTreeMap<(SiteId, HunkId), Vec<HunkId>>,
    /// Each island lifted from the ground: the cut recorded for it, made in
    /// its site, and the hunk holding it.
    pub islands: Vec<(SiteId, Edit, HunkId)>,
}

/// The identity cube rotation.
fn identity() -> CubeRotation {
    CubeRotation::all().next().expect("the cube has rotations")
}

/// The voxels of `hunk` (holding `content`) inside `edit`, read in the
/// hunk's site frame. `held` is the edit's content when it is by content.
pub fn voxels_inside(
    hunk: &Hunk,
    content: &HunkContent,
    edit: &Edit,
    held: Option<&HunkContent>,
) -> BTreeSet<[u32; 3]> {
    let s = i128::from(MOTION_SCALE);
    let mut out = BTreeSet::new();
    if let Some((r, origin)) = hunk
        .placement
        .on_grid(hunk.pivot)
        .filter(|_| matches!(hunk.rest, Rest::Resting { .. }))
    {
        for (v, _) in content.solid() {
            let c = r.cell(v.map(i64::from));
            let p = [0, 1, 2].map(|k| 2 * i128::from(origin[k] + c[k]) + 1);
            if inside(&edit.shape, held, p, 1) {
                out.insert(v);
            }
        }
        return out;
    }
    for (v, _) in content.solid() {
        let local =
            [0, 1, 2].map(|k| i64::from(v[k]) * MOTION_SCALE + MOTION_SCALE / 2 - hunk.pivot[k]);
        let Some(turned) = hunk.placement.orientation.rotate(local) else {
            continue;
        };
        let p = [0, 1, 2].map(|k| 2 * (i128::from(hunk.placement.at[k]) + i128::from(turned[k])));
        if inside(&edit.shape, held, p, s) {
            out.insert(v);
        }
    }
    out
}

/// `content` less `voxels`.
fn without(content: &HunkContent, voxels: &BTreeSet<[u32; 3]>) -> HunkContent {
    HunkContent::from_fn(content.size, |v| {
        if voxels.contains(&v) {
            AIR
        } else {
            content.get(v)
        }
    })
}

/// `content` holding only `voxels`.
fn only(content: &HunkContent, voxels: &BTreeSet<[u32; 3]>) -> HunkContent {
    HunkContent::from_fn(content.size, |v| {
        if voxels.contains(&v) {
            content.get(v)
        } else {
            AIR
        }
    })
}

fn counted(content: &HunkContent, voxels: &BTreeSet<[u32; 3]>) -> BTreeMap<u8, u64> {
    let mut out = BTreeMap::new();
    for v in voxels {
        *out.entry(content.get(*v)).or_insert(0) += 1;
    }
    out
}

/// Puts a split's children and joints into `table` in place of `parent`.
fn settle<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    table: &mut HunkTable,
    parent: Option<HunkId>,
    done: Split,
    carved: &mut Carved,
) -> Result<()> {
    if let Some(id) = parent {
        table.joints.retain(|j| !j.touches(id));
        if !done.children.iter().any(|c| c.hunk.id == id) {
            table.remove(a, site, id)?;
            carved.gone.push((site, id));
        }
    }
    for Child { hunk, content, .. } in done.children {
        if Some(hunk.id) != parent {
            carved.made.push((site, hunk.id));
        }
        table.put(a, site, hunk, content)?;
    }
    table.joints.extend(done.joints);
    Ok(())
}

/// The voxels of a resting `hunk` that rest on something: store solid or a
/// resting footprint directly below their cell, in its own site.
fn support<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    hunk: &Hunk,
    content: &HunkContent,
    store: &SiteStore<u8>,
    tables: &BTreeMap<SiteId, HunkTable>,
) -> Result<BTreeSet<[u32; 3]>> {
    let Some((r, origin)) = hunk
        .placement
        .on_grid(hunk.pivot)
        .filter(|_| matches!(hunk.rest, Rest::Resting { .. }))
    else {
        return Ok(BTreeSet::new());
    };
    let baseline = Baseline::of(a, site)?;
    let m = a.materials()?;
    let side = a.footprint().side as i64;
    let others = resting_cells(a, site, tables, Some((site, hunk.id)), |at| {
        (0..side).contains(&at[0]) && (0..side).contains(&at[2])
    })?;
    let mut out = BTreeSet::new();
    for (v, _) in content.solid() {
        let c = r.cell(v.map(i64::from));
        let below = [origin[0] + c[0], origin[1] + c[1] - 1, origin[2] + c[2]];
        let under = store::material(store, &baseline, below);
        if (under != m.air && under != m.water) || others.contains_key(&below) {
            out.insert(v);
        }
    }
    Ok(out)
}

/// The voxels of `hunk` its joints are anchored in.
fn anchors(table: &HunkTable, id: HunkId) -> BTreeSet<[u32; 3]> {
    table
        .joints
        .iter()
        .flat_map(|j| [j.a, j.b])
        .filter_map(|end| match end {
            Anchor::Hunk(h, p) if h == id => voxel(p),
            _ => None,
        })
        .collect()
}

/// Carves `edit`, a `Carve` made in `made_in`, from every hunk of every
/// site it reaches, each read in its own site's frame. What is left of a
/// hunk splits by component; what was cut is counted, and released as
/// moving hunks when `to` is `Heap`. `held` is the edit's content when it
/// is by content; `weight` is a material's mass for centroids.
///
/// # Errors
///
/// The edit is not a carve, a hunk's content is not held, the site
/// counter runs out, or a child leaves the placement range.
#[allow(clippy::too_many_arguments)]
pub fn carve<A: Atlas + ?Sized>(
    a: &A,
    made_in: SiteId,
    edit: &Edit,
    held: Option<&HunkContent>,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
    to: MatterTo,
) -> Result<Carved> {
    if edit.op != Op::Carve {
        return Err("only a carve cuts hunks".into());
    }
    let mut carved = Carved::default();
    let empty = store::empty(0);
    for (site, copy) in store::copies(a, made_in, edit) {
        let table = tables.get(&site).cloned().unwrap_or_default();
        let mut hit = Vec::new();
        for hunk in table.all(a, site)?.into_values() {
            let content = table
                .content(a, hunk.content)
                .ok_or("a hunk whose content its site does not hold")?
                .clone();
            let cut = voxels_inside(&hunk, &content, &copy, held);
            if !cut.is_empty() {
                hit.push((hunk, content, cut));
            }
        }
        if hit.is_empty() {
            continue;
        }
        let store = stores.get(&site).unwrap_or(&empty);
        for (hunk, content, cut) in hit {
            let below = support(a, site, &hunk, &content, store, tables)?;
            let table = tables.entry(site).or_default();
            let held_by = anchors(table, hunk.id);
            carved.cut.insert((site, hunk.id), counted(&content, &cut));
            let remaining = without(&content, &cut);
            let done = split(
                table, &hunk, &remaining, &held_by, &below, settings, weight, act,
            )?;
            carved.children.insert(
                (site, hunk.id),
                done.children.iter().map(|c| c.hunk.id).collect(),
            );
            for c in &done.children {
                carved.offsets.insert((site, c.hunk.id), c.offset);
            }
            if to == MatterTo::Heap {
                let mut heap = Hunk {
                    rest: Rest::Moving,
                    ..hunk.clone()
                };
                heap.id = table.allocate()?;
                let pieces = split(
                    table,
                    &heap,
                    &only(&content, &cut),
                    &BTreeSet::new(),
                    &BTreeSet::new(),
                    settings,
                    weight,
                    act,
                )?;
                carved.heaped.insert(
                    (site, hunk.id),
                    pieces.children.iter().map(|c| c.hunk.id).collect(),
                );
                settle(a, site, table, Some(hunk.id), done, &mut carved)?;
                settle(a, site, table, None, pieces, &mut carved)?;
            } else {
                settle(a, site, table, Some(hunk.id), done, &mut carved)?;
            }
        }
    }
    Ok(carved)
}

/// A content of `cells`, world cells in a site's frame, and its local
/// origin: the cells' lowest corner, so the content is unturned there.
fn gathered(cells: &[([i64; 3], u8)]) -> (HunkContent, [i64; 3]) {
    let lo = [0, 1, 2].map(|k| cells.iter().map(|(c, _)| c[k]).min().unwrap_or(0));
    let hi = [0, 1, 2].map(|k| cells.iter().map(|(c, _)| c[k] + 1).max().unwrap_or(1));
    let map: BTreeMap<[i64; 3], u8> = cells.iter().copied().collect();
    let size = [0, 1, 2].map(|k| (hi[k] - lo[k]) as u32);
    let content = HunkContent::from_fn(size, |v| {
        map.get(&[0, 1, 2].map(|k| lo[k] + i64::from(v[k])))
            .copied()
            .unwrap_or(AIR)
    });
    (content, lo)
}

/// Moving hunks made of loose `cells` of `site`, world cells with their
/// materials: split by component, over-cap pieces joined `Fixed`, each
/// unturned at its cells' place.
fn loose<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    table: &mut HunkTable,
    cells: &[([i64; 3], u8)],
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
    carved: &mut Carved,
) -> Result<()> {
    if cells.is_empty() {
        return Ok(());
    }
    let (content, origin) = gathered(cells);
    let seed = Hunk {
        id: table.allocate()?,
        content: content.volume_ref(),
        pivot: [0; 3],
        placement: Placement {
            at: origin.map(|c| c * MOTION_SCALE),
            orientation: Orientation::Cube(identity()),
        },
        rest: Rest::Moving,
        cause: act,
        origin: None,
        revision: 0,
    };
    let done = split(
        table,
        &seed,
        &content,
        &BTreeSet::new(),
        &BTreeSet::new(),
        settings,
        weight,
        act,
    )?;
    settle(a, site, table, None, done, carved)
}

/// The cells a store write turned from solid to air, by site.
pub fn opened<A: Atlas + ?Sized>(
    a: &A,
    patches: &BTreeMap<SiteId, Patches>,
) -> Result<BTreeMap<SiteId, Vec<([i64; 3], u8)>>> {
    let m = a.materials()?;
    let mut out: BTreeMap<SiteId, Vec<([i64; 3], u8)>> = BTreeMap::new();
    for (site, patches) in patches {
        for (chunk, patch) in patches {
            for change in &patch.changes {
                let solid = change.previous != m.air && change.previous != m.water;
                if solid && change.value == m.air {
                    let at = [0, 1, 2].map(|k| chunk[k] * store::EDGE + i64::from(change.cell[k]));
                    out.entry(*site).or_default().push((at, change.previous));
                }
            }
        }
    }
    Ok(out)
}

/// The store matter a carve opened, released under `MatterTo::Heap` as
/// moving hunks beside the cut, by component.
///
/// # Errors
///
/// The site counter runs out.
pub fn heap<A: Atlas + ?Sized>(
    a: &A,
    opened: &BTreeMap<SiteId, Vec<([i64; 3], u8)>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
) -> Result<Carved> {
    let mut carved = Carved::default();
    for (site, cells) in opened {
        let table = tables.entry(*site).or_default();
        loose(a, *site, table, cells, settings, weight, act, &mut carved)?;
    }
    Ok(carved)
}

/// Lifts the islands a carve left: for each site the carve opened, the
/// flood from its opened cells finds them, each is cut from the store as a
/// recorded `Carve` over its content and held by new moving hunks.
///
/// # Errors
///
/// The store refuses the cut, or the site counter runs out.
#[allow(clippy::too_many_arguments)]
pub fn lift_islands<A: Atlas + ?Sized>(
    a: &A,
    opened: &BTreeMap<SiteId, Vec<([i64; 3], u8)>>,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
    retain: usize,
) -> Result<Carved> {
    let mut carved = Carved::default();
    let m = a.materials()?;
    for (site, cells) in opened {
        let Some(store) = stores.get(site) else {
            continue;
        };
        let cut: Vec<[i64; 3]> = cells.iter().map(|(c, _)| *c).collect();
        for island in islands(
            a,
            *site,
            store,
            &cut,
            settings.connectivity,
            settings.flood_budget,
        )? {
            let (content, origin) = gathered(&island);
            let record = Edit {
                op: Op::Carve,
                shape: Shape::Content {
                    content: content.volume_ref(),
                    at: origin,
                    rotation: identity(),
                    flipped: false,
                },
            };
            let air: BTreeMap<[i64; 3], u8> = island.iter().map(|(c, _)| (*c, m.air)).collect();
            store::put(a, stores, BTreeMap::from([(*site, air)]), retain)?;
            let table = tables.entry(*site).or_default();
            let before = carved.made.len();
            loose(a, *site, table, &island, settings, weight, act, &mut carved)?;
            let first = carved
                .made
                .get(before)
                .map(|(_, id)| *id)
                .ok_or("an island that made no hunk")?;
            carved.islands.push((*site, record, first));
        }
    }
    Ok(carved)
}

/// Lifts the store solid inside `edit`'s shape, made in `made_in`, out of
/// the ground into moving hunks (a GM's lift, the inverse of a weld): the
/// cells are cut from every store the shape reaches and gathered by
/// component. A lift by content reads the cells back through the shape's
/// own turn, so a weld then a lift at the same place returns the same
/// content; any other shape gathers them unturned. `held` is the shape's
/// content when it is by content.
///
/// # Errors
///
/// The store refuses the cut, a content shape's content is not given, or
/// the site counter runs out.
#[allow(clippy::too_many_arguments)]
pub fn lift<A: Atlas + ?Sized>(
    a: &A,
    made_in: SiteId,
    edit: &Edit,
    held: Option<&HunkContent>,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
    retain: usize,
) -> Result<Carved> {
    let m = a.materials()?;
    let cut = Edit {
        op: Op::Carve,
        shape: edit.shape.clone(),
    };
    let reach = store::cells_holding(a, made_in, &cut, held)?;
    let empty = store::empty(0);
    let mut solid: BTreeMap<SiteId, Vec<([i64; 3], u8)>> = BTreeMap::new();
    for (site, cells) in &reach {
        let baseline = Baseline::of(a, *site)?;
        let store = stores.get(site).unwrap_or(&empty);
        for at in cells.keys() {
            let was = store::material(store, &baseline, *at);
            if was != m.air && was != m.water {
                solid.entry(*site).or_default().push((*at, was));
            }
        }
    }
    let air = solid
        .iter()
        .map(|(site, cells)| (*site, cells.iter().map(|(c, _)| (*c, m.air)).collect()))
        .collect();
    store::put(a, stores, air, retain)?;
    let mut carved = Carved::default();
    for (site, cells) in &solid {
        let table = tables.entry(*site).or_default();
        match (&edit.shape, held) {
            (
                Shape::Content {
                    at,
                    rotation,
                    flipped: false,
                    ..
                },
                Some(c),
            ) if *site == made_in => {
                let world: BTreeMap<[i64; 3], u8> = cells.iter().copied().collect();
                let content = HunkContent::from_fn(c.size, |v| {
                    let w = rotation.cell(v.map(i64::from));
                    world
                        .get(&[0, 1, 2].map(|k| at[k] + w[k]))
                        .copied()
                        .unwrap_or(AIR)
                });
                let seed = Hunk {
                    id: table.allocate()?,
                    content: content.volume_ref(),
                    pivot: [0; 3],
                    placement: Placement {
                        at: at.map(|c| c * MOTION_SCALE),
                        orientation: Orientation::Cube(*rotation),
                    },
                    rest: Rest::Moving,
                    cause: act,
                    origin: None,
                    revision: 0,
                };
                let done = split(
                    table,
                    &seed,
                    &content,
                    &BTreeSet::new(),
                    &BTreeSet::new(),
                    settings,
                    weight,
                    act,
                )?;
                settle(a, *site, table, None, done, &mut carved)?;
            },
            _ => loose(a, *site, table, cells, settings, weight, act, &mut carved)?,
        }
    }
    Ok(carved)
}
