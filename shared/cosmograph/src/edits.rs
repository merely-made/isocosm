use crate::{Result, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::HunkContent;
use isometer_space::{
    Atlas, Chunk, Edit, Op, edit::Moved, hunks::HunkTable, places::PlaceId, store, volume::Volume,
};
use std::collections::BTreeMap;

impl Simulation {
    pub fn atlas(&self) -> Result<View<'_>> {
        Ok(View {
            hunks: Some(&self.state.hunks),
            ..View::over(&self.genesis, &self.state.sites)?
        })
    }

    pub(crate) fn admit(&self, site: Id, edit: &Edit) -> Result<()> {
        self.admit_holding(site, edit, None)
    }

    pub(crate) fn admit_holding(
        &self,
        site: Id,
        edit: &Edit,
        content: Option<&HunkContent>,
    ) -> Result<()> {
        let mut brought = BTreeMap::new();
        if let Some(content) = content {
            let mut table = HunkTable::default();
            table.contents.insert(content.volume_ref(), (content.clone(), 1));
            brought.insert(site, table);
        }
        let mut atlas = self.atlas()?;
        if content.is_some() {
            atlas.hunks = Some(&brought);
        }
        if !self.state.sites.contains_key(&site) && !self.genesis.contains_site(site) {
            return Err("unknown site".into());
        }
        edit.check(&atlas)?;
        if self.genesis.grid().is_some() {
            let [lo, hi] = edit.shape.extent(&atlas)?;
            let edge = crate::map::WORLD_SPAN / 2;
            if lo[1] < -edge || hi[1] > edge || lo[1] >= edge {
                return Err("edit exceeds the playable height".into());
            }
        }
        if let Op::Fill(id) = edit.op
            && (usize::from(id) >= self.genesis.world.materials.len() || id == atlas.materials()?.air)
        {
            return Err("a fill of no material".into());
        }
        Ok(())
    }

    pub fn set_patch(&mut self, entity: Id, patch: Option<PlaceId>) -> Result<()> {
        let member = self.state.population.get(entity).ok_or("unknown entity")?;
        if patch.is_some_and(|p| member.resident_site() != Some(p.site)) {
            return Err("a patch outside the entity's site".into());
        }
        self.state.population.lift(entity)?.patch = patch;
        Ok(())
    }

    pub fn lift(&self, site: Id, level: u8, at: [u32; 2]) -> Result<Chunk> {
        store::chunk(&self.atlas()?, site, level, at, self.state.stores.get(&site))
    }

    pub fn volume(&self, site: Id, min: [i64; 2], max: [i64; 2], depth: i64) -> Result<Volume> {
        let empty = store::empty(0);
        let held = self.state.stores.get(&site).unwrap_or(&empty);
        self.occupied(Volume::stored(&self.atlas()?, site, min, max, depth, held)?)
    }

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

    pub fn moved(&self, site: Id, edit: &Edit) -> Result<Moved> {
        store::tally(&self.atlas()?, &self.state.stores, site, edit)
    }
}
