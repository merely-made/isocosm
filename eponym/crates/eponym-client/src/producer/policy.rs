use std::num::NonZeroU64;

use isometer::hybrid::{HybridPolicy, HybridSettings};
use isometer::{SceneHost, SlabCamera, SubjectKey};

pub const BODY_MATERIAL: u8 = 245;

pub const BODY_SCALE: f32 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyQuality {
    #[default]
    Live,
    Hybrid,
}

impl BodyQuality {
    pub fn toggled(self) -> Self {
        match self {
            Self::Live => Self::Hybrid,
            Self::Hybrid => Self::Live,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Hybrid => "hybrid",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BodyPresentation {
    pub quality: BodyQuality,
    pub examined: Option<SubjectKey>,
}

impl BodyPresentation {
    pub fn sign(self, inputs: &mut Vec<u64>) {
        let hybrid = self.quality == BodyQuality::Hybrid;
        inputs.push(u64::from(hybrid));
        if hybrid {
            inputs.extend(self.examined.map(|subject| subject.0));
        }
    }
}

impl SceneHost for BodyPresentation {
    fn hybrid_settings(&self) -> Option<HybridSettings> {
        if self.quality != BodyQuality::Hybrid {
            return None;
        }
        let policy = HybridPolicy::new(
            [[12.0, 16.0], [22.0, 28.0], [36.0, 48.0]],
            [12, 4, 2].map(|frames| NonZeroU64::new(frames).unwrap()),
        )
        .expect("Eponym hybrid bands and periods are ordered");
        Some(HybridSettings::new(policy, 32, 8 * 1024 * 1024, 8))
    }

    fn hybrid_examined(&self, subject: SubjectKey) -> bool {
        self.examined == Some(subject)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPolicy {
    pub forward: [f32; 3],
    pub half_height: f32,
    pub depth: f32,
    pub pan: [f32; 3],
}

impl Default for CameraPolicy {
    fn default() -> Self {
        Self {
            forward: [0.70, -0.28, 0.70],
            half_height: 10.0,
            depth: 48.0,
            pan: [0.0; 3],
        }
    }
}

impl CameraPolicy {
    pub fn camera(self, centre: [f32; 3], aspect: f32) -> Option<SlabCamera> {
        let centre = [0, 1, 2].map(|i| centre[i] + self.pan[i]);
        SlabCamera::new(
            centre,
            normalize(self.forward)?,
            self.half_height,
            aspect,
            self.depth,
        )
    }
}

pub use isometer::{PerspectivePolicy, View};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub played: [f32; 3],
    pub other: [f32; 3],
    pub material: u8,
    pub scale: f32,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            played: [1.0, 0.42, 0.12],
            other: [0.20, 0.62, 1.0],
            material: BODY_MATERIAL,
            scale: BODY_SCALE,
        }
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn normalize(v: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(v, v).sqrt();
    (length.is_finite() && length > 0.0).then(|| v.map(|c| c / length))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> SlabCamera {
        CameraPolicy::default()
            .camera([12.0, 30.0, -4.0], 16.0 / 9.0)
            .unwrap()
    }

    #[cfg(feature = "r1-proof")]
    #[test]
    fn every_view_frames_ground_the_residency_budget_holds() {
        let policy = CameraPolicy::default();
        let heading = [policy.forward[0], 0.0, policy.forward[2]];
        let eye = [12.0, 30.0, -4.0];
        for aspect in [16.0 / 9.0, 1240.0 / 820.0, 1.0] {
            let overview = policy.camera(eye, aspect).unwrap();
            let views = [View::FirstPerson, View::OverTheShoulder]
                .map(|view| PerspectivePolicy::default().camera(view, eye, heading, aspect).unwrap());
            for camera in [overview].into_iter().chain(views) {
                let range = crate::residency::camera_visible_range(camera);
                eprintln!("{:?} aspect {aspect}: range {range}", camera.projection);
                assert!(range <= crate::residency::PAGE_RANGES[0], "{:?}: {range}", camera.projection);
            }
        }
    }

    #[test]
    fn the_projection_matrix_and_the_ndc_query_agree() {
        let camera = camera();
        let matrix = camera.clip_from_world();
        for point in [[12.0, 30.0, -4.0], [3.0, 26.5, 7.25], [20.0, 33.0, -11.0]] {
            let clip = [0, 1].map(|row| {
                matrix[3][row] + (0..3).map(|col| matrix[col][row] * point[col]).sum::<f32>()
            });
            let ndc = camera.ndc_of(point).unwrap();
            assert!((clip[0] - ndc[0]).abs() < 1e-5, "{clip:?} vs {ndc:?}");
            assert!((clip[1] - ndc[1]).abs() < 1e-5, "{clip:?} vs {ndc:?}");
        }
    }

    #[test]
    fn traced_rays_start_and_end_on_the_raster_depth_interval() {
        let camera = camera();
        let trace = camera.trace().unwrap();
        let matrix = camera.clip_from_world();
        let clip = camera.clip();
        for ndc in [[0.0, 0.0], [-0.8, 0.6], [0.75, -0.75]] {
            let (origin, direction) = trace.ray_at(ndc).unwrap();
            let end = [0, 1, 2].map(|i| origin[i] + direction[i] * trace.far());
            assert!(
                (dot(clip.normal, origin) - clip.min).abs() < 1e-3,
                "near wall"
            );
            assert!((dot(clip.normal, end) - clip.max).abs() < 1e-3, "far wall");
            for point in [origin, end] {
                let depth = matrix[3][2] + (0..3).map(|i| matrix[i][2] * point[i]).sum::<f32>();
                assert!((0.0..=1.0).contains(&depth), "slab must fit raster depth");
            }
        }
    }
}
