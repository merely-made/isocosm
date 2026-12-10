// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Severed parts as hunks (destructible volumes brief §8, Bodies 13). When a
//! part loses every cell its subtree is tombstoned as before, and each part
//! of the fragment lies as a hunk where it stood, filled by case 1299's
//! rule from the primitives the form grammar gives it (hunks D8): its
//! role's or its name's shape block, read with the genes its lineage's
//! form genome scopes to it in that member. The content is the part's own
//! frame, turned as the part stood; each voxel is the material the world
//! maps its tissue's dead class to. Neighbours are joined by `Ball` joints
//! mirroring the attachments. The fragment
//! entity stays (hunks D9): a hunk's books are its part's ledger, read in
//! place, so rot and the dead-stock mouths go on reaching it; a carve
//! debits that ledger. A part's hunk goes when its matter is gone, its
//! fragment is gone, or a living fragment is placed as a seedling. A carve
//! never meets a living part.

use crate::{Result, schema::*, simulation::Simulation, spatial::embodiment::Box3, terrain::View};
use isometer_core::form::FormPart;
use isometer_core::hunk::{
    self as h, Anchor, CubeRotation, Hunk, HunkId, Joint, JointKind, MOTION_SCALE,
};
use isometer_core::hunk::{Orientation, Placement, Rest};
use isometer_space::hunks::HunkTable;
use std::collections::BTreeMap;

/// Severed parts lying as hunks, by site: the fragment and its part whose
/// ledger is the hunk's books.
pub type Parts = BTreeMap<Id, BTreeMap<HunkId, (Id, PartId)>>;

/// The dead classes' keys a world's tissue map is keyed by.
pub const TISSUES: [&str; 3] = ["dead:litter", "dead:wood", "dead:carrion"];

/// A severed subtree's geometry, taken as it stood before the body let it
/// go: each of the fragment's parts, and a `Ball` joint per attachment at
/// the child's pivot, at 1/`MOTION_SCALE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Laid {
    pub site: Id,
    pub parts: Vec<LaidPart>,
    pub joints: Vec<(PartId, PartId, [i64; 3])>,
}

/// One part of a severed subtree: its id in the fragment, the box it
/// stood in, the material its tissue maps to, its form in its own frame
/// with the half-extents that frame spans, and how that frame stood
/// turned in the site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaidPart {
    pub id: PartId,
    pub bounds: Box3,
    pub material: u8,
    pub form: FormPart,
    pub half: [i32; 3],
    pub turn: CubeRotation,
}

impl LaidPart {
    /// The part's content in its own frame, every voxel its material.
    pub(crate) fn content(&self) -> h::HunkContent {
        let material = self.material;
        isometer_core::form::content(&self.form, self.half, &move |_, _| material)
    }

    /// The site cell of the content's centre: the middle of the box the
    /// part stood in, moved to the whole cells the turned content spans
    /// (an articulated part's box is its posed bounds, not its own).
    pub(crate) fn centre(&self) -> [i64; 3] {
        let [lo, hi] = self.bounds;
        let turned = self.turn.apply(self.half.map(i64::from)).map(i64::abs);
        [0, 1, 2].map(|k| (lo[k] + hi[k] - 2 * turned[k]).div_euclid(2) + turned[k])
    }
}

/// The dead class part `id` of `e` would be: wood or litter for a plant by
/// its toughness, carrion for anything else (`ecology::categories`).
fn class(e: &Entity, id: PartId) -> &'static str {
    match (e.kingdom.as_str(), crate::ecology::tough(e, id)) {
        ("kingdom:flora", true) => TISSUES[1],
        ("kingdom:flora", false) => TISSUES[0],
        _ => TISSUES[2],
    }
}

/// Whether `link` names a part that still lies as a hunk: its fragment is
/// present, holds matter in that part, and is not a placed living body.
fn lies(sim: &Simulation, (fragment, part): (Id, PartId)) -> bool {
    let Some(e) = sim.state.population.get(fragment) else {
        return false;
    };
    let held = e
        .parts
        .get(&part)
        .is_some_and(|p| p.matter.values().any(|n| *n > 0));
    held && !(e.alive && sim.state.spatial_poses.contains_key(&fragment))
}

impl Simulation {
    /// What severing `part` from `entity`, standing as `e`, lays: `None`
    /// where the world maps no tissue or the body stands at no pose in its
    /// site. A part whose box passes the size cap, or whose class the world
    /// does not map, lies as nothing.
    pub(crate) fn laid(&self, entity: Id, e: &Entity, part: PartId) -> Option<Laid> {
        let tissues = &self.genesis.world.tissues;
        if tissues.is_empty() {
            return None;
        }
        let site = e.resident_site()?;
        let at = self
            .state
            .spatial_poses
            .get(&entity)
            .filter(|r| r.site == site)?;
        let doc = e.body.as_ref()?;
        let boxes = crate::spatial::embodiment::part_boxes(doc, &at.pose).ok()?;
        let subtree = doc.descendants(part);
        let ids: BTreeMap<PartId, PartId> = subtree
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, PartId(i as u32)))
            .collect();
        let cap = i64::from(self.genesis.world.hunks.size_cap);
        let mut laid = Laid {
            site,
            parts: Vec::new(),
            joints: Vec::new(),
        };
        for old in &subtree {
            let Some([lo, hi]) = boxes.get(old).copied() else {
                continue;
            };
            let Some(material) = tissues.get(class(e, *old)) else {
                continue;
            };
            let (Some(form), Some(yaw)) = (self.part_form(e, *old), doc.world_yaw(*old)) else {
                continue;
            };
            if (0..3)
                .any(|k| 2 * i64::from(form.half[k]) > cap || form.half[k] <= 0 || hi[k] <= lo[k])
            {
                continue;
            }
            laid.parts.push(LaidPart {
                id: ids[old],
                bounds: [lo, hi],
                material: *material,
                form: form.express(),
                half: form.half,
                turn: CubeRotation::from_yaw(at.pose.yaw.compose(yaw)),
            });
        }
        for old in subtree.iter().filter(|id| **id != part) {
            let Some(parent) = doc
                .part(*old)
                .and_then(|p| p.attachment.as_ref())
                .map(|a| a.parent)
            else {
                continue;
            };
            let Some(pivot) = doc.world_pivot(*old) else {
                continue;
            };
            let Ok(turned) = crate::spatial::rotate_offset(at.pose.yaw, pivot.map(i64::from))
            else {
                continue;
            };
            let point = [0, 1, 2].map(|k| (at.pose.at[k] + turned[k]) * MOTION_SCALE);
            laid.joints.push((ids[&parent], ids[old], point));
        }
        Some(laid)
    }

    /// Lays `laid` as the hunks of `fragment`, each moving from the box it
    /// stood in, its origin the fragment.
    pub(crate) fn lay(&mut self, fragment: Id, laid: &Laid) -> Result<()> {
        if laid.parts.is_empty() {
            return Ok(());
        }
        let materials = &self.genesis.world.materials;
        let weight = |m: u8| {
            materials
                .get(usize::from(m))
                .and_then(|x| x.density)
                .unwrap_or(1)
        };
        let mut tables = self.state.hunks.clone();
        let mut links = self.state.parts.clone();
        {
            let a = View::over(&self.genesis, &self.state.sites)?;
            let table: &mut HunkTable = tables.entry(laid.site).or_default();
            // Each laid part's hunk, with the site point of its content's
            // centre and how it is turned, for the joints' local anchors.
            let mut put: BTreeMap<PartId, (HunkId, [i64; 3], &LaidPart)> = BTreeMap::new();
            for part in &laid.parts {
                let content = part.content();
                if content.solid().next().is_none() {
                    continue;
                }
                let pivot = isometer_space::hunks::centroid(&content, &weight);
                let centre = part.centre().map(|c| c * MOTION_SCALE);
                // A content point p stands at `at + turn · (p − pivot)`,
                // and the content's own centre stands at `centre`.
                let own = part.half.map(|v| i64::from(v) * MOTION_SCALE);
                let off = part.turn.apply([0, 1, 2].map(|k| pivot[k] - own[k]));
                let id = table.allocate()?;
                let hunk = Hunk {
                    id,
                    content: content.volume_ref(),
                    pivot,
                    placement: Placement {
                        at: [0, 1, 2].map(|k| centre[k] + off[k]),
                        orientation: Orientation::Cube(part.turn),
                    },
                    rest: Rest::Moving,
                    cause: None,
                    origin: Some(fragment),
                    revision: 0,
                };
                table.put(&a, laid.site, hunk, content)?;
                links
                    .entry(laid.site)
                    .or_default()
                    .insert(id, (fragment, part.id));
                put.insert(part.id, (id, centre, part));
            }
            for (parent, child, point) in &laid.joints {
                let (Some(p), Some(c)) = (put.get(parent), put.get(child)) else {
                    continue;
                };
                // The joint's point in a hunk's content: back through its
                // turn from the content's centre, held inside the content.
                let local = |(id, centre, part): &(HunkId, [i64; 3], &LaidPart)| {
                    let own = part.half.map(|v| i64::from(v) * MOTION_SCALE);
                    let back = part
                        .turn
                        .inverse()
                        .apply([0, 1, 2].map(|k| point[k] - centre[k]));
                    Anchor::Hunk(
                        *id,
                        [0, 1, 2].map(|k| (own[k] + back[k]).clamp(0, 2 * own[k])),
                    )
                };
                table.joints.push(Joint {
                    a: local(p),
                    b: local(c),
                    kind: JointKind::Ball,
                });
            }
        }
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        self.state.hunks = tables;
        self.state.parts = links;
        Ok(())
    }

    /// Takes away each severed part's hunk that no longer lies: its matter
    /// gone, its fragment gone, or its living fragment placed.
    pub(crate) fn unlay_parts(&mut self) -> Result<()> {
        let gone: Vec<(Id, HunkId)> = self
            .state
            .parts
            .iter()
            .flat_map(|(site, links)| links.iter().map(move |(id, link)| (*site, *id, *link)))
            .filter(|(_, _, link)| !lies(self, *link))
            .map(|(site, id, _)| (site, id))
            .collect();
        if gone.is_empty() {
            return Ok(());
        }
        let mut tables = self.state.hunks.clone();
        let mut links = self.state.parts.clone();
        {
            let a = View::over(&self.genesis, &self.state.sites)?;
            for (site, id) in &gone {
                let table = tables
                    .get_mut(site)
                    .ok_or("a severed part's site holds no hunks")?;
                if table.get(&a, *site, *id)?.is_some() {
                    table.remove(&a, *site, *id)?;
                }
                let held = links.get_mut(site).expect("listed above");
                held.remove(id);
                if held.is_empty() {
                    links.remove(site);
                }
            }
        }
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        tables.retain(|_, t| !(t.is_bare() && t.next == 0));
        self.state.hunks = tables;
        self.state.parts = links;
        Ok(())
    }
}

/// The books of a severed part's hunk: its part's ledger, read in place.
pub(crate) fn ledger(state: &crate::simulation::State, (fragment, part): (Id, PartId)) -> Ledger {
    state
        .population
        .get(fragment)
        .and_then(|e| e.parts.get(&part))
        .map(|p| p.matter.clone())
        .unwrap_or_default()
}
