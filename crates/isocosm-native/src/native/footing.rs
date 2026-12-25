use cosmograph::{Session, schema::Id, spatial::embodiment::site_window};
use isometer_space::volume::Volume;

const STEP_UP: i64 = 4;
const HEADROOM: i64 = 4;
const FOOT_MICROMETRES: u64 = 304_800;

pub fn cells_per_foot(session: &Session) -> i64 {
    let unit = session.sim.genesis().world.base_unit_micrometres.max(1);
    i64::try_from((FOOT_MICROMETRES + unit / 2) / unit).unwrap_or(1).max(1)
}

pub(super) struct Footing(Volume, i64);

impl Footing {
    pub(super) fn around(session: &Session, site: Id, [x, z]: [i64; 2]) -> Result<Self, String> {
        let rules = &session.sim.genesis().rules;
        let template = rules
            .spatial_templates
            .as_ref()
            .ok_or("this world has no voxel regions to stand in")?;
        let w = site_window(template, [x, 0, z]);
        Ok(Self(session.sim.volume(site, w.min, w.max, w.depth)?, cells_per_foot(session)))
    }

    fn clear(&self, [x, z]: [i64; 2], y: i64) -> bool {
        self.0.material([x, y, z]) == Some(self.0.materials.air)
    }

    pub(super) fn open(&self, [x, y, z]: [i64; 3]) -> bool {
        let materials = &self.0.materials;
        let held = self.0.material([x, y, z]);
        held.is_some_and(|held| held == materials.air || held == materials.water)
    }

    fn room(&self, column: [i64; 2], y: i64) -> bool {
        (y..y + HEADROOM * self.1).all(|y| self.clear(column, y))
    }

    fn floor(&self, column: [i64; 2], mut y: i64) -> i64 {
        while y > self.0.datum && self.clear(column, y - 1) {
            y -= 1;
        }
        y
    }

    pub(super) fn step(&self, column: [i64; 2], from: i64) -> Option<i64> {
        (from..=from + STEP_UP * self.1)
            .rev()
            .find(|y| !self.clear(column, y - 1) && self.room(column, *y))
            .or_else(|| self.room(column, from).then(|| self.floor(column, from)))
    }

    pub(super) fn walk(&self, from: [i64; 3], to: [i64; 2]) -> Option<[i64; 3]> {
        let start = [from[0], from[2]];
        let delta = [0, 1].map(|k| to[k] - start[k]);
        let steps = delta[0].abs().max(delta[1].abs());
        let (mut at, mut y) = (start, self.floor(start, from[1]));
        for n in 1..=steps {
            let next =
                [0, 1].map(|k| start[k] + (2 * delta[k] * n + steps).div_euclid(2 * steps));
            y = [[next[0], at[1]], [at[0], next[1]]].into_iter().find_map(|corner| {
                let straight = corner == at || corner == next;
                self.step(next, if straight { y } else { self.step(corner, y)? })
            })?;
            at = next;
        }
        Some([at[0], y, at[1]])
    }
}
