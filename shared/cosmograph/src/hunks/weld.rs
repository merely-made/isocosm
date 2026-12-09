// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Welding and the rubble cap (destructible volumes brief §7, case 1310):
//! a resting hunk welds as a `Stamp` of its content at its placement, its
//! books returning to its site's ledger. Past a site's rubble cap the
//! smallest rubble welds where it lies, or, with welding off, passes to the
//! site's ledger with its books. Moving rubble waits until it rests.

use super::work::Worked;
use crate::{Result, meaning::credit, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{HunkId, Rest};
use isometer_space::hunks;
use std::collections::BTreeMap;

impl Simulation {
    /// Takes hunk `id` of `site` out of `w`, by weld when `weld`, its books
    /// to the site's ledger; a lot owned in it is debited as by a carve.
    fn unmake(&self, w: &mut Worked, a: &View<'_>, site: Id, id: HunkId, weld: bool) -> Result<()> {
        let retain = self.genesis.world.hunks.store_log as usize;
        let books = w
            .books
            .get_mut(&site)
            .and_then(|b| b.remove(&id))
            .unwrap_or_default();
        match weld {
            true => {
                let (stamp, _) = hunks::weld(a, site, id, &mut w.stores, &mut w.tables, retain)?;
                w.records.push((site, stamp));
            },
            false => {
                w.tables
                    .get_mut(&site)
                    .ok_or("a site with no hunks")?
                    .remove(a, site, id)?;
            },
        }
        let ledger = w.sites.entry(site).or_default();
        for (account, amount) in &books {
            credit(ledger, account, *amount)?;
        }
        w.debited.push(((site, id), books));
        Ok(())
    }

    /// Holds `site` to its rubble cap in `w`.
    pub(super) fn rubble(&self, w: &mut Worked, a: &View<'_>, site: Id) -> Result<()> {
        let settings = &self.genesis.world.hunks;
        let Some(table) = w.tables.get(&site) else {
            return Ok(());
        };
        let rest: BTreeMap<HunkId, Rest> = table
            .all(a, site)?
            .into_iter()
            .map(|(id, h)| (id, h.rest))
            .collect();
        let severed = w.parts.get(&site).cloned().unwrap_or_default();
        for id in hunks::over_cap(a, site, table, settings)?
            .into_iter()
            .filter(|id| !severed.contains_key(id))
        {
            let resting = matches!(rest.get(&id), Some(Rest::Resting { .. }));
            match (settings.weld, resting) {
                (true, true) => self.unmake(w, a, site, id, true)?,
                (false, _) => self.unmake(w, a, site, id, false)?,
                (true, false) => {},
            }
        }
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
        self.unmake(&mut w, &a, site, id, true)?;
        self.keep(w, by)
    }
}
