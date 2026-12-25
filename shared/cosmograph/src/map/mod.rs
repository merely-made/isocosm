mod address;
mod passages;
mod patch;
mod grid;
pub mod sphere;

pub use address::CellAddress;
pub use patch::{Address, PATCHES, Words};
pub use grid::{Grid, Sea, SHAPES, GRID_SIDE, SITE_SIDE, WORLD_SPAN};
mod water;
#[cfg(test)]
mod regions;
pub use water::SeaArea;

use crate::{
    Result,
    rules::Skeleton,
    schema::{Border, Footprint, Id, Key, Material, Site},
    simulation::Genesis,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    Grid(Grid),
}

pub(crate) struct Laid {
    pub sites: BTreeMap<Id, Site>,
    pub conditions: BTreeSet<Key>,
    pub skeleton: Skeleton,
    pub footprint: Footprint,
    pub shape: Key,
    pub materials: Vec<Material>,
}

impl Layout {
    pub fn at(&self, site: Id) -> Option<[u32; 2]> {
        match self {
            Layout::Grid(grid) => grid.at(site),
        }
    }

    pub(crate) fn lay(&self, seed: u64, sites: u32) -> Result<Laid> {
        match self {
            Layout::Grid(grid) => grid.lay(seed, sites),
        }
    }
}

pub fn default_skeleton() -> Skeleton {
    Skeleton {
        elevation: "terrain:elevation".into(),
        relief: "terrain:relief".into(),
        water: "terrain:water".into(),
    }
}

pub fn default_materials() -> Vec<Material> {
    ["world:air", "world:water", "world:soil", "world:rock"]
        .into_iter()
        .map(|key| Material {
            key: key.into(),
            lineage: "world:ground".into(),
            density: None,
            account: None,
            flow: None,
            burn: None,
        })
        .collect()
}

pub(crate) fn validate(g: &Genesis) -> Result<()> {
    validate_sites(g, &g.sites)
}

pub(crate) fn validate_sites(g: &Genesis, sites: &BTreeMap<Id, Site>) -> Result<()> {
    let mut named = BTreeSet::new();
    for material in &g.world.materials {
        if !named.insert(&material.key) || !g.lineages.contains_key(&material.lineage) {
            return Err("a material named twice or of an absent lineage".into());
        }
    }
    for m in &g.world.materials {
        let matter = |k: &Key| {
            matches!(g.rules.accounts.get(k), Some(crate::rules::AccountKind::Matter { .. }))
        };
        match (&m.density, &m.account) {
            (None, None) => {},
            (Some(d), Some(k)) if *d > 0 && matter(k) => {},
            _ => return Err("a material's density and matter account set apart".into()),
        }
    }
    for (class, m) in &g.world.tissues {
        let material = g.world.materials.get(usize::from(*m)).ok_or("a tissue mapped to no material")?;
        if !crate::hunks::TISSUES.contains(&class.as_str()) || material.key == "world:air" {
            return Err("a tissue map names no dead class or maps one to air".into());
        }
    }
    crate::lineage::form::validate(&g.world, &g.lineages)?;
    if g.world.materials.len() > 256 {
        return Err("more materials than a voxel can name".into());
    }
    crate::schema::validate_fields(&g.world, &g.rules)?;
    let bordered = sites.values()
        .flat_map(|s| &s.routes)
        .any(|r| r.border.is_some());
    match g.world.footprint {
        None if bordered => return Err("a border on a world without a footprint".into()),
        None => {},
        Some(f) => {
            if !(3..=12).contains(&f.sides) || f.side < u64::from(isometer_space::SPANS) {
                return Err("invalid site footprint".into());
            }
            for (&id, site) in sites {
                let mut used = BTreeSet::new();
                for route in &site.routes {
                    let Some(b) = route.border else { continue };
                    if b.side >= f.sides || b.enters >= f.sides {
                        return Err("a border outside its footprint".into());
                    }
                    if !used.insert(b.side) {
                        return Err("a site side with two borders".into());
                    }
                    let reverse = Border {
                        side: b.enters,
                        enters: b.side,
                        flipped: b.flipped,
                    };
                    let met = match sites.get(&route.to) {
                        Some(to) => to.routes.iter().any(|r| r.to == id && r.border == Some(reverse)),
                        None => g.regional_grid().and_then(|grid| grid.border(route.to, b.enters))
                            == Some((id, reverse)),
                    };
                    if !met {
                        return Err("a border without its reverse".into());
                    }
                }
            }
        },
    }
    if let Some(skeleton) = &g.rules.skeleton {
        for key in [&skeleton.elevation, &skeleton.relief, &skeleton.water] {
            if !g.rules.conditions.contains(key) {
                return Err("an undeclared skeleton condition".into());
            }
            if sites.values().any(|s| !s.conditions.contains_key(key)) {
                return Err("a site without its skeleton".into());
            }
        }
        if sites.values().any(|s| s.conditions[&skeleton.relief] < 0) {
            return Err("a site with negative relief".into());
        }
    }
    Ok(())
}

pub fn position(genesis: &Genesis, site: Id) -> Option<[u32; 2]> {
    genesis.founding.as_ref()?.map.as_ref()?.at(site)
}
