// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Sections and object damage (destructible volumes brief §11.3): the unit
//! an attack damages is the solid of `Ground` or of a hunk inside one
//! square's box. Partial damage is kept in the site record under the thing
//! damaged; a hunk's sections lie on its own grid from its local origin,
//! so damage moves and turns with it, and a split gives each child the
//! damage of the sections it holds. At zero a section's solid is carved
//! with its matter heaped beside the cut. The edition's statistics (hit
//! points, hardness, immunities) are the rules layer's: a strike arrives
//! here as hits already read by them.

use crate::{Result, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{CubeRotation, HunkContent, HunkId, Rest};
use isometer_space::hunks::{Carved, MatterTo, voxels_inside};
use isometer_space::{Atlas, Edit, Op, Shape, store};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What a section belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SectionKey {
    /// The ground inside one square's box at one level of the site's grid.
    Ground { square: [i32; 2], level: i32 },
    /// A hunk's own section grid, `cells_per_square` voxels a side from its
    /// local origin.
    Hunk { hunk: HunkId, section: [u16; 3] },
}

/// A site's section grid: the board lattice fixed when a battlemap was
/// lifted from it (brief §11.1), as an origin in site frame and the cells
/// a square's side and a level's height hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionGrid {
    pub origin: [i64; 3],
    pub cells_per_square: u32,
}

impl SectionGrid {
    fn side(&self) -> i64 {
        i64::from(self.cells_per_square.max(1))
    }

    /// The ground section holding `cell`.
    pub fn ground(&self, cell: [i64; 3]) -> Option<SectionKey> {
        let s = self.side();
        let at = |k: usize| i32::try_from((cell[k] - self.origin[k]).div_euclid(s)).ok();
        Some(SectionKey::Ground {
            square: [at(0)?, at(2)?],
            level: at(1)?,
        })
    }

    /// A ground section's box, `[lo, hi)` in site cells.
    pub fn ground_box(&self, square: [i32; 2], level: i32) -> [[i64; 3]; 2] {
        let s = self.side();
        let lo = [
            self.origin[0] + i64::from(square[0]) * s,
            self.origin[1] + i64::from(level) * s,
            self.origin[2] + i64::from(square[1]) * s,
        ];
        [lo, lo.map(|c| c + s)]
    }

    /// The section of a hunk's voxel `v` on its own grid.
    pub fn of_voxel(&self, v: [u32; 3]) -> [u16; 3] {
        let s = self.cells_per_square.max(1);
        v.map(|c| u16::try_from(c / s).unwrap_or(u16::MAX))
    }
}

/// A site's sections: its grid, and the hit points left in each damaged
/// section. A section with no entry is whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteSections {
    pub grid: SectionGrid,
    /// Saved as a list, since a save's maps take string keys.
    #[serde(with = "pairs", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub left: BTreeMap<SectionKey, u64>,
}

/// Each site's sections. Absent from runs with no strike.
pub type Sections = BTreeMap<Id, SiteSections>;

mod pairs {
    use super::SectionKey;
    use serde::{Deserialize, Deserializer, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer>(
        m: &BTreeMap<SectionKey, u64>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(m.iter())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<SectionKey, u64>, D::Error> {
        Ok(Vec::<(SectionKey, u64)>::deserialize(d)?
            .into_iter()
            .collect())
    }
}

/// A section a shape meets: its key and every solid cell it holds, in
/// site frame, with its material.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub key: SectionKey,
    pub cells: Vec<([i64; 3], u8)>,
}

/// One section struck: the hit points the edition gives it whole, and the
/// damage it takes after the edition's hardness, threshold and immunities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionHit {
    pub key: SectionKey,
    pub hit_points: u64,
    pub damage: u64,
}

/// Carries damage across a carve: each child of a carved hunk takes, for
/// each of its sections, the least hit points left among the parent's
/// sections whose voxels it holds; a hunk carved to nothing takes its
/// damage with it.
pub(super) fn follow<A: Atlas + ?Sized>(
    sections: &mut Sections,
    a: &A,
    tables: &BTreeMap<Id, isometer_space::hunks::HunkTable>,
    carved: &Carved,
) -> Result<()> {
    for ((site, parent), children) in &carved.children {
        let Some(s) = sections.get_mut(site) else {
            continue;
        };
        let grid = s.grid;
        let held: BTreeMap<[u16; 3], u64> = s
            .left
            .iter()
            .filter_map(|(k, left)| match k {
                SectionKey::Hunk { hunk, section } if hunk == parent => Some((*section, *left)),
                _ => None,
            })
            .collect();
        if held.is_empty() {
            continue;
        }
        s.left
            .retain(|k, _| !matches!(k, SectionKey::Hunk { hunk, .. } if hunk == parent));
        let Some(table) = tables.get(site) else {
            continue;
        };
        for child in children {
            let offset = carved
                .offsets
                .get(&(*site, *child))
                .copied()
                .unwrap_or([0; 3]);
            let Some(hunk) = table.get(a, *site, *child)? else {
                continue;
            };
            let content = table
                .content(a, hunk.content)
                .ok_or("a child with no content")?;
            for (v, _) in content.solid() {
                let was = grid.of_voxel([0, 1, 2].map(|k| v[k] + offset[k]));
                let Some(left) = held.get(&was) else {
                    continue;
                };
                let key = SectionKey::Hunk {
                    hunk: *child,
                    section: grid.of_voxel(v),
                };
                let slot = s.left.entry(key).or_insert(*left);
                *slot = (*slot).min(*left);
            }
        }
    }
    for (site, gone) in &carved.gone {
        if let Some(s) = sections.get_mut(site) {
            s.left
                .retain(|k, _| !matches!(k, SectionKey::Hunk { hunk, .. } if hunk == gone));
        }
    }
    Ok(())
}

impl Simulation {
    /// The sections of `site` that `shape` meets on `grid`: ground sections
    /// holding a solid cell inside it, and sections of resting hunks with a
    /// voxel inside it, each with all its solid cells.
    pub fn sections_in(&self, site: Id, grid: SectionGrid, shape: &Shape) -> Result<Vec<Section>> {
        let view = View::over(&self.genesis, &self.state.sites)?;
        let m = view.materials()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let held = self.state.stores.get(&site).unwrap_or(&empty);
        let solid = |mat: u8| mat != m.air && mat != m.water;
        let [lo, hi] = shape.extent(&view)?;
        let mut hit = BTreeSet::new();
        for x in lo[0]..hi[0] {
            for y in lo[1]..hi[1] {
                for z in lo[2]..hi[2] {
                    let c = [x, y, z];
                    if shape.holds(None, c) && solid(store::material(held, &baseline, c)) {
                        hit.extend(grid.ground(c));
                    }
                }
            }
        }
        let mut out = Vec::new();
        for key in hit {
            let SectionKey::Ground { square, level } = key else {
                continue;
            };
            let [blo, bhi] = grid.ground_box(square, level);
            let mut cells = Vec::new();
            for x in blo[0]..bhi[0] {
                for y in blo[1]..bhi[1] {
                    for z in blo[2]..bhi[2] {
                        let mat = store::material(held, &baseline, [x, y, z]);
                        if solid(mat) {
                            cells.push(([x, y, z], mat));
                        }
                    }
                }
            }
            out.push(Section { key, cells });
        }
        let probe = Edit {
            op: Op::Carve,
            shape: shape.clone(),
        };
        for (hunk, content) in self.site_hunks(site)?.0 {
            if !matches!(hunk.rest, Rest::Resting { .. }) {
                continue;
            }
            let Some(footprint) = hunk.footprint(&content) else {
                continue;
            };
            let inside: BTreeSet<[u16; 3]> = voxels_inside(&hunk, &content, &probe, None)
                .into_iter()
                .map(|v| grid.of_voxel(v))
                .collect();
            let mut by: BTreeMap<[u16; 3], Vec<([i64; 3], u8)>> = BTreeMap::new();
            for ((v, _), cell) in content.solid().zip(footprint) {
                let section = grid.of_voxel(v);
                if inside.contains(&section) {
                    by.entry(section).or_default().push(cell);
                }
            }
            out.extend(by.into_iter().map(|(section, cells)| Section {
                key: SectionKey::Hunk {
                    hunk: hunk.id,
                    section,
                },
                cells,
            }));
        }
        Ok(out)
    }

    /// Strikes sections of `site` on `grid` by `by`: each hit takes its
    /// damage from the hit points left (its whole hit points when
    /// undamaged); a section brought to zero has its solid carved, its
    /// matter heaped beside the cut, and splits and islands follow. Returns
    /// the sections emptied. A site's grid is fixed by its first strike.
    pub fn strike(
        &mut self,
        site: Id,
        grid: SectionGrid,
        hits: &[SectionHit],
        by: EditBy,
    ) -> Result<Vec<SectionKey>> {
        if grid.cells_per_square == 0 {
            return Err("a section grid of no cells".into());
        }
        if self
            .state
            .sections
            .get(&site)
            .is_some_and(|s| s.grid != grid)
        {
            return Err("a site's section grid is fixed".into());
        }
        let mut sections = self.state.sections.clone();
        let s = sections.entry(site).or_insert(SiteSections {
            grid,
            left: BTreeMap::new(),
        });
        let mut emptied = Vec::new();
        for hit in hits {
            let left = s.left.get(&hit.key).copied().unwrap_or(hit.hit_points);
            match left.saturating_sub(hit.damage) {
                0 => {
                    s.left.remove(&hit.key);
                    if !emptied.contains(&hit.key) {
                        emptied.push(hit.key);
                    }
                },
                n => {
                    s.left.insert(hit.key, n);
                },
            }
        }
        let cells = self.emptied_cells(site, grid, &emptied)?;
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        if cells.is_empty() {
            self.state.sections = sections;
            return Ok(emptied);
        }
        let (content, at) = content_of(&cells);
        let edit = Edit {
            op: Op::Carve,
            shape: Shape::Content {
                content: content.volume_ref(),
                at,
                rotation: identity(),
                flipped: false,
            },
        };
        self.hand(site, by)?;
        let saved = std::mem::replace(&mut self.state.sections, sections);
        let done = self
            .work(site, &edit, by, MatterTo::Heap, false, Some(content))
            .and_then(|w| self.keep(w, by));
        if let Err(why) = done {
            self.state.sections = saved;
            return Err(why);
        }
        Ok(emptied)
    }

    /// The solid cells of `keys` as they stand.
    fn emptied_cells(
        &self,
        site: Id,
        grid: SectionGrid,
        keys: &[SectionKey],
    ) -> Result<BTreeMap<[i64; 3], u8>> {
        let mut out = BTreeMap::new();
        if keys.is_empty() {
            return Ok(out);
        }
        let view = View::over(&self.genesis, &self.state.sites)?;
        let m = view.materials()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let held = self.state.stores.get(&site).unwrap_or(&empty);
        let hunks = self.site_hunks(site)?.0;
        for key in keys {
            match *key {
                SectionKey::Ground { square, level } => {
                    let [lo, hi] = grid.ground_box(square, level);
                    for x in lo[0]..hi[0] {
                        for y in lo[1]..hi[1] {
                            for z in lo[2]..hi[2] {
                                let mat = store::material(held, &baseline, [x, y, z]);
                                if mat != m.air && mat != m.water {
                                    out.insert([x, y, z], mat);
                                }
                            }
                        }
                    }
                },
                SectionKey::Hunk { hunk, section } => {
                    let (h, content) = hunks
                        .iter()
                        .find(|(h, _)| h.id == hunk)
                        .ok_or("a struck hunk the site does not hold")?;
                    let footprint = h.footprint(content).ok_or("a struck hunk not at rest")?;
                    for ((v, _), (cell, mat)) in content.solid().zip(footprint) {
                        if grid.of_voxel(v) == section {
                            out.insert(cell, mat);
                        }
                    }
                },
            }
        }
        Ok(out)
    }
}

/// Cells as content unturned at its lowest corner.
pub(crate) fn content_of(cells: &BTreeMap<[i64; 3], u8>) -> (HunkContent, [i64; 3]) {
    let lo = [0, 1, 2].map(|k| cells.keys().map(|c| c[k]).min().unwrap_or(0));
    let hi = [0, 1, 2].map(|k| cells.keys().map(|c| c[k] + 1).max().unwrap_or(1));
    let size = [0, 1, 2].map(|k| (hi[k] - lo[k]) as u32);
    let content = HunkContent::from_fn(size, |v| {
        cells
            .get(&[0, 1, 2].map(|k| lo[k] + i64::from(v[k])))
            .copied()
            .unwrap_or(isometer_core::ground::AIR)
    });
    (content, lo)
}

pub(super) fn identity() -> CubeRotation {
    CubeRotation::all().next().expect("the cube has rotations")
}
