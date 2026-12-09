// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The table's hand on a site's volume (destructible volumes brief §12.3):
//! brushes, lift and weld, arranging, prefabs and removal, run alike by the
//! sim and by a sim-off board (a brush is an edit, whose geometry is
//! [`crate::hunks::apply`]). Every act is kept with a [`Receipt`] whose
//! inverse is an exact write of what it changed, and is admitted against
//! what its preview [`Seen`].

use crate::edit::{Edit, Op, Shape};
use crate::hunks::{
    self, Applied, Carved, HunkTable, MatterTo, admit, centroid, lift_islands, on_cells, settle,
    support, unsupported,
};
use crate::store::{self, Baseline, Patches, SiteStore, VoxelPatch};
use crate::{Atlas, Result, SiteId};
use isometer_core::hunk::{
    ActId, CubeRotation, Hunk, HunkContent, HunkId, Rest, Settings, Support,
};
use nisus::VoxelCellChange;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod receipt;
mod seen;
pub use receipt::undo;
pub use seen::{Reach, reach, reach_edit};

/// A table act on one site (brief §12.3). Pour and ignite are the sim's
/// cell grain, not acts on the volume.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableAct {
    /// An edit over a shape: carve, fill, or stamp (a paint is a stamp of
    /// the cells it recolours). `content` is a content shape's, which no
    /// table holds; a carve's matter goes to `to`.
    Brush {
        edit: Edit,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<HunkContent>,
        #[serde(default)]
        to: MatterTo,
    },
    /// Cuts the solid inside `shape` out of the ground into moving hunks
    /// by component: the inverse of a weld.
    Lift { shape: Shape },
    /// Stamps resting hunk `hunk` back into the ground.
    Weld { hunk: HunkId },
    /// Puts hunk `hunk` to rest under `rotation` with its local origin at
    /// cell `at`, dropping whole cells until something holds it.
    Arrange {
        hunk: HunkId,
        rotation: CubeRotation,
        at: [i64; 3],
    },
    /// Makes a hunk of a prefab's `content`, put to rest as `Arrange` puts
    /// one.
    Spawn {
        content: HunkContent,
        rotation: CubeRotation,
        at: [i64; 3],
    },
    /// Takes hunk `hunk` out of the site.
    Remove { hunk: HunkId },
}

/// What a table act did to the hunks, beyond the store cells its receipt
/// holds: what the sim books.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Acted {
    /// A brush's geometry.
    pub applied: Option<Applied>,
    /// Hunks made out of the ground: a lift's and the islands it left.
    pub lifted: Carved,
    /// A spawned prefab's hunk.
    pub spawned: Option<(SiteId, HunkId)>,
    /// A hunk taken out, welded or removed.
    pub taken: Option<(SiteId, HunkId)>,
    /// The records kept, each made in its site: a brush's edit, a lift's
    /// cut, the islands either left, and each weld's stamp.
    pub records: Vec<(SiteId, Edit)>,
}

/// One hunk an act changed: as it was, with its content (`None` when the
/// act made it), and its revision after (`None` when the act took it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub before: Option<(Hunk, HunkContent)>,
    pub after: Option<u64>,
}

/// What an act changed, kept so its inverse is an exact write (brief
/// §6.1): the store patches with each cell's previous value, and each hunk
/// it changed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub patches: BTreeMap<SiteId, Patches>,
    pub hunks: BTreeMap<SiteId, BTreeMap<HunkId, Change>>,
}

/// What a preview read (brief §12.3): the store revision of each site and
/// the revision of each hunk its act reached. A commit is refused as stale
/// when a brick or hunk it reaches changed since.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub stores: BTreeMap<SiteId, u64>,
    pub hunks: BTreeMap<SiteId, BTreeMap<HunkId, u64>>,
}

/// Does `act` on `site` on the stores and tables. `weight` is a material's
/// mass for pivots and pieces; `act_id` the cause a moving hunk takes.
///
/// # Errors
///
/// No such hunk; a weld of one not resting or in a world that does not
/// weld; a placement that overlaps, leaves the site or finds no support in
/// the snap radius; a store refusal or a site counter run out. Callers work
/// on copies.
#[allow(clippy::too_many_arguments)]
pub fn act<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    act: &TableAct,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act_id: Option<ActId>,
) -> Result<Acted> {
    let retain = settings.store_log as usize;
    let mut out = Acted::default();
    match act {
        TableAct::Brush { edit, content, to } => {
            if matches!(to, MatterTo::Source | MatterTo::Products) {
                return Err("a source or a burn's products are the sim's".into());
            }
            let held = match content {
                Some(c) => Some(c.clone()),
                None => match &edit.shape {
                    Shape::Content { content, .. } => tables
                        .values()
                        .find_map(|t| t.content(a, *content))
                        .cloned(),
                    _ => None,
                },
            };
            let applied = hunks::apply(
                a,
                site,
                edit,
                held.as_ref(),
                stores,
                tables,
                settings,
                weight,
                act_id,
                *to,
            )?;
            out.records.push((site, edit.clone()));
            out.records.extend(
                applied
                    .islands
                    .islands
                    .iter()
                    .map(|(s, e, _)| (*s, e.clone())),
            );
            for s in applied.touched() {
                for (_, stamp) in hunks::cap(a, s, stores, tables, settings, &BTreeSet::new())? {
                    out.records.extend(stamp.map(|e| (s, e)));
                }
            }
            out.applied = Some(applied);
        },
        TableAct::Lift { shape } => {
            let edit = Edit {
                op: Op::Carve,
                shape: shape.clone(),
            };
            let held = match shape {
                Shape::Content { content, .. } => tables
                    .values()
                    .find_map(|t| t.content(a, *content))
                    .cloned(),
                _ => None,
            };
            let opened = solid_in(a, site, &edit, held.as_ref(), stores)?;
            out.lifted = hunks::lift(
                a,
                site,
                &edit,
                held.as_ref(),
                stores,
                tables,
                settings,
                weight,
                act_id,
                retain,
            )?;
            out.records.push((site, edit));
            let islands =
                lift_islands(a, &opened, stores, tables, settings, weight, act_id, retain)?;
            out.records
                .extend(islands.islands.iter().map(|(s, e, _)| (*s, e.clone())));
            out.lifted.made.extend(islands.made);
            out.lifted.islands.extend(islands.islands);
            let sites = opened.keys().copied().collect();
            unsupported(a, &sites, stores, tables, act_id)?;
        },
        TableAct::Weld { hunk } => {
            if !settings.weld {
                return Err("this world does not weld".into());
            }
            let (stamp, _) = hunks::weld(a, site, *hunk, stores, tables, retain)?;
            out.records.push((site, stamp));
            out.taken = Some((site, *hunk));
        },
        TableAct::Arrange { hunk, rotation, at } => {
            let table = tables.get(&site).ok_or("a site with no hunks")?;
            let was = table
                .get(a, site, *hunk)?
                .ok_or("a hunk the site does not hold")?;
            if matches!(was.rest, Rest::Held { .. }) {
                return Err("a held hunk is its holder's to move".into());
            }
            let content = table
                .content(a, was.content)
                .ok_or("a hunk with no content")?
                .clone();
            let mut moved = was.clone();
            moved.placement = on_cells(*rotation, *at, was.pivot);
            let placed = rest(a, site, stores, tables, moved, &content, settings)?;
            tables
                .get_mut(&site)
                .expect("read above")
                .put(a, site, placed, content)?;
            unsupported(a, &BTreeSet::from([site]), stores, tables, act_id)?;
        },
        TableAct::Spawn {
            content,
            rotation,
            at,
        } => {
            if content.solid().next().is_none() {
                return Err("a prefab with no solid voxel".into());
            }
            let cap = settings.size_cap;
            if content.size.iter().any(|s| *s > cap) {
                return Err("a prefab past the size cap".into());
            }
            let table = tables.entry(site).or_default();
            let pivot = centroid(content, weight);
            let made = Hunk {
                id: table.allocate()?,
                content: content.volume_ref(),
                pivot,
                placement: on_cells(*rotation, *at, pivot),
                rest: Rest::Moving,
                cause: act_id,
                origin: None,
                revision: 0,
            };
            let placed = rest(a, site, stores, tables, made, content, settings)?;
            out.spawned = Some((site, placed.id));
            tables
                .get_mut(&site)
                .expect("made above")
                .put(a, site, placed, content.clone())?;
        },
        TableAct::Remove { hunk } => {
            tables
                .get_mut(&site)
                .ok_or("a site with no hunks")?
                .remove(a, site, *hunk)?;
            out.taken = Some((site, *hunk));
            unsupported(a, &BTreeSet::from([site]), stores, tables, act_id)?;
        },
    }
    Ok(out)
}

/// `hunk` put to rest where it is placed, or dropped whole cells to the
/// first support (the integer settle), with its footprint clear.
fn rest<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &BTreeMap<SiteId, HunkTable>,
    mut hunk: Hunk,
    content: &HunkContent,
    settings: &Settings,
) -> Result<Hunk> {
    hunk.rest = Rest::Resting {
        on: Support::Ground,
    };
    let mut others = tables.clone();
    if let Some(t) = others.get_mut(&site)
        && t.get(a, site, hunk.id)?.is_some()
    {
        t.remove(a, site, hunk.id)?;
    }
    admit(a, site, stores, &others, &hunk, content)?;
    if let Some(on) = support(a, site, stores, &others, &hunk, content)? {
        hunk.rest = Rest::Resting { on };
        return Ok(hunk);
    }
    settle(a, site, stores, &others, &hunk, content, settings)?
        .ok_or_else(|| "nothing holds it inside the snap radius".into())
}

/// Cells by site, each with its material.
type SiteCells = BTreeMap<SiteId, Vec<([i64; 3], u8)>>;

/// The store cells `edit` reaches that hold solid now, by site: what a
/// lift will open.
fn solid_in<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    edit: &Edit,
    held: Option<&HunkContent>,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
) -> Result<SiteCells> {
    let m = a.materials()?;
    let empty = store::empty(0);
    let mut out = SiteCells::new();
    for (s, cells) in store::cells_holding(a, site, edit, held)? {
        let baseline = Baseline::of(a, s)?;
        let st = stores.get(&s).unwrap_or(&empty);
        for at in cells.keys() {
            let was = store::material(st, &baseline, *at);
            if was != m.air && was != m.water {
                out.entry(s).or_default().push((*at, was));
            }
        }
    }
    Ok(out)
}
