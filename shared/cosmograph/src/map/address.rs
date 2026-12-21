use super::{Grid, Layout, Sea, WORLD_SPAN};
use crate::{
    Result, Simulation,
    schema::{Id, Site},
    simulation::Genesis,
};
use isometer_space::{Border, border::across_cell};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CellAddress {
    pub site: Id,
    pub cell: [i64; 3],
}

impl Grid {
    fn checked_side(&self) -> Result<i64> {
        self.validate(
            self.width
                .checked_mul(self.height)
                .ok_or("grid extent overflow")?,
        )?;
        Ok(self.side as i64)
    }

    pub fn locate(&self, [x, y, z]: [i64; 3]) -> Result<CellAddress> {
        let side = self.checked_side()?;
        let plane = |value: i64, count: u32| -> Result<(u32, i64)> {
            let width = i64::from(count) * side;
            let at = value
                .checked_add(width / 2)
                .filter(|p| (0..width).contains(p))
                .ok_or("outside the map footprint")?;
            Ok(((at / side) as u32, at % side))
        };
        let (col, u) = plane(x, self.width)?;
        let (row, v) = plane(z, self.height)?;
        check_vertical(y)?;
        Ok(CellAddress {
            site: self.id(col, row),
            cell: [u, y, v],
        })
    }

    pub fn position(&self, at: CellAddress) -> Result<[i64; 3]> {
        let side = self.checked_side()?;
        let [c, r] = self.at(at.site).ok_or("outside the map footprint")?;
        let [x, y, z] = at.cell;
        check_vertical(y)?;
        if !(0..side).contains(&x) || !(0..side).contains(&z) {
            return Err("outside the site footprint".into());
        }
        Ok([
            i64::from(c) * side + x - i64::from(self.width) * side / 2,
            y,
            i64::from(r) * side + z - i64::from(self.height) * side / 2,
        ])
    }

    pub fn step(&self, at: CellAddress, side: u8) -> Result<Option<CellAddress>> {
        self.position(at)?;
        let [dx, dz] = *[[0, -1], [1, 0], [0, 1], [-1, 0]]
            .get(usize::from(side))
            .ok_or("unknown direction")?;
        let [x, y, z] = at.cell;
        let cell = [x + dx, y, z + dz];
        let length = self.side as i64;
        if (0..length).contains(&cell[0]) && (0..length).contains(&cell[2]) {
            return Ok(Some(CellAddress { cell, ..at }));
        }
        Ok(self.border(at.site, side).map(|(site, b)| CellAddress {
            site,
            cell: across_cell(
                cell,
                Border {
                    side,
                    enters: b.enters,
                    flipped: b.flipped,
                },
                length,
            ),
        }))
    }
}

fn check_vertical(y: i64) -> Result<()> {
    if (-WORLD_SPAN / 2..WORLD_SPAN / 2).contains(&y) {
        Ok(())
    } else {
        Err("outside the playable height".into())
    }
}

impl Genesis {
    pub fn grid(&self) -> Option<&Grid> {
        let Layout::Grid(grid) = self.founding.as_ref()?.map.as_ref()?;
        Some(grid)
    }

    pub(crate) fn regional_grid(&self) -> Option<&Grid> {
        let grid = self.grid()?;
        (u64::from(grid.width) * u64::from(grid.height) > self.sites.len() as u64).then_some(grid)
    }

    pub fn contains_site(&self, id: Id) -> bool {
        self.sites.contains_key(&id)
            || self
                .regional_grid()
                .is_some_and(|grid| grid.at(id).is_some())
    }

    pub(crate) fn untouched_site(&self, id: Id) -> Result<Site> {
        let grid = self.regional_grid().ok_or("unknown site")?;
        let Sea::Height { sea_height } = grid.sea else {
            return Err("missing resolved sea height".into());
        };
        let mut site = grid.site(self.seed, id, sea_height)?;
        if let Some(preset) = self.founding.as_ref().and_then(|f| f.preset) {
            preset.apply_site(&mut site);
        }
        Ok(site)
    }

    pub(crate) fn found_site(&mut self, id: Id) -> Result<&mut Site> {
        if !self.sites.contains_key(&id) {
            let site = self.untouched_site(id)?;
            let ground = self.population.ground(id, self.started)?;
            self.population.groups.insert(id, ground);
            self.sites.insert(id, site);
        }
        self.sites
            .get_mut(&id)
            .ok_or_else(|| "site was not founded".into())
    }
}

impl Simulation {
    pub fn site(&self, id: Id) -> Result<std::borrow::Cow<'_, Site>> {
        if let Some(site) = self.state.sites.get(&id) {
            return Ok(std::borrow::Cow::Borrowed(site));
        }
        let mut site = self.genesis.untouched_site(id)?;
        if let Some(founding) = &self.genesis.founding
            && founding.ecology
        {
            crate::ecology::seed_site(founding, id, &mut site)?;
            if founding.ecology_rates == crate::ecology::Rates::WorldTime {
                crate::ecology::world_time::media(&self.genesis)(&mut site);
            }
        }
        Ok(std::borrow::Cow::Owned(site))
    }

    pub(crate) fn retain_site(&mut self, id: Id) -> Result<()> {
        self.retain_sites([id], self.conserved)
    }

    pub(crate) fn retain_sites(
        &mut self,
        ids: impl IntoIterator<Item = Id>,
        mut conserved: u128,
    ) -> Result<()> {
        let mut pending = std::collections::BTreeMap::new();
        for id in ids {
            if self.state.sites.contains_key(&id) || pending.contains_key(&id) {
                continue;
            }
            let site = self.site(id)?.into_owned();
            let ground = self.state.population.ground(id, self.genesis.started)?;
            let mass = crate::spread::ledger_mass(
                &site.accounts,
                &self.genesis.rules,
                &self.state.spreads,
            );
            conserved = conserved.checked_add(mass).ok_or("matter overflow")?;
            pending.insert(id, (site, ground));
        }
        let limit = self.genesis.rules.limits.entities;
        if !pending.is_empty()
            && self.state.population.next_id > limit
            && self
                .state
                .population
                .count()
                .checked_add(pending.len() as u64)
                .is_none_or(|count| count > limit)
        {
            return Err("entity limit".into());
        }
        if let Some(births) = self.pass.as_mut().and_then(|pass| pass.births.as_mut()) {
            births.population += pending.len() as u64;
        }
        for (id, (site, ground)) in pending {
            if let Some(journal) = &mut self.journal {
                journal.new_site(id);
                journal.group(id, None);
            }
            self.state.sites.insert(id, site);
            self.state.population.groups.insert(id, ground);
            if let Some(targets) = &mut self.targets {
                targets.touch(&self.state.population, [id]);
            }
            if let Some(filed) = &mut self.filed {
                let world = crate::schedule::World::of(&self.state, &self.genesis.rules);
                filed.touch(&self.state.population, [id], &world);
            }
        }
        self.conserved = conserved;
        Ok(())
    }
}
