// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! An edit's work, done on copies of the stores, the hunk tables and the
//! books, so a refusal anywhere leaves the world as it was (destructible
//! volumes brief §7): hunks first, then the store, then the islands the
//! cut left, each step's matter going where the edit names.

use super::books::{self, Books, Counts};
use crate::{Result, meaning::credit, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{ActId, HunkContent, HunkId};
use isometer_space::hunks::{self, Carved, HunkTable, MatterTo};
use isometer_space::store::{self, Patches, SiteStore};
use isometer_space::{Edit, Op, Shape};
use std::collections::BTreeMap;

/// An edit's work on copies, kept whole or not at all.
pub(super) struct Worked {
    pub stores: BTreeMap<Id, SiteStore<u8>>,
    pub tables: BTreeMap<Id, HunkTable>,
    pub books: Books,
    /// What the hand's body gains, and what it pays.
    pub gained: Ledger,
    pub paid: Ledger,
    /// What each site's ledger gains: books welded or pooled there.
    pub sites: BTreeMap<Id, Ledger>,
    /// Mass that entered the conserved total from the ground, and that left
    /// it to the dev source or a table hand.
    pub entered: u128,
    pub left: u128,
    /// The records kept, each made in its site: the edit, then each
    /// island's cut.
    pub records: Vec<(Id, Edit)>,
    /// Each hunk a carve debited, with its books before.
    pub debited: Vec<((Id, HunkId), Ledger)>,
    /// Every cell moved through the ground, by material: cut out positive,
    /// filled in negative.
    pub ground: BTreeMap<u8, i64>,
    /// The cells the store write was given, by site, with what it wrote.
    pub written: BTreeMap<Id, BTreeMap<[i64; 3], u8>>,
    /// Severed parts lying as hunks, and each part ledger a carve left.
    pub parts: super::Parts,
    pub ledgers: BTreeMap<(Id, PartId), Ledger>,
}

impl Worked {
    /// No work yet, on copies of `sim`'s stores, tables and books.
    pub(super) fn empty(sim: &Simulation) -> Self {
        Self {
            stores: sim.state.stores.clone(),
            tables: sim.state.hunks.clone(),
            books: sim.state.books.clone(),
            gained: Ledger::new(),
            paid: Ledger::new(),
            sites: BTreeMap::new(),
            entered: 0,
            left: 0,
            records: Vec::new(),
            debited: Vec::new(),
            ground: BTreeMap::new(),
            written: BTreeMap::new(),
            parts: sim.state.parts.clone(),
            ledgers: BTreeMap::new(),
        }
    }
}

/// The content an edit by content names, from whichever table holds it.
pub(super) fn held(
    tables: &BTreeMap<Id, HunkTable>,
    a: &View<'_>,
    shape: &Shape,
) -> Option<HunkContent> {
    let Shape::Content { content, .. } = shape else {
        return None;
    };
    tables
        .values()
        .find_map(|t| t.content(a, *content))
        .cloned()
}

/// Each cell `patches` changed, by material: what left the ground positive,
/// what entered it negative, air left out.
fn moved(patches: &BTreeMap<Id, Patches>, air: u8) -> BTreeMap<u8, i64> {
    let mut out: BTreeMap<u8, i64> = BTreeMap::new();
    for patch in patches.values().flatten().map(|(_, p)| p) {
        for change in &patch.changes {
            *out.entry(change.previous).or_default() += 1;
            *out.entry(change.value).or_default() -= 1;
        }
    }
    out.retain(|m, n| *m != air && *n != 0);
    out
}

impl Simulation {
    fn mass(&self, ledger: &Ledger) -> u128 {
        crate::spread::ledger_mass(ledger, &self.genesis.rules, &self.state.spreads)
    }

    /// Does `edit`, made in `site` by `by`, its matter going to `to`, on
    /// copies. With `priced` the ground's side was priced already (an act's
    /// staged geometry), and only the hunks, books and islands are worked.
    /// `content` is an edit by content's, where no table holds it.
    pub(super) fn work(
        &self,
        site: Id,
        edit: &Edit,
        by: EditBy,
        to: MatterTo,
        priced: bool,
        content: Option<HunkContent>,
    ) -> Result<Worked> {
        let base = View::over(&self.genesis, &self.state.sites)?;
        let settings = &self.genesis.world.hunks;
        let materials = &self.genesis.world.materials;
        let retain = settings.store_log as usize;
        let air = isometer_space::Atlas::materials(&base)?.air;
        let act = Some(ActId(self.state.edits.len() as u64));
        let weight = |m: u8| {
            materials
                .get(usize::from(m))
                .and_then(|x| x.density)
                .unwrap_or(1)
        };
        let mut w = Worked::empty(self);
        w.records.push((site, edit.clone()));
        let held = content.or_else(|| held(&w.tables, &base, &edit.shape));
        let mut touched = Vec::new();
        // A conjuration's expiry cuts only the store cells still holding
        // what it wrote: hunks moved since were debited then.
        if edit.op == Op::Carve && to != MatterTo::Source {
            let carved = hunks::carve(
                &base,
                site,
                edit,
                held.as_ref(),
                &w.stores,
                &mut w.tables,
                settings,
                &weight,
                act,
                to,
            )?;
            self.rebook(&mut w, &base, &carved, by, to)?;
        }
        let mut cells = store::cells_holding(&base, site, edit, held.as_ref())?;
        for (s, c) in &mut cells {
            let resting =
                hunks::resting_cells(&base, *s, &w.tables, None, |at| c.contains_key(&at))?;
            c.retain(|at, _| !resting.contains_key(at));
        }
        w.written = cells.clone();
        let patches = store::put(&base, &mut w.stores, cells, retain)?;
        w.ground = moved(&patches, air);
        let opened = hunks::opened(&base, &patches)?;
        if !priced {
            self.through_ground(&mut w, by, to)?;
        }
        if to == MatterTo::Heap {
            let heaped = hunks::heap(&base, &opened, &mut w.tables, settings, &weight, act)?;
            self.book_ground(&mut w, &base, &heaped)?;
            touched.extend(heaped.made.iter().map(|(s, _)| *s));
        }
        let islands = hunks::lift_islands(
            &base,
            &opened,
            &mut w.stores,
            &mut w.tables,
            settings,
            &weight,
            act,
            retain,
        )?;
        self.book_ground(&mut w, &base, &islands)?;
        touched.extend(islands.made.iter().map(|(s, _)| *s));
        w.records.extend(
            islands
                .islands
                .iter()
                .map(|(s, record, _)| (*s, record.clone())),
        );
        // What rested on a cut cell or a moved hunk loses its support.
        let changed: std::collections::BTreeSet<Id> = patches
            .keys()
            .copied()
            .chain(
                w.tables
                    .iter()
                    .filter(|(s, t)| self.state.hunks.get(s) != Some(*t))
                    .map(|(s, _)| *s),
            )
            .collect();
        hunks::unsupported(&base, &changed, &w.stores, &mut w.tables, act)?;
        let touched: std::collections::BTreeSet<Id> = w
            .debited
            .iter()
            .map(|((s, _), _)| *s)
            .chain(touched)
            .collect();
        for s in touched {
            self.rubble(&mut w, &base, s)?;
        }
        Ok(w)
    }

    /// Divides each carved hunk's books over what it left and what was cut,
    /// the cut share going where the edit names.
    fn rebook(
        &self,
        w: &mut Worked,
        a: &View<'_>,
        carved: &Carved,
        by: EditBy,
        to: MatterTo,
    ) -> Result<()> {
        let materials = &self.genesis.world.materials;
        let seed = self.genesis.seed;
        for ((site, parent), cut) in &carved.cut {
            let link = w.parts.get(site).and_then(|p| p.get(parent)).copied();
            let before = match link {
                Some(link) => {
                    if self.state.population.get(link.0).is_some_and(|e| e.alive) {
                        return Err("a living part is never carved".into());
                    }
                    w.ledgers
                        .get(&link)
                        .cloned()
                        .unwrap_or_else(|| super::parts::ledger(&self.state, link))
                },
                None => {
                    if by.body().is_some() {
                        self.movable(cut)?;
                    }
                    w.books
                        .get(site)
                        .and_then(|b| b.get(parent))
                        .cloned()
                        .unwrap_or_default()
                },
            };
            let table = w.tables.get(site).ok_or("a carved site with no hunks")?;
            let count = |id: &HunkId| -> Result<Counts> {
                let hunk = table
                    .get(a, *site, *id)?
                    .ok_or("a child its site does not hold")?;
                Ok(books::counts(
                    table
                        .content(a, hunk.content)
                        .ok_or("a child with no content")?,
                ))
            };
            let children = carved
                .children
                .get(&(*site, *parent))
                .cloned()
                .unwrap_or_default();
            let mut pieces = vec![cut.clone()];
            for id in &children {
                pieces.push(count(id)?);
            }
            let shares = books::split(&before, &pieces, materials, seed, *site, *parent)?;
            let held = w.books.entry(*site).or_default();
            held.remove(parent);
            for (id, share) in children.iter().zip(&shares[1..]) {
                if !share.is_empty() {
                    held.insert(*id, share.clone());
                }
            }
            if let Some(link) = link {
                self.relink(
                    w,
                    (*site, *parent),
                    link,
                    &children,
                    &pieces[1..],
                    &shares[1..],
                );
            }
            let cut_books = shares[0].clone();
            match to {
                MatterTo::Heap => {
                    let heaped = carved
                        .heaped
                        .get(&(*site, *parent))
                        .cloned()
                        .unwrap_or_default();
                    let table = w.tables.get(site).ok_or("a carved site with no hunks")?;
                    let mut pieces = Vec::new();
                    for id in &heaped {
                        let hunk = table
                            .get(a, *site, *id)?
                            .ok_or("a heap its site does not hold")?;
                        pieces.push(books::counts(
                            table
                                .content(a, hunk.content)
                                .ok_or("a heap with no content")?,
                        ));
                    }
                    let shares =
                        books::split(&cut_books, &pieces, materials, seed, *site, *parent)?;
                    let held = w.books.entry(*site).or_default();
                    for (id, share) in heaped.iter().zip(shares) {
                        if !share.is_empty() {
                            held.insert(*id, share);
                        }
                    }
                },
                _ => match by.body() {
                    Some(_) => {
                        for (account, amount) in &cut_books {
                            credit(&mut w.gained, account, *amount)?;
                        }
                    },
                    None => w.left += self.mass(&cut_books),
                },
            }
            w.debited.push(((*site, *parent), before));
        }
        Ok(())
    }

    /// Moves a carved severed part's link to the piece with the most voxels
    /// (the lowest id of equals), whose share stays its part's ledger; the
    /// other pieces' shares leave the part as books of their own.
    fn relink(
        &self,
        w: &mut Worked,
        (site, parent): (Id, HunkId),
        link: (Id, PartId),
        children: &[HunkId],
        pieces: &[Counts],
        shares: &[Ledger],
    ) {
        let links = w.parts.entry(site).or_default();
        links.remove(&parent);
        let keeper = children
            .iter()
            .zip(pieces)
            .zip(shares)
            .max_by_key(|((id, c), _)| (c.values().sum::<u64>(), std::cmp::Reverse(id.0)))
            .map(|((id, _), share)| (*id, share.clone()));
        match keeper {
            Some((id, share)) => {
                links.insert(id, link);
                w.books.entry(site).or_default().remove(&id);
                w.ledgers.insert(link, share);
            },
            None => {
                w.ledgers.insert(link, Ledger::new());
            },
        }
        if links.is_empty() {
            w.parts.remove(&site);
        }
    }

    /// Refuses a hand in the fiction moving a material with no density,
    /// which only the dev source edits (rulings 412 and 739).
    fn movable(&self, counts: &Counts) -> Result<()> {
        for m in counts.keys() {
            let material = &self.genesis.world.materials[usize::from(*m)];
            if material.density.is_none() || material.account.is_none() {
                return Err(format!(
                    "{} has no density: the dev source only",
                    material.key
                ));
            }
        }
        Ok(())
    }

    /// The ground's side of an edit: cells cut go to the carver's ledger
    /// (or are heaped, below) and cells an actor fills it pays for. An
    /// effect's fill is conjured from outside the total (brief §11.4), and
    /// the dev source and a table hand move ground outside it.
    fn through_ground(&self, w: &mut Worked, by: EditBy, to: MatterTo) -> Result<()> {
        let materials = &self.genesis.world.materials;
        let (mut cut, mut filled) = (Counts::new(), Counts::new());
        for (m, n) in &w.ground {
            match *n > 0 {
                true => cut.insert(*m, n.unsigned_abs()),
                false => filled.insert(*m, n.unsigned_abs()),
            };
        }
        let Some(_) = by.body().filter(|_| to != MatterTo::Source) else {
            return Ok(());
        };
        self.movable(&cut)?;
        if matches!(by, EditBy::Effect { .. }) {
            filled.clear();
        }
        self.movable(&filled)?;
        if to == MatterTo::Carver {
            let gained = books::of_cells(&cut, materials)?;
            w.entered += self.mass(&gained);
            for (account, amount) in &gained {
                credit(&mut w.gained, account, *amount)?;
            }
        }
        let paid = books::of_cells(&filled, materials)?;
        w.left += self.mass(&paid);
        for (account, amount) in &paid {
            credit(&mut w.paid, account, *amount)?;
        }
        Ok(())
    }

    /// Books each hunk `carved` made out of the ground: its cells × density,
    /// entering the conserved total.
    fn book_ground(&self, w: &mut Worked, a: &View<'_>, carved: &Carved) -> Result<()> {
        for (site, id) in &carved.made {
            let table = w.tables.get(site).ok_or("a made hunk's site holds none")?;
            let hunk = table
                .get(a, *site, *id)?
                .ok_or("a made hunk its site does not hold")?;
            let content = table
                .content(a, hunk.content)
                .ok_or("a made hunk with no content")?;
            let held = books::of_cells(&books::counts(content), &self.genesis.world.materials)?;
            w.entered += self.mass(&held);
            if !held.is_empty() {
                w.books.entry(*site).or_default().insert(*id, held);
            }
        }
        Ok(())
    }
}
