use crate::{Result, schema::Id, simulation::Simulation, terrain::View};
use isometer_core::hunk::{Hunk, HunkContent, HunkId, Joint, Rest};
use isometer_space::store;
use isometer_space::volume::Volume;
use std::collections::BTreeSet;

impl Simulation {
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

    pub fn hunk_mass(&self, site: Id, id: HunkId) -> u128 {
        crate::spread::ledger_mass(
            &super::held(&self.state, site, id),
            &self.genesis.rules,
            &self.state.spreads,
        )
    }

    pub fn voxel_weight(&self, m: u8) -> u64 {
        self.genesis
            .world
            .materials
            .get(usize::from(m))
            .and_then(|x| x.density)
            .unwrap_or(1)
    }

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

    pub fn moving_sites(&self) -> Result<Vec<Id>> {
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
