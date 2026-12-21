use super::{Laid, default_materials, default_skeleton};
use crate::{
    Result,
    schema::{Border, Footprint, Id, Key, Route, Site},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grid {
    pub shape: Key,
    pub width: u32,
    pub height: u32,
    pub side: u64,
    pub elevation: [i64; 2],
    pub relief: [i64; 2],
    #[serde(flatten)]
    pub sea: Sea,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Sea {
    Height { sea_height: i64 },
    Percentile { sea_per_mille: u32 },
}

pub const SHAPES: [&str; 4] = ["shape:plane", "shape:ring", "shape:torus", "shape:sphere"];
const BAND: i64 = 1 << 40;
pub(crate) const FOUNDING_WINDOW: u32 = 16;
pub const WORLD_SPAN: i64 = 1 << 30;
pub const SITE_SIDE: u64 = 1 << 16;
pub const GRID_SIDE: u32 = 1 << 14;

impl Grid {
    pub fn drawn(seed: u64) -> Self {
        Self::outline(seed).suggest_sea(seed)
    }

    pub fn drawn_region(seed: u64, width: u32, height: u32) -> Result<Self> {
        if !(2..=GRID_SIDE).contains(&width) || !(2..=GRID_SIDE).contains(&height) {
            return Err("invalid regional dimensions".into());
        }
        let mut grid = Self::outline(seed);
        grid.width = width;
        grid.height = height;
        if width > FOUNDING_WINDOW || height > FOUNDING_WINDOW {
            grid.side = SITE_SIDE;
        }
        Ok(grid.suggest_sea(seed))
    }

    pub(crate) fn outline(seed: u64) -> Self {
        let pick = |domain: &str| crate::draw(seed, domain, &[]);
        let side = 16 * (16 + pick("map:side") % 113);
        Self {
            shape: SHAPES[(pick("map:shape") % 3) as usize].into(),
            width: 2 + (pick("map:width") % 15) as u32,
            height: 2 + (pick("map:height") % 15) as u32,
            side,
            elevation: [0, side as i64],
            relief: [0, side as i64 / 8],
            sea: Sea::Height { sea_height: 0 },
        }
    }

    pub(crate) fn suggest_sea(mut self, seed: u64) -> Self {
        let count = u64::from(self.width) * u64::from(self.height);
        let site = crate::draw(seed, "map:sea", &[]) % count;
        let [x, z] = self.at(site).expect("drawn site in its outline");
        let level = self.smooth_at(x, z, |id| sample(seed, "map:elevation", self.elevation, id));
        self.sea = Sea::Height { sea_height: level };
        self
    }

    pub(crate) fn validate(&self, sites: u32) -> Result<()> {
        let dimensions_valid = if self.shape == "shape:sphere" {
            let n = self.width / 3;
            (1..=GRID_SIDE / 3).contains(&n) && self.width == 3 * n && self.height == 2 * n
        } else {
            (2..=GRID_SIDE).contains(&self.width) && (2..=GRID_SIDE).contains(&self.height)
        };
        if !SHAPES.contains(&self.shape.as_str())
            || !dimensions_valid
            || !(16..=SITE_SIDE).contains(&self.side)
            || !self.side.is_multiple_of(u64::from(isometer_space::SPANS))
            || self.elevation[0] > self.elevation[1]
            || self.relief[0] < 0
            || self.relief[0] > self.relief[1]
            || self.elevation[0] < -BAND
            || self.elevation[1] > BAND
            || self.relief[1] > BAND
            || match self.sea {
                Sea::Height { sea_height } => !(-BAND..=BAND).contains(&sea_height),
                Sea::Percentile { sea_per_mille } => {
                    sea_per_mille > 1000 || sites > FOUNDING_WINDOW.pow(2)
                },
            }
        {
            return Err("map parameters outside declared generator domain".into());
        }
        if u64::from(sites) != u64::from(self.width) * u64::from(self.height) {
            return Err("a map's sites disagree with its founding's".into());
        }
        Ok(())
    }

    pub(super) fn lay(&self, seed: u64, sites: u32) -> Result<Laid> {
        self.validate(sites)?;
        let skeleton = default_skeleton();
        let water = match self.sea {
            Sea::Height { sea_height } => sea_height,
            Sea::Percentile { sea_per_mille } => {
                let heights: Vec<_> = (0..u64::from(sites))
                    .map(|id| self.height_at(seed, id, "map:elevation", self.elevation))
                    .collect();
                sea_level(&heights, sea_per_mille)
            },
        };
        let [w, h] = if sites <= FOUNDING_WINDOW.pow(2) {
            [self.width, self.height]
        } else {
            [
                self.width.min(FOUNDING_WINDOW),
                self.height.min(FOUNDING_WINDOW),
            ]
        };
        let mut laid = BTreeMap::new();
        for row in 0..h {
            for col in 0..w {
                let id = self.id((self.width - w) / 2 + col, (self.height - h) / 2 + row);
                laid.insert(id, self.site(seed, id, water)?);
            }
        }
        Ok(Laid {
            sites: laid,
            conditions: BTreeSet::from([
                skeleton.elevation.clone(),
                skeleton.relief.clone(),
                skeleton.water.clone(),
            ]),
            skeleton,
            footprint: Footprint {
                sides: 4,
                side: self.side,
            },
            shape: self.shape.clone(),
            materials: default_materials(),
        })
    }

    pub(crate) fn height_at(&self, seed: u64, site: Id, domain: &str, band: [i64; 2]) -> i64 {
        let [x, z] = self.at(site).expect("a validated grid address");
        self.smooth_at(x, z, |id| sample(seed, domain, band, id))
    }

    pub(crate) fn border(&self, id: Id, side: u8) -> Option<(Id, Border)> {
        if side >= 4 {
            return None;
        }
        let [x, z] = self.at(id)?;
        let (c, r, enters) = self.across(x, z, side)?;
        let to = self.id(c, r);
        (to != id).then_some((
            to,
            Border {
                side,
                enters,
                flipped: false,
            },
        ))
    }

    pub(crate) fn routes(&self, seed: u64, id: Id) -> Vec<Route> {
        (0..4u8)
            .filter_map(|side| {
                let (to, border) = self.border(id, side)?;
                let draw = |domain: &str| crate::draw(seed, domain, &[id, side.into()]);
                Some(Route {
                    to,
                    travel: 1 + draw("map:travel") % 4,
                    transmission: 500_000 + (draw("map:transmission") % 500_001) as u32,
                    border: Some(border),
                    authored: None,
                })
            })
            .collect()
    }

    pub(crate) fn site(&self, seed: u64, id: Id, water: i64) -> Result<Site> {
        self.at(id).ok_or("site outside the grid")?;
        let keys = default_skeleton();
        let routes = self.routes(seed, id);
        Ok(Site {
            terrain_seed: crate::draw(seed, "terrain", &[id]),
            accounts: BTreeMap::new(),
            conditions: BTreeMap::from([
                ("world:habitable".into(), 1),
                ("world:weather".into(), 0),
                (
                    keys.elevation,
                    self.height_at(seed, id, "map:elevation", self.elevation),
                ),
                (
                    keys.relief,
                    self.height_at(seed, id, "map:relief", self.relief),
                ),
                (keys.water, water),
            ]),
            routes,
            authored: None,
        })
    }

    pub fn at(&self, site: Id) -> Option<[u32; 2]> {
        let w = u64::from(self.width);
        (site < w * u64::from(self.height)).then(|| [(site % w) as u32, (site / w) as u32])
    }

    pub(super) fn id(&self, column: u32, row: u32) -> Id {
        u64::from(row) * u64::from(self.width) + u64::from(column)
    }

    fn across(&self, column: u32, row: u32, side: u8) -> Option<(u32, u32, u8)> {
        if self.shape == "shape:sphere" {
            return Some(super::sphere::across(self.width / 3, column, row, side));
        }
        let (wrap_x, wrap_z) = match self.shape.as_str() {
            "shape:ring" => (true, false),
            "shape:torus" => (true, true),
            _ => (false, false),
        };
        let (w, h) = (i64::from(self.width), i64::from(self.height));
        let (mut c, mut r) = (i64::from(column), i64::from(row));
        match side {
            0 => r -= 1,
            1 => c += 1,
            2 => r += 1,
            _ => c -= 1,
        }
        if wrap_x {
            c = c.rem_euclid(w);
        }
        if wrap_z {
            r = r.rem_euclid(h);
        }
        ((0..w).contains(&c) && (0..h).contains(&r)).then_some((c as u32, r as u32, (side + 2) % 4))
    }

    fn smooth_at(&self, x: u32, z: u32, read: impl Fn(Id) -> i64) -> i64 {
        let (mut sum, mut count) = (read(self.id(x, z)), 1);
        for side in 0..4 {
            if let Some((c, r, _)) = self.across(x, z, side) {
                sum += read(self.id(c, r));
                count += 1;
            }
        }
        sum / count
    }
}

fn sample(seed: u64, domain: &str, band: [i64; 2], id: Id) -> i64 {
    let span = (band[1] - band[0]) as u64 + 1;
    band[0] + (crate::draw(seed, domain, &[id]) % span) as i64
}

fn sea_level(elevations: &[i64], per_mille: u32) -> i64 {
    let mut sorted = elevations.to_vec();
    let at = (sorted.len() * per_mille as usize / 1000).min(sorted.len() - 1);
    *sorted.select_nth_unstable(at).1
}
