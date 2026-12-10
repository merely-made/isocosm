// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The table's hand in the sim (destructible volumes brief §12.1, §12.3):
//! a seat's or the dev source's brushes, lifts and welds, arrangements,
//! prefabs and removals, and their undo. The geometry is isometer-space's,
//! the same a sim-off board runs; here each act's hunks are booked. A
//! table hand writes no deed: what it makes or takes passes through the GM
//! source outside the conserved total, the seat named on the record.

use super::work::Worked;
use crate::{Result, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{ActId, HunkId};
use isometer_space::table::{self, Receipt, Seen, TableAct};
use std::collections::{BTreeMap, BTreeSet};

/// What a table act does, for a seat's grant to cover (brief §12.2): its
/// ops, the materials it fills or stamps with, the hunks it names, and the
/// cells it reaches in `site`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableNeeds {
    pub site: Id,
    pub arrange: bool,
    pub spawn: bool,
    pub remove: bool,
    pub carve: bool,
    pub fill: bool,
    pub materials: BTreeSet<Key>,
    pub hunks: BTreeSet<(Id, HunkId)>,
    pub cells: BTreeSet<[i64; 3]>,
}

/// Each cell `receipt` wrote, by site, with what it holds now.
fn written(receipt: &Receipt) -> BTreeMap<Id, BTreeMap<[i64; 3], u8>> {
    let edge = isometer_space::store::EDGE;
    receipt
        .patches
        .iter()
        .map(|(site, patches)| {
            let cells = patches
                .iter()
                .flat_map(|(chunk, patch)| {
                    patch.changes.iter().map(move |c| {
                        (
                            [0, 1, 2].map(|k| chunk[k] * edge + i64::from(c.cell[k])),
                            c.value,
                        )
                    })
                })
                .collect();
            (*site, cells)
        })
        .collect()
}

impl Simulation {
    /// Does table act `act` on `site` by table hand `by`, admitted against
    /// `seen` when it was previewed. Returns its receipt, which `undo`
    /// inverts. A brush runs as an edit by that hand; the other acts book
    /// what they make out of the ground or the GM source, and send a welded
    /// or removed hunk's books out of the total.
    ///
    /// # Errors
    ///
    /// A hand in the fiction (its acts go through edits and custody); a
    /// severed part welded or removed; stale; or the geometry refuses. The
    /// world is unchanged then.
    pub fn table(
        &mut self,
        site: Id,
        act: &TableAct,
        by: EditBy,
        seen: Option<&Seen>,
    ) -> Result<Receipt> {
        if !matches!(by, EditBy::Seat(_) | EditBy::Dev) {
            return Err("a table act is a table hand's".into());
        }
        let base = View::over(&self.genesis, &self.state.sites)?;
        let reach = table::reach(&base, site, act, &self.state.hunks)?;
        if let TableAct::Weld { hunk } | TableAct::Remove { hunk } = act
            && self.part(site, *hunk)
        {
            return Err("a severed part is its body's matter".into());
        }
        let mut w = match act {
            TableAct::Brush { edit, content, to } => {
                self.admit(site, edit)?;
                if !matches!(
                    to,
                    isometer_space::hunks::MatterTo::Carver | isometer_space::hunks::MatterTo::Heap
                ) {
                    return Err("a table brush carves to its hand or a heap".into());
                }
                self.work(site, edit, by, *to, false, content.clone())?
            },
            _ => {
                let mut w = Worked::empty(self);
                w.records.clear();
                let settings = &self.genesis.world.hunks;
                let weight = |m: u8| self.density_or_one(m);
                let acted = table::act(
                    &base,
                    site,
                    act,
                    &mut w.stores,
                    &mut w.tables,
                    settings,
                    &weight,
                    Some(ActId(self.state.edits.len() as u64)),
                )?;
                w.records = acted.records;
                w
            },
        };
        let receipt = Receipt::between(
            &base,
            (&self.state.stores, &self.state.hunks),
            (&w.stores, &w.tables),
        )?;
        if let Some(seen) = seen {
            seen.admit(
                &base,
                &self.state.stores,
                &self.state.hunks,
                &receipt,
                &reach,
            )?;
        }
        if !matches!(act, TableAct::Brush { .. }) {
            let welded = match act {
                TableAct::Weld { hunk } => Some((site, *hunk)),
                _ => None,
            };
            self.rebook_table(&mut w, &base, &receipt, welded)?;
            w.written = written(&receipt);
        }
        self.keep(w, by)?;
        Ok(receipt)
    }

    /// What a preview of `act` by `by` on `site` reads: its dry run on a
    /// copy of the world, and what it saw, for the commit to be admitted
    /// against (brief §12.3). The preview's ghost is its seat's alone.
    ///
    /// # Errors
    ///
    /// As [`Simulation::table`].
    pub fn preview_table(&self, site: Id, act: &TableAct, by: EditBy) -> Result<Seen> {
        let base = View::over(&self.genesis, &self.state.sites)?;
        let reach = table::reach(&base, site, act, &self.state.hunks)?;
        let receipt = self.clone().table(site, act, by, None)?;
        Seen::of(
            &base,
            &self.state.stores,
            &self.state.hunks,
            &receipt,
            &reach,
        )
    }

    /// Undoes the act whose receipt is `receipt` by table hand `by` (brief
    /// §12.3), appending its inverse. Returns the undo's own receipt.
    ///
    /// # Errors
    ///
    /// A hand in the fiction, a severed part it would take or remake,
    /// stale, or the geometry refuses.
    pub fn undo(&mut self, receipt: &Receipt, by: EditBy) -> Result<Receipt> {
        if !matches!(by, EditBy::Seat(_) | EditBy::Dev) {
            return Err("an undo is a table hand's".into());
        }
        if receipt
            .hunks
            .iter()
            .any(|(site, hunks)| hunks.keys().any(|id| self.part(*site, *id)))
        {
            return Err("a severed part is its body's matter".into());
        }
        let base = View::over(&self.genesis, &self.state.sites)?;
        let mut w = Worked::empty(self);
        w.records.clear();
        table::undo(
            &base,
            receipt,
            &mut w.stores,
            &mut w.tables,
            &self.genesis.world.hunks,
            Some(ActId(self.state.edits.len() as u64)),
        )?;
        let after = Receipt::between(
            &base,
            (&self.state.stores, &self.state.hunks),
            (&w.stores, &w.tables),
        )?;
        self.rebook_table(&mut w, &base, &after, None)?;
        w.written = written(&after);
        self.keep(w, by)?;
        Ok(after)
    }

    /// What `act` on `site` needs a grant to cover: a carve carves, a fill
    /// fills with its material, a stamp (a paint) carves and fills with its
    /// content's materials; a lift carves; a weld fills with its hunk's;
    /// arranging, prefabs and removal are their own ops, a prefab's
    /// materials named.
    ///
    /// # Errors
    ///
    /// The act names a hunk the site does not hold.
    pub fn table_needs(&self, site: Id, act: &TableAct) -> Result<TableNeeds> {
        let base = View::over(&self.genesis, &self.state.sites)?;
        let reach = table::reach(&base, site, act, &self.state.hunks)?;
        let mut n = TableNeeds {
            site,
            cells: reach.get(&site).cloned().unwrap_or_default(),
            ..TableNeeds::default()
        };
        let none = isometer_space::hunks::HunkTable::default();
        let t = self.state.hunks.get(&site).unwrap_or(&none);
        let content_of = |id: &HunkId| -> Result<isometer_core::hunk::HunkContent> {
            let h = t
                .get(&base, site, *id)?
                .ok_or("a hunk the site does not hold")?;
            Ok(t.content(&base, h.content)
                .ok_or("a hunk with no content")?
                .clone())
        };
        match act {
            TableAct::Brush { edit, content, .. } => match edit.op {
                isometer_space::Op::Carve => n.carve = true,
                isometer_space::Op::Fill(m) => {
                    n.fill = true;
                    n.materials.extend(self.keys([m]));
                },
                isometer_space::Op::Stamp => {
                    (n.carve, n.fill) = (true, true);
                    let held = content.clone().or_else(|| match &edit.shape {
                        isometer_space::Shape::Content { content, .. } => self
                            .state
                            .hunks
                            .values()
                            .find_map(|t| t.content(&base, *content))
                            .cloned(),
                        _ => None,
                    });
                    n.materials
                        .extend(self.keys(held.iter().flat_map(|c| c.solid().map(|(_, m)| m))));
                },
            },
            TableAct::Lift { .. } => n.carve = true,
            TableAct::Weld { hunk } => {
                n.fill = true;
                n.materials
                    .extend(self.keys(content_of(hunk)?.solid().map(|(_, m)| m)));
                n.hunks.insert((site, *hunk));
            },
            TableAct::Arrange { hunk, .. } => {
                n.arrange = true;
                n.hunks.insert((site, *hunk));
            },
            TableAct::Spawn { content, .. } => {
                n.spawn = true;
                n.materials
                    .extend(self.keys(content.solid().map(|(_, m)| m)));
            },
            TableAct::Remove { hunk } => {
                n.remove = true;
                n.hunks.insert((site, *hunk));
            },
        }
        Ok(n)
    }

    /// What undoing the act `receipt` kept needs a grant to cover: the
    /// cells it would write back, carving what the act filled and filling
    /// what it opened; the hunks it would take, put back or move back.
    pub fn undo_needs(&self, receipt: &Receipt) -> TableNeeds {
        let air = self
            .genesis
            .world
            .materials
            .iter()
            .position(|m| m.key == "world:air");
        let air = air.and_then(|a| u8::try_from(a).ok());
        let site = receipt
            .patches
            .keys()
            .chain(receipt.hunks.keys())
            .min()
            .copied()
            .unwrap_or_default();
        let mut n = TableNeeds {
            site,
            ..TableNeeds::default()
        };
        for (s, cells) in written(receipt) {
            for (at, value) in cells {
                if s == site {
                    n.cells.insert(at);
                }
                if Some(value) != air {
                    n.carve = true;
                }
            }
        }
        for patch in receipt.patches.values().flatten().map(|(_, p)| p) {
            for c in &patch.changes {
                if Some(c.previous) != air {
                    n.fill = true;
                    n.materials.extend(self.keys([c.previous]));
                }
            }
        }
        for (s, hunks) in &receipt.hunks {
            for (id, c) in hunks {
                match (&c.before, c.after) {
                    (None, Some(_)) => n.remove = true,
                    (Some((_, content)), None) => {
                        n.spawn = true;
                        n.materials
                            .extend(self.keys(content.solid().map(|(_, m)| m)));
                    },
                    _ => n.arrange = true,
                }
                n.hunks.insert((*s, *id));
            }
        }
        n
    }

    /// The keys of material ids.
    fn keys(&self, ids: impl IntoIterator<Item = u8>) -> Vec<Key> {
        ids.into_iter()
            .filter_map(|m| {
                self.genesis
                    .world
                    .materials
                    .get(usize::from(m))
                    .map(|x| x.key.clone())
            })
            .collect()
    }

    /// Whether hunk `id` of `site` is a severed part lying as a hunk.
    fn part(&self, site: Id, id: HunkId) -> bool {
        self.state
            .parts
            .get(&site)
            .is_some_and(|p| p.contains_key(&id))
    }

    /// Books what a table act changed: a hunk it made, or whose content it
    /// changed, holds its cells' books, entering the total from the ground
    /// or the GM source; one it took sends its books out of the total, as
    /// `welded` does into the ground (D5); one it only moved keeps its
    /// books.
    fn rebook_table(
        &self,
        w: &mut Worked,
        a: &View<'_>,
        receipt: &Receipt,
        welded: Option<(Id, HunkId)>,
    ) -> Result<()> {
        let materials = &self.genesis.world.materials;
        for (site, hunks) in &receipt.hunks {
            for (id, change) in hunks {
                if welded == Some((*site, *id)) {
                    self.welded(w, *site, *id);
                    continue;
                }
                let now = match change.after {
                    Some(_) => {
                        let table = w.tables.get(site).ok_or("a changed site with no hunks")?;
                        let hunk = table.get(a, *site, *id)?.ok_or("a changed hunk not held")?;
                        Some(
                            table
                                .content(a, hunk.content)
                                .ok_or("a hunk with no content")?
                                .clone(),
                        )
                    },
                    None => None,
                };
                let same = matches!((&change.before, &now), (Some((h, _)), Some(c)) if h.content == c.volume_ref());
                if same {
                    continue;
                }
                let old = w
                    .books
                    .get_mut(site)
                    .and_then(|b| b.remove(id))
                    .unwrap_or_default();
                w.left += self.mass(&old);
                if change.before.is_some() {
                    w.debited.push(super::work::Debit {
                        at: (*site, *id),
                        before: old,
                        left: Vec::new(),
                    });
                }
                if let Some(content) = now {
                    let held = super::books::of_cells(&super::books::counts(&content), materials)?;
                    w.entered += self.mass(&held);
                    if !held.is_empty() {
                        w.books.entry(*site).or_default().insert(*id, held);
                    }
                }
            }
        }
        Ok(())
    }

    /// A material's mass for pivots and pieces: its density, 1 without one.
    fn density_or_one(&self, m: u8) -> u64 {
        self.genesis
            .world
            .materials
            .get(usize::from(m))
            .and_then(|x| x.density)
            .unwrap_or(1)
    }
}
