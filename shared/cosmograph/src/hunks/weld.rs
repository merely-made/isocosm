// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Welding and the rubble cap (destructible volumes brief §7, case 1310):
//! a resting hunk welds as a `Stamp` of its content at its placement, its
//! books leaving the conserved total with it into the ground (the hunks
//! plan's D5), so a stone welded and carved again enters the total once.
//! Past a site's rubble cap the smallest rubble welds where it lies, or,
//! with welding off, passes to the site's ledger with its books, since no
//! ground holds it. Moving rubble waits until it rests.

use super::work::{Debit, Worked};
use crate::{Result, meaning::credit, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::HunkId;
use isometer_space::hunks;
use std::collections::BTreeSet;

impl Simulation {
    /// Holds `site` to its rubble cap in `w`, its severed parts aside:
    /// each rubble hunk welded takes its books out of the total, and each
    /// pooled passes them to the site's ledger.
    pub(super) fn rubble(&self, w: &mut Worked, a: &View<'_>, site: Id) -> Result<()> {
        let keep: BTreeSet<HunkId> = w
            .parts
            .get(&site)
            .map(|p| p.keys().copied().collect())
            .unwrap_or_default();
        let taken = hunks::cap(
            a,
            site,
            &mut w.stores,
            &mut w.tables,
            &self.genesis.world.hunks,
            &keep,
        )?;
        for (id, stamp) in taken {
            match stamp {
                Some(stamp) => {
                    w.records.push((site, stamp));
                    self.welded(w, site, id);
                },
                None => self.pool(w, site, id)?,
            }
        }
        Ok(())
    }

    /// Takes welded hunk `id`'s books out of the conserved total, into the
    /// ground with its cells (D5); a lot owned in it is debited as by a
    /// carve.
    pub(super) fn welded(&self, w: &mut Worked, site: Id, id: HunkId) {
        let books = taken(w, site, id);
        w.left += self.mass(&books);
        w.debited.push(Debit {
            at: (site, id),
            before: books,
            left: Vec::new(),
        });
    }

    /// Passes pooled hunk `id`'s books to `site`'s ledger; a lot owned in
    /// it is debited as by a carve.
    pub(super) fn pool(&self, w: &mut Worked, site: Id, id: HunkId) -> Result<()> {
        let books = taken(w, site, id);
        let ledger = w.sites.entry(site).or_default();
        for (account, amount) in &books {
            credit(ledger, account, *amount)?;
        }
        w.debited.push(Debit {
            at: (site, id),
            before: books,
            left: Vec::new(),
        });
        Ok(())
    }

    /// Welds resting hunk `id` of `site` back into the ground by `by`'s
    /// hand (case 1310), its books out of the total with it (D5).
    pub fn weld(&mut self, site: Id, id: HunkId, by: EditBy) -> Result<()> {
        if !self.genesis.world.hunks.weld {
            return Err("this world does not weld".into());
        }
        self.hand(site, by)?;
        if self
            .state
            .parts
            .get(&site)
            .is_some_and(|p| p.contains_key(&id))
        {
            return Err("a severed part is its body's matter and does not weld".into());
        }
        let a = View::over(&self.genesis, &self.state.sites)?;
        let mut w = Worked::empty(self);
        w.records.clear();
        let retain = self.genesis.world.hunks.store_log as usize;
        let (stamp, _) = hunks::weld(&a, site, id, &mut w.stores, &mut w.tables, retain)?;
        w.records.push((site, stamp));
        self.welded(&mut w, site, id);
        self.keep(w, by)
    }
}

/// Hunk `id`'s books, taken out of `w`.
fn taken(w: &mut Worked, site: Id, id: HunkId) -> Ledger {
    w.books
        .get_mut(&site)
        .and_then(|b| b.remove(&id))
        .unwrap_or_default()
}
