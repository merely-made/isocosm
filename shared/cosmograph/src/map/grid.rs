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

impl Grid {
    pub fn drawn(seed: u64) -> Self {
        Self::outline(seed).suggest_sea(seed)
    }

    pub fn drawn_region(seed: u64, width: u32, height: u32) -> Result<Self> {
        if !(2..=16).contains(&width) || !(2..=16).contains(&height) {
            return Err("invalid regional dimensions".into());
        }
        Ok(Self { width, height, ..Self::outline(seed) }.suggest_sea(seed))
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
        let level = self.smooth_at(x, z, |id| {
            sample(seed, "map:elevation", self.elevation, id)
        });
        self.sea = Sea::Height { sea_height: level };
        self
    }

    pub(super) fn lay(&self, seed: u64, sites: u32) -> Result<Laid> {
        let dimensions_valid = if self.shape == "shape:sphere" {
            let n = self.width / 3;
            (1..=6).contains(&n) && self.width == 3 * n && self.height == 2 * n
        } else {
            (2..=16).contains(&self.width) && (2..=16).contains(&self.height)
        };
        if !SHAPES.contains(&self.shape.as_str()) || !dimensions_valid
            || !(16..=1 << 20).contains(&self.side)
            || self.elevation[0] > self.elevation[1]
            || self.relief[0] < 0
            || self.relief[0] > self.relief[1]
            || self.elevation[0] < -BAND
            || self.elevation[1] > BAND
            || self.relief[1] > BAND
            || match self.sea {
                Sea::Height { sea_height } => !(-BAND..=BAND).contains(&sea_height),
                Sea::Percentile { sea_per_mille } => sea_per_mille > 1000,
            }
        {
            return Err("map parameters outside declared generator domain".into());
        }
        if u64::from(sites) != u64::from(self.width) * u64::from(self.height) {
            return Err("a map's sites disagree with its founding's".into());
        }
        let skeleton = default_skeleton();
        let elevation = self.smoothed(seed, "map:elevation", self.elevation);
        let relief = self.smoothed(seed, "map:relief", self.relief);
        let water = match self.sea {
            Sea::Height { sea_height } => sea_height,
            Sea::Percentile { sea_per_mille } => sea_level(&elevation, sea_per_mille),
        };
        let draw = |domain: &str, values: &[u64]| crate::draw(seed, domain, values);
        let mut laid = BTreeMap::new();
        for (id, (column, row)) in self.cells().enumerate() {
            let id = id as Id;
            let routes = (0..4u8)
                .filter_map(|side| {
                    let (c, r, enters) = self.across(column, row, side)?;
                    let to = self.id(c, r);
                    (to != id).then(|| Route {
                        to,
                        travel: 1 + draw("map:travel", &[id, side.into()]) % 4,
                        transmission: 500_000
                            + (draw("map:transmission", &[id, side.into()]) % 500_001) as u32,
                        border: Some(Border {
                            side,
                            enters,
                            flipped: false,
                        }),
                        authored: None,
                    })
                })
                .collect();
            let conditions = BTreeMap::from([
                ("world:habitable".into(), 1),
                ("world:weather".into(), 0),
                (skeleton.elevation.clone(), elevation[id as usize]),
                (skeleton.relief.clone(), relief[id as usize]),
                (skeleton.water.clone(), water),
            ]);
            let site = Site {
                terrain_seed: draw("terrain", &[id]),
                accounts: BTreeMap::new(),
                conditions,
                routes,
                authored: None,
            };
            laid.insert(id, site);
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

    fn cells(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (0..self.height).flat_map(move |row| (0..self.width).map(move |column| (column, row)))
    }

    pub fn at(&self, site: Id) -> Option<[u32; 2]> {
        let w = u64::from(self.width);
        (site < w * u64::from(self.height)).then(|| [(site % w) as u32, (site / w) as u32])
    }

    fn id(&self, column: u32, row: u32) -> Id {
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

    fn smoothed(&self, seed: u64, domain: &str, band: [i64; 2]) -> Vec<i64> {
        let raw: Vec<i64> = self.cells()
            .map(|(c, r)| sample(seed, domain, band, self.id(c, r)))
            .collect();
        self.cells()
            .map(|(c, r)| self.smooth_at(c, r, |id| raw[id as usize]))
            .collect()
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
