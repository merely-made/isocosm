use super::*;
use isometer_core::hunk::{Anchor, Joint};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Region {
    pub min: [i64; 2],
    pub max: [i64; 2],
}

impl Region {
    fn around(at: [i64; 3], radius: i64) -> Self {
        let cell = [at[0], at[2]].map(|v| v.div_euclid(MOTION_SCALE));
        Self {
            min: cell.map(|v| v - radius),
            max: cell.map(|v| v + radius + 1),
        }
    }

    fn join(self, b: Self) -> Self {
        Self {
            min: [0, 1].map(|i| self.min[i].min(b.min[i])),
            max: [0, 1].map(|i| self.max[i].max(b.max[i])),
        }
    }

    fn overlaps(self, b: Self) -> bool {
        (0..2).all(|i| self.min[i] <= b.max[i] && b.min[i] <= self.max[i])
    }

    pub(super) fn clipped(self, side: i64) -> Self {
        Self {
            min: self.min.map(|v| v.clamp(0, side - 1)),
            max: self.max.map(|v| v.clamp(1, side)),
        }
    }
}

fn radius(h: &Hunk, c: &HunkContent) -> i64 {
    let span = (0..3)
        .map(|k| {
            let pivot = i128::from(h.pivot[k]);
            let size = i128::from(c.size[k]) * i128::from(MOTION_SCALE);
            pivot.abs().max((size - pivot).abs())
        })
        .sum::<i128>();
    2 + (span / i128::from(MOTION_SCALE)) as i64
}

pub(super) struct Island {
    bounds: Region,
    moving: BTreeMap<HunkId, i64>,
}

impl Island {
    fn linked(&self, b: &Self, joints: &[Joint]) -> bool {
        joints.iter().any(|j| match (j.a, j.b) {
            (Anchor::Hunk(i, _), Anchor::Hunk(k, _)) => {
                (self.moving.contains_key(&i) && b.moving.contains_key(&k))
                    || (self.moving.contains_key(&k) && b.moving.contains_key(&i))
            },
            _ => false,
        })
    }

    fn includes(&self, h: &Hunk, c: &HunkContent, joints: &[Joint]) -> bool {
        match h.rest {
            Rest::Moving => self.moving.contains_key(&h.id),
            Rest::Held { .. } => false,
            Rest::Resting { .. } => {
                self.bounds
                    .overlaps(Region::around(h.placement.at, radius(h, c)))
                    || joints.iter().any(|j| {
                        j.touches(h.id)
                            && [j.a, j.b].iter().any(
                                |a| matches!(a,Anchor::Hunk(id,_) if self.moving.contains_key(id)),
                            )
                    })
            },
        }
    }

    fn solve(
        &self,
        sim: &Simulation,
        site: Id,
        hunks: &[(Hunk, HunkContent)],
        joints: &[Joint],
        steps: u32,
    ) -> Result<Option<(Vec<Moved>, u32)>, String> {
        let mut world = ground(sim, site, self.bounds)?;
        let mut present = BTreeSet::new();
        for (hunk, content) in hunks.iter().filter(|(h, c)| self.includes(h, c, joints)) {
            world
                .set_hunk(hunk, content, weighed(sim, site, hunk, content)?, None)
                .map_err(|e| e.to_string())?;
            present.insert(hunk.id);
        }
        for p in sim
            .pushes(site)
            .filter(|p| self.moving.contains_key(&p.hunk))
        {
            world
                .push(p.hunk, impulse(sim, p))
                .map_err(|e| e.to_string())?;
        }
        let held = |a| match a {
            Anchor::Hunk(id, _) => present.contains(&id),
            Anchor::Ground(_) => true,
        };
        let connected: Vec<_> = joints
            .iter()
            .copied()
            .filter(|j| held(j.a) && held(j.b))
            .collect();
        world.set_joints(&connected).map_err(|e| e.to_string())?;
        let mut taken = 0;
        let mut positions = world.moved();
        while taken < steps {
            world
                .step(1.0 / HUNK_STEPS_PER_SECOND as f32)
                .map_err(|e| e.to_string())?;
            taken += 1;
            positions = world.moved();
            if positions.len() != self.moving.len() {
                return Err("a moving piece lost its pose".into());
            }
            if positions.iter().any(|(id, _, pose, _)| {
                let reach = Region::around(pose.at, self.moving[id]);
                self.bounds.join(reach) != self.bounds
            }) {
                return Ok(None);
            }
            if positions.iter().all(|m| m.3) {
                break;
            }
        }
        Ok(Some((
            positions
                .into_iter()
                .map(|(id, revision, placement, asleep)| Moved {
                    id,
                    revision,
                    placement,
                    asleep,
                })
                .collect(),
            taken,
        )))
    }
}

fn islands(hunks: &[(Hunk, HunkContent)], joints: &[Joint], margin: i64) -> Vec<Island> {
    let mut groups: Vec<Island> = Vec::new();
    for (h, c) in hunks.iter().filter(|(h, _)| h.rest == Rest::Moving) {
        let r = radius(h, c);
        let mut island = Island {
            bounds: Region::around(h.placement.at, r + margin),
            moving: BTreeMap::from([(h.id, r)]),
        };
        while let Some(i) = groups
            .iter()
            .position(|b| island.bounds.overlaps(b.bounds) || island.linked(b, joints))
        {
            let mut other = groups.swap_remove(i);
            island.bounds = island.bounds.join(other.bounds);
            island.moving.append(&mut other.moving);
        }
        groups.push(island);
    }
    groups
}

pub(super) fn solve(sim: &Simulation, site: Id, steps: u32) -> Result<(Vec<Moved>, u32), String> {
    let (hunks, joints) = sim.site_hunks(site)?;
    let mut margin = DEPTH;
    'expand: loop {
        let mut moved = Vec::new();
        let mut taken = 0;
        for island in islands(&hunks, &joints, margin) {
            let Some((poses, n)) = island.solve(sim, site, &hunks, &joints, steps)? else {
                margin = margin
                    .checked_mul(2)
                    .ok_or("motion exceeds the native chart")?;
                continue 'expand;
            };
            moved.extend(poses);
            taken = taken.max(n);
        }
        moved.sort_unstable_by_key(|m| m.id);
        return Ok((moved, taken));
    }
}

pub(super) fn peer_bounds(sim: &Simulation, site: Id) -> Result<Region, String> {
    let (hunks, _) = sim.site_hunks(site)?;
    Ok(hunks
        .iter()
        .map(|(h, c)| Region::around(h.placement.at, radius(h, c) + DEPTH))
        .reduce(Region::join)
        .unwrap_or_else(|| Region::around([0; 3], DEPTH)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_corner_uses_nearby_ground_in_native_coordinates() {
        let side = 1_i64 << 30;
        let at = [(side - 2) * MOTION_SCALE, 0, 3 * MOTION_SCALE];
        let window = Region::around(at, 20).clipped(side);
        assert_eq!(window.min, [side - 22, 0]);
        assert_eq!(window.max, [side, 24]);
        assert!(!window.overlaps(Region::around([0; 3], 20)));
    }
}
