use super::{Hit, Shown};
use isometer::SlabCamera;

const NEAREST: f32 = 6.;
const FARTHEST: f32 = 90.;
const DEPTH: f32 = 420.;
const FOLLOW_REACH: f32 = 1.4;
const FOLLOW_RISE: f32 = 0.45;
const FOLLOW_FOV: f32 = 0.7;
const FOLLOW_SIGHT: f32 = 110.;
const FOLLOW_CLEAR: f32 = 20.;
const NEAREST_EYE: f32 = 2.5;
const OWN_EYES: f32 = 2.5;
const AHEAD: f32 = 10.;
const PAST_EDGE: i64 = 8;
const ARRIVE: i64 = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    pub centre: [f32; 3],
    pub half: f32,
    pub quarter: u8,
    pub feet: f32,
    pub reach: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self { centre: [0.; 3], half: 28., quarter: 0, feet: 1., reach: 64. }
    }
}

impl Camera {
    pub fn fit(&mut self, feet: f32, reach: f32) {
        if feet > 0. && feet != self.feet {
            self.half *= feet / self.feet;
            self.feet = feet;
        }
        self.reach = reach;
    }

    fn forward(self) -> [f32; 3] {
        let flat = 0.375f32.sqrt();
        let (x, z) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][usize::from(self.quarter % 4)];
        [flat * x, -0.5, flat * z]
    }

    pub fn slab(self, aspect: f32) -> Option<SlabCamera> {
        SlabCamera::new(self.centre, self.forward(), self.half, aspect, DEPTH * self.feet)
    }

    pub fn heading(self) -> [i64; 2] {
        [[0, -1], [1, 0], [0, 1], [-1, 0]][usize::from(self.quarter % 4)]
    }

    pub fn distance(self, shown: &Shown, target: [f32; 3]) -> f32 {
        let [x, z] = self.heading().map(|v| v as f32);
        let long = FOLLOW_RISE.hypot(1.);
        let along = [-x / long, FOLLOW_RISE / long, -z / long];
        shown.open_distance(target, along, self.half * FOLLOW_REACH * long) / long
    }

    pub fn third_person(
        self,
        target: [f32; 3],
        distance: f32,
        aspect: f32,
    ) -> Option<SlabCamera> {
        let [x, z] = self.heading().map(|v| v as f32);
        let ahead = AHEAD * self.feet;
        let (target, rise, near) = if self.through_eyes(distance) {
            ([target[0] + x * ahead, target[1], target[2] + z * ahead], OWN_EYES * self.feet, 0.1)
        } else {
            (target, distance * FOLLOW_RISE, 1.)
        };
        let distance = self.back(distance);
        SlabCamera::over_the_shoulder(
            target,
            [x, 0., z],
            distance,
            rise,
            FOLLOW_FOV,
            aspect,
            near,
            distance + FOLLOW_SIGHT * self.feet,
        )
    }

    pub fn through_eyes(self, distance: f32) -> bool {
        distance < NEAREST_EYE * self.feet
    }

    fn back(self, distance: f32) -> f32 {
        if self.through_eyes(distance) { AHEAD * self.feet } else { distance }
    }

    pub fn haze(self, distance: f32) -> f32 {
        let distance = self.back(distance);
        (distance + FOLLOW_CLEAR * self.feet) / (distance + FOLLOW_SIGHT * self.feet)
    }

    pub fn look_at(&mut self, shown: &Shown, column: [i64; 2]) {
        let top = shown.top(column[0], column[1]).unwrap_or(shown.map.datum);
        let top = shown.lid.map_or(top, |lid| top.min(lid - 1));
        self.centre = shown
            .local([column[0], top + 1, column[1]])
            .map(|v| v as f32 + 0.5);
    }

    pub fn column(&self, shown: &Shown) -> [i64; 2] {
        let at = shown.world(self.centre.map(|v| v.floor() as i32));
        [at[0], at[2]]
    }

    pub fn slide(&mut self, [right, away]: [f32; 2]) {
        let [x, _, z] = self.forward();
        let length = (x * x + z * z).sqrt();
        let (x, z) = (x / length, z / length);
        let reach = self.reach + self.half;
        self.centre[0] = (self.centre[0] - z * right + x * away).clamp(-reach, reach);
        self.centre[2] = (self.centre[2] + x * right + z * away).clamp(-reach, reach);
    }

    pub fn pan(&mut self, (dx, dy): (f32, f32), height: f32) {
        let scale = 2. * self.half / height;
        self.slide([-dx * scale, 2. * dy * scale]);
    }

    pub fn zoom(&mut self, steps: f32) {
        self.half = (self.half * 1.15f32.powf(steps)).clamp(NEAREST * self.feet, FARTHEST * self.feet);
    }

    pub fn turn(&mut self, quarters: i8) {
        self.quarter = (self.quarter as i8 + quarters).rem_euclid(4) as u8;
    }
}

pub(crate) fn crossing(
    [x, z]: [i64; 2],
    side: i64,
    neighbours: [Option<u64>; 4],
    feet: i64,
) -> Option<(u64, [i64; 2])> {
    let (near, far) = (ARRIVE * feet, side - ARRIVE * feet);
    let past = PAST_EDGE * feet;
    let held = |v: i64| v.clamp(0, side - 1);
    let (over, at) = if z < -past {
        (0, [held(x), far])
    } else if x >= side + past {
        (1, [near, held(z)])
    } else if z >= side + past {
        (2, [held(x), near])
    } else if x < -past {
        (3, [far, held(z)])
    } else {
        return None;
    };
    Some((neighbours[over]?, at))
}

pub(crate) fn strike(shown: &Shown, from: [f32; 3], along: [f32; 3]) -> Option<Hit> {
    strike_with_sightline(shown, from, along, None, along)
}

pub(crate) fn strike_with_sightline(
    shown: &Shown,
    from: [f32; 3],
    along: [f32; 3],
    sightline: Option<isometer::SightlineCut>,
    forward: [f32; 3],
) -> Option<Hit> {
    let low = [
        (shown.map.min[0] - shown.origin[0]) as f32,
        0.,
        (shown.map.min[1] - shown.origin[2]) as f32,
    ];
    let high = [
        (shown.map.max[0] - shown.origin[0]) as f32,
        (shown.map.ceiling - shown.origin[1]) as f32,
        (shown.map.max[1] - shown.origin[2]) as f32,
    ];
    let (mut near, mut far, mut entered) = (0f32, f32::INFINITY, 1usize);
    for k in 0..3 {
        if along[k].abs() < 1e-6 {
            if from[k] < low[k] || from[k] >= high[k] {
                return None;
            }
            continue;
        }
        let a = (low[k] - from[k]) / along[k];
        let b = (high[k] - from[k]) / along[k];
        if a.min(b) > near {
            near = a.min(b);
            entered = k;
        }
        far = far.min(a.max(b));
    }
    if near >= far {
        return None;
    }
    let start = [0, 1, 2].map(|k| from[k] + along[k] * (near + 1e-4));
    let mut cell = [0, 1, 2].map(|k| start[k].clamp(low[k], high[k] - 1e-3).floor() as i32);
    let step = along.map(|v| if v < 0. { -1 } else { 1 });
    let mut next = [0, 1, 2].map(|k| {
        if along[k].abs() < 1e-6 {
            return f32::INFINITY;
        }
        let edge = cell[k] as f32 + if step[k] > 0 { 1. } else { 0. };
        near + (edge - start[k]) / along[k]
    });
    let delta = along.map(|v| if v.abs() < 1e-6 { f32::INFINITY } else { 1. / v.abs() });
    loop {
        let clipped = sightline.is_some_and(|cut| cut.clips_voxel(cell, forward));
        if !clipped && shown.ground.material(cell).is_some_and(|material| material != 0) {
            let mut normal = [0; 3];
            normal[entered] = -i64::from(step[entered]);
            return Some(Hit { at: shown.world(cell), normal });
        }
        entered = (0..3).min_by(|a, b| next[*a].total_cmp(&next[*b]))?;
        if next[entered] >= far {
            return None;
        }
        cell[entered] += step[entered];
        next[entered] += delta[entered];
    }
}
