// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Welding and the rubble cap (destructible volumes brief §7, case 1310):
//! a resting hunk welds as a `Stamp` of its content at its placement, its
//! books returning to its site's ledger. Past a site's rubble cap the
//! smallest rubble welds where it lies, or, with welding off, passes to the
//! site's ledger with its books. Moving rubble waits until it rests.

use super::work::Worked;
use crate::{Result, meaning::credit, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::HunkId;
use isometer_space::hunks;
use std::collections::BTreeSet;

impl Simulation {
    /// Holds `site` to its rubble cap in `w`, its severed parts aside:
    /// each rubble hunk taken passes its books to the site's ledger.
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
            if let Some(stamp) = stamp {
                w.records.push((site, stamp));
            }
            self.pool(w, site, id)?;
        }
        Ok(())
    }

    /// Passes taken hunk `id`'s books to `site`'s ledger; a lot owned in
    /// it is debited as by a carve.
    pub(super) fn pool(&self, w: &mut Worked, site: Id, id: HunkId) -> Result<()> {
        let books = w
            .books
            .get_mut(&site)
            .and_then(|b| b.remove(&id))
            .unwrap_or_default();
        let ledger = w.sites.entry(site).or_default();
        for (account, amount) in &books {
            credit(ledger, account, *amount)?;
        }
        w.debited.push(((site, id), books));
        Ok(())
    }

    /// Welds resting hunk `id` of `site` back into the ground by `by`'s
    /// hand, its books to the site's ledger (case 1310).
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
        self.pool(&mut w, site, id)?;
        self.keep(w, by)
    }
}
