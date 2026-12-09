// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A board with the sim off (destructible volumes brief §6.1, §12.3; VTT
//! 1): the site stores and hunk tables over an atlas, edited by the
//! geometry the sim runs, with no books, no deeds and no cell grain. Its
//! edits are the table's facts, so the sim switched on over the same
//! history reads the same volume, and books its hunks then.

use crate::edit::Edit;
use crate::hunks::{HunkTable, MatterTo, Occupancy};
use crate::store::{self, SiteStore};
use crate::table::{self, Reach, Receipt, Seen, TableAct};
use crate::volume::Volume;
use crate::{Atlas, Result, SiteId};
use isometer_core::hunk::{ActId, HunkContent, HunkId, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A sim-off board's volume.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "store_pairs"
    )]
    pub stores: BTreeMap<SiteId, SiteStore<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tables: BTreeMap<SiteId, HunkTable>,
    /// The records the board has kept (each edit, island, weld and lift),
    /// counted as the sim counts its edits: a moving hunk's cause.
    #[serde(default)]
    pub records: u64,
}

/// Stores saved as a list of pairs, since a save's maps take string keys.
mod store_pairs {
    use super::{BTreeMap, SiteId, SiteStore};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        map: &BTreeMap<SiteId, SiteStore<u8>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(map.iter())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<SiteId, SiteStore<u8>>, D::Error> {
        Ok(Vec::<(SiteId, SiteStore<u8>)>::deserialize(d)?
            .into_iter()
            .collect())
    }
}

impl Board {
    /// Asserts `edit`, made in `site`, as a brush: a carve's matter going
    /// to `to` (the carver or a heap; no ledger holds it with the sim off).
    ///
    /// # Errors
    ///
    /// As [`Board::act`].
    #[allow(clippy::too_many_arguments)]
    pub fn edit<A: Atlas + ?Sized>(
        &mut self,
        a: &A,
        site: SiteId,
        edit: &Edit,
        content: Option<&HunkContent>,
        to: MatterTo,
        settings: &Settings,
        weight: &dyn Fn(u8) -> u64,
        seen: Option<&Seen>,
    ) -> Result<Receipt> {
        let brush = TableAct::Brush {
            edit: edit.clone(),
            content: content.cloned(),
            to,
        };
        self.act(a, site, &brush, settings, weight, seen)
    }

    /// Does table act `act` on `site`, admitted against `seen` when it was
    /// previewed. Returns its receipt.
    ///
    /// # Errors
    ///
    /// As [`table::act`], or the commit is stale; the board is unchanged.
    pub fn act<A: Atlas + ?Sized>(
        &mut self,
        a: &A,
        site: SiteId,
        act: &TableAct,
        settings: &Settings,
        weight: &dyn Fn(u8) -> u64,
        seen: Option<&Seen>,
    ) -> Result<Receipt> {
        let reach = table::reach(a, site, act, &self.tables)?;
        let (mut stores, mut tables) = (self.stores.clone(), self.tables.clone());
        let acted = table::act(
            a,
            site,
            act,
            &mut stores,
            &mut tables,
            settings,
            weight,
            Some(ActId(self.records)),
        )?;
        self.keep(a, stores, tables, acted.records.len() as u64, seen, &reach)
    }

    /// Undoes the act `receipt` kept, as [`table::undo`] does. Returns the
    /// undo's own receipt, so it can be undone in turn.
    ///
    /// # Errors
    ///
    /// Stale, or the geometry refuses; the board is unchanged then.
    pub fn undo<A: Atlas + ?Sized>(
        &mut self,
        a: &A,
        receipt: &Receipt,
        settings: &Settings,
    ) -> Result<Receipt> {
        let (mut stores, mut tables) = (self.stores.clone(), self.tables.clone());
        table::undo(
            a,
            receipt,
            &mut stores,
            &mut tables,
            settings,
            Some(ActId(self.records)),
        )?;
        self.keep(a, stores, tables, 0, None, &Reach::new())
    }

    /// Keeps worked copies after admitting them against `seen`.
    fn keep<A: Atlas + ?Sized>(
        &mut self,
        a: &A,
        stores: BTreeMap<SiteId, SiteStore<u8>>,
        tables: BTreeMap<SiteId, HunkTable>,
        records: u64,
        seen: Option<&Seen>,
        reach: &Reach,
    ) -> Result<Receipt> {
        let receipt = Receipt::between(a, (&self.stores, &self.tables), (&stores, &tables))?;
        if let Some(seen) = seen {
            seen.admit(a, &self.stores, &self.tables, &receipt, reach)?;
        }
        self.stores = stores;
        self.tables = tables;
        self.records += records;
        Ok(receipt)
    }

    /// What a preview of `act` on this board reads: its dry run's receipt
    /// and what it saw, for the commit to be admitted against.
    ///
    /// # Errors
    ///
    /// As [`Board::act`].
    pub fn preview<A: Atlas + ?Sized>(
        &self,
        a: &A,
        site: SiteId,
        act: &TableAct,
        settings: &Settings,
        weight: &dyn Fn(u8) -> u64,
    ) -> Result<(Receipt, Seen)> {
        let reach = table::reach(a, site, act, &self.tables)?;
        let receipt = self.clone().act(a, site, act, settings, weight, None)?;
        let seen = Seen::of(a, &self.stores, &self.tables, &receipt, &reach)?;
        Ok((receipt, seen))
    }

    /// Base columns `min..max` of `site` as the occupancy view reads them:
    /// the store with resting footprints laid over it, `depth` cells of rock
    /// under the window's lowest soil, and no fluid.
    ///
    /// # Errors
    ///
    /// The atlas cannot answer the site, or the resting invariant fails.
    pub fn volume<A: Atlas + ?Sized>(
        &self,
        a: &A,
        site: SiteId,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
    ) -> Result<Volume> {
        let empty = store::empty(0);
        let held = self.stores.get(&site).unwrap_or(&empty);
        let volume = Volume::stored(a, site, min, max, depth, held)?;
        if self.tables.is_empty() {
            return Ok(volume);
        }
        Ok(Occupancy::over(a, volume, held, &self.tables, &())?.into_volume())
    }

    /// The hunks the board holds on `site`, every one unbooked: what the
    /// sim reads into its ledger when it is switched on.
    ///
    /// # Errors
    ///
    /// The atlas cannot answer the site's derived hunks.
    pub fn hunks<A: Atlas + ?Sized>(&self, a: &A, site: SiteId) -> Result<Vec<HunkId>> {
        Ok(match self.tables.get(&site) {
            Some(t) => t.all(a, site)?.into_keys().collect(),
            None => Vec::new(),
        })
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
