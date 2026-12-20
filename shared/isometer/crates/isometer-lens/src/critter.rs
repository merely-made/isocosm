#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub at: [f32; 3],
    pub radius: f32,
}

#[derive(Clone, Debug)]
pub struct Chain {
    pub segments: Vec<Segment>,
    spacing: f32,
    previous_head: [f32; 3],
}

impl Chain {
    pub fn tapered(length: usize, scale: f32) -> Self {
        let radii = |i: usize| -> f32 {
            let t = i as f32 / (length.max(2) - 1) as f32;
            let profile =
                0.85 + 0.35 * (1.0 - t) * (t * 6.0).min(1.0) - 0.55 * (t - 0.55).max(0.0) / 0.45;
            scale * profile.max(0.25)
        };
        let segments = (0..length)
            .map(|i| Segment {
                at: [0.0, 0.0, i as f32 * scale * 2.0],
                radius: radii(i),
            })
            .collect();
        Self {
            segments,
            spacing: scale * 2.0,
            previous_head: [0.0, 0.0, 0.0],
        }
    }

    pub fn step(&mut self, target: [f32; 3], ground: impl Fn(f32, f32) -> f32) {
        self.previous_head = self.segments[0].at;
        self.segments[0].at = target;

        let speed = distance(target, self.previous_head);

        for i in 1..self.segments.len() {
            let ahead = self.segments[i - 1].at;
            let here = self.segments[i].at;
            let d = distance(here, ahead);
            let mut toward = if d > 1e-5 {
                [
                    (here[0] - ahead[0]) / d,
                    (here[1] - ahead[1]) / d,
                    (here[2] - ahead[2]) / d,
                ]
            } else {
                [0.0, 0.0, 1.0]
            };

            if i >= 2 {
                let ahead2 = self.segments[i - 2].at;
                let lead = distance(ahead, ahead2);
                if lead > 1e-5 {
                    let straighten = 0.18;
                    for axis in 0..3 {
                        toward[axis] = toward[axis] * (1.0 - straighten)
                            + (ahead[axis] - ahead2[axis]) / lead * straighten;
                    }
                    let n = (toward[0] * toward[0] + toward[1] * toward[1] + toward[2] * toward[2])
                        .sqrt()
                        .max(1e-5);
                    for axis in &mut toward {
                        *axis /= n;
                    }
                }
            }
            let mut at = [
                ahead[0] + toward[0] * self.spacing,
                ahead[1] + toward[1] * self.spacing,
                ahead[2] + toward[2] * self.spacing,
            ];

            let phase = i as f32 * 0.9;
            let wave = (phase + self.wave_clock(target)).sin()
                * (speed * 1.4).min(1.0)
                * self.spacing
                * 0.35;
            at[0] += -toward[2] * wave;
            at[2] += toward[0] * wave;

            let floor = ground(at[0], at[2]) + self.segments[i].radius;
            at[1] = at[1].max(floor) * 0.35 + floor * 0.65;

            let stretched = distance(at, ahead);
            if stretched > 1e-5 {
                for axis in 0..3 {
                    at[axis] = ahead[axis] + (at[axis] - ahead[axis]) / stretched * self.spacing;
                }
            }

            self.segments[i].at = at;
        }
    }

    pub(crate) fn wave_clock(&self, head: [f32; 3]) -> f32 {
        (head[0] + head[2]) * 0.55
    }

    pub fn bounds(&self) -> ([f32; 3], f32) {
        let mut centre = [0.0f32; 3];
        for segment in &self.segments {
            for (axis, value) in centre.iter_mut().enumerate() {
                *value += segment.at[axis];
            }
        }
        let n = self.segments.len() as f32;
        for axis in &mut centre {
            *axis /= n;
        }
        let radius = self
            .segments
            .iter()
            .map(|s| distance(s.at, centre) + s.radius)
            .fold(0.0, f32::max);
        (centre, radius + 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Capsule {
    pub a: [f32; 3],
    pub ra: f32,
    pub b: [f32; 3],
    pub rb: f32,
}

#[derive(Clone, Debug)]
pub struct Body {
    pub chain: Chain,
    legs: Vec<(usize, f32)>,
}

impl Body {
    pub fn caterpillar(length: usize, scale: f32) -> Self {
        let legs = [2usize, 4, 6]
            .iter()
            .flat_map(|&spine| [(spine, -1.0), (spine, 1.0)])
            .filter(|(spine, _)| *spine + 1 < length)
            .collect();
        Self {
            chain: Chain::tapered(length, scale),
            legs,
        }
    }

    pub fn step(&mut self, target: [f32; 3], ground: impl Fn(f32, f32) -> f32) {
        self.chain.step(target, ground);
    }

    pub fn capsules(&self, ground: impl Fn(f32, f32) -> f32) -> Vec<Capsule> {
        let mut out = Vec::with_capacity(self.chain.segments.len() + self.legs.len() * 2);
        for pair in self.chain.segments.windows(2) {
            out.push(Capsule {
                a: pair[0].at,
                ra: pair[0].radius,
                b: pair[1].at,
                rb: pair[1].radius,
            });
        }

        let clock = self.chain.wave_clock(self.chain.segments[0].at) * 2.2;
        for (index, &(spine, side)) in self.legs.iter().enumerate() {
            let hip = self.chain.segments[spine];
            let next = self.chain.segments[spine + 1];
            let along = [next.at[0] - hip.at[0], next.at[2] - hip.at[2]];
            let len = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1e-5);
            let heading = [along[0] / len, along[1] / len];
            let out_dir = [-heading[1] * side, heading[0] * side];

            let phase = clock + index as f32 * 0.9;
            let cycle = phase.sin();
            let swing = phase.cos().max(0.0);

            let stance = hip.radius * 2.6;
            let stride = self.chain.spacing * 0.55;
            let foot_x = hip.at[0] + out_dir[0] * stance + heading[0] * cycle * stride;
            let foot_z = hip.at[2] + out_dir[1] * stance + heading[1] * cycle * stride;
            let foot = [
                foot_x,
                ground(foot_x, foot_z) + 0.25 + swing * hip.radius * 0.9,
                foot_z,
            ];

            let knee = [
                (hip.at[0] + foot[0]) * 0.5 + out_dir[0] * hip.radius * 0.8,
                (hip.at[1] + foot[1]) * 0.5 + hip.radius * 0.5,
                (hip.at[2] + foot[2]) * 0.5 + out_dir[1] * hip.radius * 0.8,
            ];

            let thigh = hip.radius * 0.3;
            out.push(Capsule {
                a: hip.at,
                ra: thigh,
                b: knee,
                rb: thigh * 0.8,
            });
            out.push(Capsule {
                a: knee,
                ra: thigh * 0.8,
                b: foot,
                rb: thigh * 0.6,
            });
        }
        out
    }

    pub fn eyes(&self) -> [[f32; 4]; 2] {
        let head = self.chain.segments[0];
        let neck = self.chain.segments[1];
        let along = [head.at[0] - neck.at[0], head.at[2] - neck.at[2]];
        let len = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1e-5);
        let heading = [along[0] / len, along[1] / len];
        let side = [-heading[1], heading[0]];
        let r = head.radius;
        let eye = |s: f32| -> [f32; 4] {
            [
                head.at[0] + heading[0] * r * 0.6 + side[0] * s * r * 0.55,
                head.at[1] + r * 0.45,
                head.at[2] + heading[1] * r * 0.6 + side[1] * s * r * 0.55,
                r * 0.28,
            ]
        };
        [eye(-1.0), eye(1.0)]
    }
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

pub fn wander(seed: u64, origin: [f32; 2], step: usize) -> [f32; 2] {
    let t = step as f32 * 0.55;
    let drift = (seed % 977) as f32 * 0.01;
    [
        origin[0] + t * 2.4 + (t * 0.13 + drift).sin() * 10.0,
        origin[1] + t * 1.7 + (t * 0.09 + drift).cos() * 13.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(_: f32, _: f32) -> f32 {
        0.0
    }

    fn walked(steps: usize) -> Chain {
        let mut chain = Chain::tapered(8, 1.5);
        for step in 0..steps {
            let [x, z] = wander(7, [0.0, 0.0], step);
            chain.step([x, flat(x, z) + 1.5, z], flat);
        }
        chain
    }

    #[test]
    fn the_body_keeps_its_spacing() {
        let chain = walked(60);
        for pair in chain.segments.windows(2) {
            let d = distance(pair[0].at, pair[1].at);
            assert!(
                (d - chain.spacing).abs() < chain.spacing * 0.45,
                "a segment strayed: {d} vs {}",
                chain.spacing
            );
        }
    }

    #[test]
    fn the_body_tapers_head_to_tail() {
        let chain = Chain::tapered(8, 1.5);
        let first = chain.segments[1].radius;
        let last = chain.segments[7].radius;
        assert!(first > last, "the tail is thinner than the shoulders");
    }

    #[test]
    fn a_moving_body_undulates_and_a_still_one_settles() {
        let mut moving = walked(40);
        let lateral_spread = |chain: &Chain| -> f32 {
            let head = chain.segments[0].at;
            let tail = chain.segments.last().unwrap().at;
            let axis = [tail[0] - head[0], tail[2] - head[2]];
            let len = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt().max(1e-5);
            chain
                .segments
                .iter()
                .map(|s| {
                    let rel = [s.at[0] - head[0], s.at[2] - head[2]];
                    ((rel[0] * axis[1] - rel[1] * axis[0]) / len).abs()
                })
                .fold(0.0, f32::max)
        };
        let wriggle = lateral_spread(&moving);

        let head = moving.segments[0].at;
        for _ in 0..90 {
            moving.step(head, flat);
        }
        let settled = lateral_spread(&moving);
        assert!(
            wriggle > settled * 1.5,
            "moving wriggle {wriggle} did not exceed settled {settled}"
        );
    }

    #[test]
    fn the_walk_is_deterministic() {
        let a = walked(50);
        let b = walked(50);
        assert_eq!(a.segments, b.segments);
    }

    #[test]
    fn the_body_drapes_over_ground() {
        let mut chain = Chain::tapered(8, 1.5);
        let bumpy = |x: f32, z: f32| (x * 0.3).sin() * 4.0 + (z * 0.2).cos() * 3.0;
        for step in 0..60 {
            let [x, z] = wander(3, [0.0, 0.0], step);
            chain.step([x, bumpy(x, z) + 1.5, z], bumpy);
        }
        for segment in &chain.segments[1..] {
            let floor = bumpy(segment.at[0], segment.at[2]);
            assert!(
                segment.at[1] > floor - segment.radius,
                "a segment tunnelled below ground"
            );
        }
    }
}
