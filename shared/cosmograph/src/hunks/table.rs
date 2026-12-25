use super::work::Worked;
use crate::{Result, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{ActId, HunkContent, HunkId};
use isometer_space::table::{self, Receipt, Seen, TableAct};
use isometer_space::{Atlas, Shape};
use std::collections::{BTreeMap, BTreeSet};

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
    pub beyond: BTreeMap<Id, BTreeSet<[i64; 3]>>,
}

pub const TABLE_CELLS: u64 = 1 << 21;
pub const TABLE_HEIGHT: i64 = 1 << 16;
const TABLE_DISTANCE: i64 = 1 << 24;

fn too_big<T>() -> Result<T> {
    Err("that shape is too big to build at once".into())
}

fn placed(low: [i64; 3], high: [i64; 3]) -> Result<()> {
    let far = [TABLE_DISTANCE, TABLE_HEIGHT, TABLE_DISTANCE];
    if (0..3).any(|k| low[k] < -far[k] || high[k] > far[k]) {
        return Err("that is too far away to build".into());
    }
    Ok(())
}

fn counted(size: [u64; 3]) -> Result<()> {
    let cells = size
        .iter()
        .try_fold(1u64, |total, side| total.checked_mul((*side).max(1)));
    match cells {
        Some(cells) if cells <= TABLE_CELLS => Ok(()),
        _ => too_big(),
    }
}

fn held_fits(content: &HunkContent, at: [i64; 3]) -> Result<()> {
    counted(content.size.map(u64::from))?;
    placed(at, at)
}

fn shape_fits(base: &View<'_>, shape: &Shape) -> Result<()> {
    let [low, high] = shape.extent(base)?;
    let span = [0, 1, 2].map(|k| high[k].abs_diff(low[k]));
    if span.iter().any(|v| *v >= base.footprint().side) {
        return too_big();
    }
    counted(span)?;
    placed(low, high)
}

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
        self.bounded(&base, act)?;
        let reach = table::reach(&base, site, act, &self.state.hunks)?;
        if let TableAct::Weld { hunk } | TableAct::Remove { hunk } = act
            && self.part(site, *hunk)
        {
            return Err("a severed part is its body's matter".into());
        }
        let mut w = match act {
            TableAct::Brush { edit, content, to } => {
                self.admit_holding(site, edit, content.as_ref())?;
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

    fn bounded(&self, base: &View<'_>, act: &TableAct) -> Result<()> {
        match act {
            TableAct::Brush { edit, content, .. } => match (content, &edit.shape) {
                (Some(content), Shape::Content { at, .. }) => held_fits(content, *at),
                (Some(content), shape) => {
                    counted(content.size.map(u64::from))?;
                    shape_fits(base, shape)
                },
                (None, shape) => shape_fits(base, shape),
            },
            TableAct::Lift { shape } => shape_fits(base, shape),
            TableAct::Spawn { content, at, .. } => held_fits(content, *at),
            TableAct::Arrange { at, .. } => placed(*at, *at),
            TableAct::Weld { .. } | TableAct::Remove { .. } => Ok(()),
        }
    }

    pub fn preview_table(&self, site: Id, act: &TableAct, by: EditBy) -> Result<Seen> {
        let base = View::over(&self.genesis, &self.state.sites)?;
        self.bounded(&base, act)?;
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

    pub fn table_needs(&self, site: Id, act: &TableAct) -> Result<TableNeeds> {
        let base = View::over(&self.genesis, &self.state.sites)?;
        self.bounded(&base, act)?;
        let mut reach = table::reach(&base, site, act, &self.state.hunks)?;
        let mut n = TableNeeds {
            site,
            cells: reach.remove(&site).unwrap_or_default(),
            beyond: reach,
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
                } else {
                    n.beyond.entry(s).or_default().insert(at);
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

    fn part(&self, site: Id, id: HunkId) -> bool {
        self.state
            .parts
            .get(&site)
            .is_some_and(|p| p.contains_key(&id))
    }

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

    fn density_or_one(&self, m: u8) -> u64 {
        self.genesis
            .world
            .materials
            .get(usize::from(m))
            .and_then(|x| x.density)
            .unwrap_or(1)
    }
}
