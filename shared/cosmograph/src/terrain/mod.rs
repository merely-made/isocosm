use crate::{
    Result,
    rules::Skeleton,
    schema::{Footprint, Id, Key, Material, Site},
    simulation::Genesis,
};
use isometer_space::{Atlas, Border, Materials};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct View<'a> {
    pub seed: u64,
    pub grid: Option<&'a crate::map::Grid>,
    pub sites: &'a BTreeMap<Id, Site>,
    pub footprint: Footprint,
    pub skeleton: &'a Skeleton,
    pub materials: &'a [Material],
    pub hunks: Option<&'a BTreeMap<Id, isometer_space::hunks::HunkTable>>,
}

impl<'a> View<'a> {
    pub fn of(genesis: &'a Genesis) -> Result<Self> {
        Self::over(genesis, &genesis.sites)
    }

    pub fn over(genesis: &'a Genesis, sites: &'a BTreeMap<Id, Site>) -> Result<Self> {
        Ok(Self {
            seed: genesis.seed,
            grid: genesis.regional_grid(),
            sites,
            footprint: genesis
                .world
                .footprint
                .ok_or("a world without a footprint")?,
            skeleton: genesis
                .rules
                .skeleton
                .as_ref()
                .ok_or("a world without a skeleton")?,
            materials: &genesis.world.materials,
            hunks: None,
        })
    }

    fn condition(&self, site: Id, key: &Key) -> Result<i64> {
        if let Some(record) = self.sites.get(&site) {
            return record.conditions.get(key).copied().ok_or_else(|| "a site without its skeleton".into());
        }
        let grid = self.grid.filter(|g| g.at(site).is_some()).ok_or("an absent site")?;
        if key == &self.skeleton.elevation {
            return Ok(grid.height_at(self.seed, site, "map:elevation", grid.elevation));
        }
        if key == &self.skeleton.relief {
            return Ok(grid.height_at(self.seed, site, "map:relief", grid.relief));
        }
        match grid.sea {
            crate::map::Sea::Height { sea_height } if key == &self.skeleton.water => Ok(sea_height),
            _ => Err("an absent condition".into()),
        }
    }

    fn material(&self, key: &str) -> Result<u8> {
        self.materials
            .iter()
            .position(|m| m.key == key)
            .map(|id| id as u8)
            .ok_or_else(|| format!("a world without {key}"))
    }
}

impl Atlas for View<'_> {
    fn seed(&self) -> u64 {
        self.seed
    }

    fn footprint(&self) -> isometer_space::Footprint {
        isometer_space::Footprint {
            sides: self.footprint.sides,
            side: self.footprint.side,
        }
    }

    fn sites(&self) -> Vec<Id> {
        self.sites.keys().copied().collect()
    }

    fn terrain_seed(&self, site: Id) -> Result<u64> {
        if let Some(s) = self.sites.get(&site) {
            return Ok(s.terrain_seed);
        }
        self.grid.and_then(|g| g.at(site)).ok_or("an absent site")?;
        Ok(crate::draw(self.seed, "terrain", &[site]))
    }

    fn elevation(&self, site: Id) -> Result<i64> {
        self.condition(site, &self.skeleton.elevation)
    }

    fn relief(&self, site: Id) -> Result<i64> {
        self.condition(site, &self.skeleton.relief)
    }

    fn water(&self, site: Id) -> Result<i64> {
        self.condition(site, &self.skeleton.water)
    }

    fn border(&self, site: Id, side: u8) -> Option<(Id, Border)> {
        let Some(record) = self.sites.get(&site) else {
            let (to, b) = self.grid?.border(site, side)?;
            return Some((to, Border { side: b.side, enters: b.enters, flipped: b.flipped }));
        };
        record.routes.iter().find_map(|r| {
            let b = r.border.filter(|b| b.side == side)?;
            Some((
                r.to,
                Border {
                    side: b.side,
                    enters: b.enters,
                    flipped: b.flipped,
                },
            ))
        })
    }

    fn materials(&self) -> Result<Materials> {
        Ok(Materials {
            air: self.material("world:air")?,
            water: self.material("world:water")?,
            soil: self.material("world:soil")?,
            rock: self.material("world:rock")?,
        })
    }

    fn content(&self, at: isometer_core::VolumeRef) -> Option<&isometer_core::hunk::HunkContent> {
        self.hunks?.values().find_map(|t| t.contents.get(&at).map(|(c, _)| c))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_lift_draws_as_the_sim_does() {
        for seed in [0, 7, u64::MAX] {
            for domain in ["terrain:corner", "terrain:edge", "terrain:detail", ""] {
                let values = [seed, 3, 1 << 40];
                assert_eq!(
                    crate::draw(seed, domain, &values),
                    isometer_space::draw(seed, domain, &values)
                );
            }
        }
    }
}
