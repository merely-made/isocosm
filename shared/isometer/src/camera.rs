pub use isometer_lens::SightlineCut;
use isometer_lens::{SlabWall, TraceCamera};
use isometer_render::ClipSlab;

mod projection;
mod projected_size;
pub use projected_size::projected_size;
pub use projection::{Frustum, Projection};
mod views;
pub use views::{PerspectivePolicy, REFERENCE_BODY_HEIGHT, View};

const UP: [f32; 3] = [0.0, 1.0, 0.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cutaway {
    Bounds { min: [f32; 3], max: [f32; 3] },
    Plane { normal: [f32; 3], distance: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlabCamera {
    pub centre: [f32; 3],
    pub forward: [f32; 3],
    pub half_height: f32,
    pub aspect: f32,
    pub depth: f32,
    pub cutaway: Option<Cutaway>,
    pub sightline: Option<SightlineCut>,
    pub projection: Projection,
}

impl SlabCamera {
    pub fn new(
        centre: [f32; 3],
        forward: [f32; 3],
        half_height: f32,
        aspect: f32,
        depth: f32,
    ) -> Option<Self> {
        let camera = Self {
            centre,
            forward,
            half_height,
            aspect,
            depth,
            cutaway: None,
            sightline: None,
            projection: Projection::Slab,
        };
        camera.framable().then_some(camera)
    }

    pub fn with_sightline(self, sightline: Option<SightlineCut>) -> Self {
        Self { sightline, ..self }
    }

    pub fn dimetric_2_1(
        centre: [f32; 3],
        half_height: f32,
        aspect: f32,
        depth: f32,
    ) -> Option<Self> {
        let flat = -(0.375f32).sqrt();
        Self::new(centre, [flat, -0.5, flat], half_height, aspect, depth)
    }

    pub fn with_cutaway(self, cutaway: Option<Cutaway>) -> Self {
        Self { cutaway, ..self }
    }

    fn framable(self) -> bool {
        self.centre.iter().all(|v| v.is_finite())
            && self.forward.iter().all(|v| v.is_finite())
            && [self.half_height, self.aspect, self.depth]
                .iter()
                .all(|v| v.is_finite() && *v > 0.0)
            && normalize(cross(self.forward, UP)).is_some()
            && self.perspective_framable()
    }

    pub fn basis(self) -> [[f32; 3]; 3] {
        let forward = normalize(self.forward).unwrap_or([0.0, 0.0, -1.0]);
        let right = normalize(cross(forward, UP)).unwrap_or([1.0, 0.0, 0.0]);
        let up = normalize(cross(right, forward)).unwrap_or(UP);
        [right, up, forward]
    }

    pub fn reach(self) -> f32 {
        if let Some(frustum) = self.frustum() {
            return frustum.far;
        }
        SlabWall::new(self.forward, UP, self.half_height, self.aspect, self.depth)
            .map_or(self.depth * 0.5, |wall| wall.reach)
    }

    pub fn trace(self) -> Option<TraceCamera> {
        if !self.framable() {
            return None;
        }
        if let Some(frustum) = self.frustum() {
            return self.perspective_trace(frustum);
        }
        TraceCamera::orthographic_slab(
            self.centre,
            self.basis()[2],
            UP,
            self.half_height,
            self.aspect,
            self.depth,
        )
    }

    pub fn window(self) -> SlabWindow {
        if let Some(frustum) = self.frustum() {
            return self.perspective_window(frustum);
        }
        SlabWindow {
            centre: self.centre,
            axes: self.basis(),
            half: [
                self.half_height * self.aspect,
                self.half_height,
                self.reach(),
            ],
            frustum: None,
        }
    }

    pub fn clip_from_world(self) -> [[f32; 4]; 4] {
        if let Some(frustum) = self.frustum() {
            return self.perspective_clip_from_world(frustum);
        }
        let [right, up, forward] = self.basis();
        let x = right.map(|v| v / (self.half_height * self.aspect));
        let y = up.map(|v| v / self.half_height);
        let z = forward.map(|v| v / (2.0 * (self.reach() + 1.0)));
        [
            [x[0], y[0], z[0], 0.0],
            [x[1], y[1], z[1], 0.0],
            [x[2], y[2], z[2], 0.0],
            [
                -dot(x, self.centre),
                -dot(y, self.centre),
                0.5 - dot(z, self.centre),
                1.0,
            ],
        ]
    }

    pub fn clip(self) -> ClipSlab {
        if let Some(frustum) = self.frustum() {
            return self.perspective_clip(frustum);
        }
        let normal = standing_normal(self.forward);
        let middle = dot(normal, self.centre);
        let slab = ClipSlab {
            normal,
            min: middle - self.depth * 0.5,
            max: middle + self.depth * 0.5,
            bounds: None,
        };
        cut(slab, self.cutaway, self.depth)
    }

    pub fn ndc_of(self, point: [f32; 3]) -> Option<[f32; 2]> {
        if !self.framable() || !point.iter().all(|v| v.is_finite()) {
            return None;
        }
        let matrix = self.clip_from_world();
        let [x, y, w] = clip_xyw(matrix, point);
        if self.frustum().is_some_and(|f| w < f.near) {
            return None;
        }
        let clip = [x / w, y / w];
        clip.iter().all(|v| v.is_finite()).then_some(clip)
    }

    pub fn pixel_of(self, point: [f32; 3], size: [u32; 2]) -> Option<[u32; 2]> {
        if size[0] == 0 || size[1] == 0 {
            return None;
        }
        let ndc = self.ndc_of(point)?;
        let x = ((ndc[0] + 1.0) * size[0] as f32 * 0.5 - 0.5).round();
        let y = ((1.0 - ndc[1]) * size[1] as f32 * 0.5 - 0.5).round();
        (x >= 0.0 && y >= 0.0 && x < size[0] as f32 && y < size[1] as f32)
            .then_some([x as u32, y as u32])
    }

    pub fn vertical_half(self) -> f32 {
        if let Some(frustum) = self.frustum() {
            return self.perspective_vertical_half(frustum);
        }
        let [right, up, forward] = self.basis();
        right[1].abs() * self.half_height * self.aspect
            + up[1].abs() * self.half_height
            + forward[1].abs() * self.reach()
    }
}

fn clip_xyw(matrix: [[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [0, 1, 3].map(|row| {
        (0..3)
            .map(|axis| matrix[axis][row] * point[axis])
            .sum::<f32>()
            + matrix[3][row]
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlabWindow {
    pub centre: [f32; 3],
    pub axes: [[f32; 3]; 3],
    pub half: [f32; 3],
    pub frustum: Option<Frustum>,
}

impl SlabWindow {
    pub fn holds(&self, at: [f32; 3]) -> bool {
        if let Some(frustum) = &self.frustum {
            return frustum.holds(&self.axes, at);
        }
        let offset = [0, 1, 2].map(|i| at[i] - self.centre[i]);
        (0..3).all(|axis| dot(offset, self.axes[axis]).abs() <= self.half[axis])
    }
}

fn cut(slab: ClipSlab, cutaway: Option<Cutaway>, depth: f32) -> ClipSlab {
    match cutaway {
        None => slab,
        Some(Cutaway::Bounds { min, max }) => ClipSlab {
            bounds: Some((min, max)),
            ..slab
        },
        Some(Cutaway::Plane { normal, distance }) => ClipSlab {
            normal: normalize(normal).unwrap_or(slab.normal),
            min: distance,
            max: distance + depth,
            bounds: None,
        },
    }
}

fn standing_normal(forward: [f32; 3]) -> [f32; 3] {
    let length = forward[0].hypot(forward[2]);
    [forward[0] / length, 0.0, forward[2] / length]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn normalize(value: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(value, value).sqrt();
    (length > 1e-6).then(|| [value[0] / length, value[1] / length, value[2] / length])
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod perspective_tests;
