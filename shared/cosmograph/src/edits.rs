// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! In-site space through isometer (rulings 670 and 696): the sim keeps each
//! edit as an asserted fact, its provenance, and writes it once into the
//! site stores, which hold each site's bricks that differ from the lift
//! (case 1312); isometer lifts a site over its store and derives its
//! places. Nothing replays the edits. Edits are made through the hunks
//! module's `edit_as`. A member may also name the patch or room it stands
//! in (740).

use crate::{Result, schema::*, simulation::Simulation, terrain::View};
use isometer_space::{Atlas, Chunk, Edit, Op, edit::Moved, places::PlaceId, store, volume::Volume};

impl Simulation {
    /// The world's sites as isometer reads them, with conditions as they
    /// stand.
    pub fn atlas(&self) -> Result<View<'_>> {
        Ok(View {
            hunks: Some(&self.state.hunks),
            ..View::over(&self.genesis, &self.state.sites)?
        })
    }

    pub(crate) fn admit(&self, site: Id, edit: &Edit) -> Result<()> {
        let atlas = self.atlas()?;
        if !self.state.sites.contains_key(&site) {
            return Err("unknown site".into());
        }
        edit.check(&atlas)?;
        if let Op::Fill(id) = edit.op
            && (usize::from(id) >= self.genesis.world.materials.len() || id == atlas.materials()?.air)
        {
            return Err("a fill of no material".into());
        }
        Ok(())
    }

    /// Names the patch or room `entity` stands in, or none. The member is
    /// split out of its cohort first, and the place must be in its site.
    /// The sim never sees a member move within its site, so its game
    /// names the new place as it moves it, and `None` returns it to the
    /// site; a move to another site clears it (ruling 740).
    pub fn set_patch(&mut self, entity: Id, patch: Option<PlaceId>) -> Result<()> {
        let member = self.state.population.get(entity).ok_or("unknown entity")?;
        if patch.is_some_and(|p| member.resident_site() != Some(p.site)) {
            return Err("a patch outside the entity's site".into());
        }
        self.state.population.lift(entity)?.patch = patch;
        Ok(())
    }

    /// Chunk `at` of `site` at `level`, its stored cells as exceptions.
    pub fn lift(&self, site: Id, level: u8, at: [u32; 2]) -> Result<Chunk> {
        store::chunk(&self.atlas()?, site, level, at, self.state.stores.get(&site))
    }

    /// Base columns `min..max` of `site` as the occupancy view reads them
    /// (destructible volumes brief §6.4): its store, with the footprints of
    /// resting hunks laid over it, `depth` cells of rock held under the
    /// window's lowest soil.
    pub fn volume(&self, site: Id, min: [i64; 2], max: [i64; 2], depth: i64) -> Result<Volume> {
        let empty = store::empty(0);
        let held = self.state.stores.get(&site).unwrap_or(&empty);
        self.occupied(Volume::stored(&self.atlas()?, site, min, max, depth, held)?)
    }

    /// `volume`, a window of its site's store, as the occupancy view reads
    /// it: resting hunks and the fluid cells at or over the world's depth.
    pub(crate) fn occupied(&self, volume: Volume) -> Result<Volume> {
        if self.state.hunks.is_empty() && self.state.cells.is_empty() {
            return Ok(volume);
        }
        let empty = store::empty(0);
        let held = self.state.stores.get(&volume.site).unwrap_or(&empty);
        let full: Vec<u32> = self
            .genesis
            .world
            .materials
            .iter()
            .map(|m| match (m.flow, m.density) {
                (Some(_), Some(d)) => u32::try_from(d).unwrap_or(u32::MAX),
                _ => 0,
            })
            .collect();
        let fluids = crate::cells::FluidView {
            cells: &self.state.cells,
            full: &full,
            depth: self.genesis.world.hunks.fluid_depth,
        };
        Ok(isometer_space::hunks::Occupancy::over(&self.atlas()?, volume, held, &self.state.hunks, &fluids)?.into_volume())
    }

    /// The cells of each material `edit` would move if asserted now.
    pub fn moved(&self, site: Id, edit: &Edit) -> Result<Moved> {
        store::tally(&self.atlas()?, &self.state.stores, site, edit)
    }
}
