// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What a host reads to step a site's hunks (destructible volumes brief
//! §9): the store alone as ground, since in a tactile world every hunk is a
//! body of its own; the hunks with their content and joints as the record
//! holds them; a hunk's mass from its books; and the sites with a hunk
//! still moving, which a tick boundary hands back or settles.

use crate::{Result, schema::Id, simulation::Simulation, terrain::View};
use isometer_core::hunk::{Hunk, HunkContent, HunkId, Joint, Rest};
use isometer_space::store;
use isometer_space::volume::Volume;
use std::collections::BTreeSet;

impl Simulation {
    /// Base columns `min..max` of `site`'s store, with no hunk footprint
    /// laid over it: the ground a host's tactile world stands hunks on.
    pub fn store_volume(
        &self,
        site: Id,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
    ) -> Result<Volume> {
        let empty = store::empty(0);
        let held = self.state.stores.get(&site).unwrap_or(&empty);
        Volume::stored(&self.atlas()?, site, min, max, depth, held)
    }

    /// Every hunk of `site` with its content, in id order, and the site's
    /// joints.
    pub fn site_hunks(&self, site: Id) -> Result<(Vec<(Hunk, HunkContent)>, Vec<Joint>)> {
        let a = View::over(&self.genesis, &self.state.sites)?;
        let table = self.state.hunks.get(&site).cloned().unwrap_or_default();
        let mut out = Vec::new();
        for hunk in table.all(&a, site)?.into_values() {
            let content = table
                .content(&a, hunk.content)
                .ok_or("a hunk with no content")?
                .clone();
            out.push((hunk, content));
        }
        Ok((out, table.joints.clone()))
    }

    /// A hunk's mass: its books in the ledger's unit, as an organism's
    /// ledger is weighed.
    pub fn hunk_mass(&self, site: Id, id: HunkId) -> u128 {
        crate::spread::ledger_mass(
            &super::held(&self.state, site, id),
            &self.genesis.rules,
            &self.state.spreads,
        )
    }

    /// The weight of a voxel of material `m` in a hunk's centroid and
    /// inertia: its declared density, one where it declares none.
    pub fn voxel_weight(&self, m: u8) -> u64 {
        self.genesis
            .world
            .materials
            .get(usize::from(m))
            .and_then(|x| x.density)
            .unwrap_or(1)
    }

    /// The sites `participant` has in view: those its camera frames show
    /// and those its played bodies stand in. A host steps these sites'
    /// hunks; every other site's moving hunks take the integer settle.
    pub fn viewed_sites(&self, participant: Id) -> BTreeSet<Id> {
        let framed = self
            .state
            .attention
            .frames_of(participant)
            .into_iter()
            .filter_map(|r| match r {
                crate::attention::Region::Frame { site, .. }
                | crate::attention::Region::Site(site) => Some(site),
                crate::attention::Region::Location(_) => None,
            });
        let played = self.played(participant).into_iter().filter_map(|id| {
            self.state
                .population
                .get(id)
                .and_then(|e| e.resident_site())
        });
        framed.chain(played).collect()
    }

    /// The sites holding a moving hunk, in id order.
    pub fn moving_sites(&self) -> Result<Vec<Id>> {
        // A world that holds no hunk has none moving, footprint or not.
        if self.state.hunks.is_empty() {
            return Ok(Vec::new());
        }
        let a = View::over(&self.genesis, &self.state.sites)?;
        let mut out = Vec::new();
        for (site, table) in &self.state.hunks {
            if table
                .all(&a, *site)?
                .values()
                .any(|h| h.rest == Rest::Moving)
            {
                out.push(*site);
            }
        }
        Ok(out)
    }
}
