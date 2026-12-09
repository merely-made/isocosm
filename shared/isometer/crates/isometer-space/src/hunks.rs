// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A site's hunks as its record holds them, and the occupancy view they
//! compose with the store (destructible volumes brief §6.1, §6.3, §6.4; the
//! hunks plan's H4).
//!
//! A generator's hunks are derived (Schema 12): the atlas answers them from
//! genesis, and the table stores nothing for one until it is disturbed. Then
//! it holds a deviation under the same id, dropped again when the hunk
//! returns to its generated content and placement. Hunks the site counter
//! allocates (splits, lifts, prefabs, severed parts) are stored from
//! creation. Content is held by address with a count of the stored hunks
//! holding it.

mod apply;
mod carve;
mod islands;
mod occupancy;
mod snap;
mod split;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_h18;
#[cfg(test)]
mod tests_h5;
#[cfg(test)]
mod tests_h7;
mod weld;

pub use apply::{Applied, apply, cap};
pub use carve::{Carved, carve, heap, lift, lift_islands, opened, voxels_inside};
pub use islands::islands;
pub use occupancy::{Fluids, Occupancy, admit, resting_cells};
pub use snap::{nearest_grid, on_cells, settle, snap, support, unsupported, within};
pub use split::{Child, Split, centroid, components, divide, neighbours, split};
pub use weld::{is_rubble, over_cap, weld};

use crate::edit::{Edit, Op, Shape};
use crate::{Atlas, Result, SiteId};
use isometer_core::VolumeRef;
use isometer_core::hunk::{Hunk, HunkContent, HunkId, Joint, Rest};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Where a carve's matter goes (destructible volumes brief §7.2). Each
/// carve names it; none is implied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MatterTo {
    /// Digging: the actor's ledger, as an edit by an actor credits now.
    #[default]
    Carver,
    /// Breaking: rubble beside the cut (Processes 15), released as moving
    /// hunks split by component.
    Heap,
    /// A conjured cell expiring: back to its source account.
    Source,
    /// Burning: the material's declared products.
    Products,
}

/// A site's hunk table.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkTable {
    /// Hunks the site counter allocated, and deviations of derived ones.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hunks: BTreeMap<HunkId, Hunk>,
    /// Derived hunks the site no longer holds: carved away, burned, welded.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub gone: BTreeSet<HunkId>,
    /// Content by address, each with the count of stored hunks holding it.
    /// Saved as a list, the address read back from each content, since a
    /// save's maps take string keys.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "by_content"
    )]
    pub contents: BTreeMap<VolumeRef, (HunkContent, u32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<Joint>,
    /// The site counter: how many ids it has allocated. Ids are never
    /// reused.
    #[serde(default)]
    pub next: u64,
    /// The hunk-set revision: bumps on every change to the table.
    #[serde(default)]
    pub revision: u64,
}

/// A content table as a list of contents and holder counts, each content's
/// address taken from its bytes on read.
mod by_content {
    use super::{BTreeMap, HunkContent, VolumeRef};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        map: &BTreeMap<VolumeRef, (HunkContent, u32)>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(map.values())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<VolumeRef, (HunkContent, u32)>, D::Error> {
        let list: Vec<(HunkContent, u32)> = Vec::deserialize(d)?;
        Ok(list
            .into_iter()
            .map(|(c, n)| (c.volume_ref(), (c, n)))
            .collect())
    }
}

/// Whether two versions of a hunk are the same hunk at the same place,
/// whatever revisions brought them there.
fn same(a: &Hunk, b: &Hunk) -> bool {
    Hunk {
        revision: b.revision,
        ..a.clone()
    } == *b
}

impl HunkTable {
    /// Every hunk the site holds: its derived hunks that are not gone, each
    /// as its deviation where one is stored, and every allocated hunk.
    ///
    /// # Errors
    ///
    /// The atlas cannot answer the site's derived hunks.
    pub fn all<A: Atlas + ?Sized>(&self, a: &A, site: SiteId) -> Result<BTreeMap<HunkId, Hunk>> {
        let mut out: BTreeMap<HunkId, Hunk> = a
            .hunks(site)?
            .into_iter()
            .filter(|h| !self.gone.contains(&h.id))
            .map(|h| (h.id, h))
            .collect();
        out.extend(self.hunks.iter().map(|(id, h)| (*id, h.clone())));
        Ok(out)
    }

    /// One hunk, as [`HunkTable::all`] reads it.
    ///
    /// # Errors
    ///
    /// The atlas cannot answer the site's derived hunks.
    pub fn get<A: Atlas + ?Sized>(&self, a: &A, site: SiteId, id: HunkId) -> Result<Option<Hunk>> {
        if let Some(h) = self.hunks.get(&id) {
            return Ok(Some(h.clone()));
        }
        if !id.is_derived() || self.gone.contains(&id) {
            return Ok(None);
        }
        Ok(a.hunks(site)?.into_iter().find(|h| h.id == id))
    }

    /// Content by address: held here, else the atlas's.
    pub fn content<'s, A: Atlas + ?Sized>(
        &'s self,
        a: &'s A,
        at: VolumeRef,
    ) -> Option<&'s HunkContent> {
        self.contents
            .get(&at)
            .map(|(c, _)| c)
            .or_else(|| a.content(at))
    }

    /// The id the site counter allocates next.
    ///
    /// # Errors
    ///
    /// The counter has run out of its range.
    pub fn allocate(&mut self) -> Result<HunkId> {
        let id = HunkId::allocated(self.next).ok_or("a site counter past its range")?;
        self.next += 1;
        self.revision += 1;
        Ok(id)
    }

    /// Puts `hunk` with its `content`, replacing what the site held under its
    /// id. Its revision is taken from the hunk it replaces, bumped when the
    /// content or placement changed. A derived hunk equal to its generated
    /// self keeps no deviation.
    ///
    /// # Errors
    ///
    /// The content is not the hunk's address, the hunk breaks the resting
    /// rule, an allocated id the counter has not reached, or a derived id
    /// the site's genesis does not place or no longer holds.
    pub fn put<A: Atlas + ?Sized>(
        &mut self,
        a: &A,
        site: SiteId,
        mut hunk: Hunk,
        content: HunkContent,
    ) -> Result<()> {
        if content.volume_ref() != hunk.content {
            return Err("content that is not the hunk's address".into());
        }
        if !hunk.keeps_rest() {
            return Err("a resting hunk off the grid".into());
        }
        let derived = if hunk.id.is_derived() {
            if self.gone.contains(&hunk.id) {
                return Err("a derived hunk the site no longer holds".into());
            }
            Some(
                a.hunks(site)?
                    .into_iter()
                    .find(|h| h.id == hunk.id)
                    .ok_or("a derived id the site's genesis does not place")?,
            )
        } else {
            if hunk.id.0 >= self.next {
                return Err("an id the site counter has not allocated".into());
            }
            None
        };
        if let Some(was) = self.hunks.get(&hunk.id).or(derived.as_ref()) {
            let moved = was.content != hunk.content || was.placement != hunk.placement;
            hunk.revision = was.revision + u64::from(moved);
        }
        self.release(hunk.id);
        if derived.as_ref().is_some_and(|d| same(d, &hunk)) {
            self.revision += 1;
            return Ok(());
        }
        self.contents.entry(hunk.content).or_insert((content, 0)).1 += 1;
        self.hunks.insert(hunk.id, hunk);
        self.revision += 1;
        Ok(())
    }

    /// Removes a hunk: a stored one is dropped and a derived one marked
    /// gone. Its joints go with it.
    ///
    /// # Errors
    ///
    /// The site holds no such hunk.
    pub fn remove<A: Atlas + ?Sized>(&mut self, a: &A, site: SiteId, id: HunkId) -> Result<Hunk> {
        let hunk = self
            .get(a, site, id)?
            .ok_or("a hunk the site does not hold")?;
        self.release(id);
        if id.is_derived() {
            self.gone.insert(id);
        }
        self.joints.retain(|j| !j.touches(id));
        self.revision += 1;
        Ok(hunk)
    }

    /// Drops a stored hunk and its hold on its content.
    fn release(&mut self, id: HunkId) {
        let Some(was) = self.hunks.remove(&id) else {
            return;
        };
        if let Some((_, holders)) = self.contents.get_mut(&was.content) {
            *holders -= 1;
            if *holders == 0 {
                self.contents.remove(&was.content);
            }
        }
    }

    /// The bytes the table keeps beyond its counters: none while every
    /// derived hunk stands as generated and nothing is allocated.
    pub fn is_bare(&self) -> bool {
        self.hunks.is_empty()
            && self.gone.is_empty()
            && self.contents.is_empty()
            && self.joints.is_empty()
    }
}

/// A resting hunk's footprint as an edit made in its own site: a stamp of
/// its content at its cube rotation and whole-cell origin, which reads
/// across a border through the frame relation as every edit does (brief
/// §14, ruling 414). `None` for a hunk that is not resting.
pub fn footprint(hunk: &Hunk) -> Option<Edit> {
    if !matches!(hunk.rest, Rest::Resting { .. }) {
        return None;
    }
    let (rotation, at) = hunk.placement.on_grid(hunk.pivot)?;
    Some(Edit {
        op: Op::Stamp,
        shape: Shape::Content {
            content: hunk.content,
            at,
            rotation,
            flipped: false,
        },
    })
}

/// The sites whose hunks can reach `site`: itself and its neighbours.
pub(crate) fn around<A: Atlas + ?Sized>(a: &A, site: SiteId) -> Vec<SiteId> {
    let mut out = vec![site];
    for side in 0..a.footprint().sides {
        if let Some((to, _)) = a.border(site, side)
            && !out.contains(&to)
        {
            out.push(to);
        }
    }
    out
}
