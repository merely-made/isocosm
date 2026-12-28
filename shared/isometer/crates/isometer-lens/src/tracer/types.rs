use bytemuck::{Pod, Zeroable};
use modulus::BrickMap;

use super::{LeasedAtlas, LightBlock, LightError};
use crate::{CritterPose, Flight, Grade, TerrainAppearance, TerrainPalette};

const PERSPECTIVE: u32 = 0;
const ORTHOGRAPHIC: u32 = 1;
const LEGACY_ASPECT: f32 = 16.0 / 9.0;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub struct TraceCamera {
    origin: [f32; 3],
    projection: u32,
    forward: [f32; 3],
    far: f32,
    right: [f32; 3],
    _right_pad: f32,
    up: [f32; 3],
    _up_pad: f32,
    wall: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlabWall {
    pub seed: [f32; 3],
    pub far: f32,
    pub reach: f32,
}

impl SlabWall {
    pub fn new(
        forward: [f32; 3],
        vertical: [f32; 3],
        half_height: f32,
        aspect: f32,
        depth: f32,
    ) -> Option<Self> {
        let forward = normalize(forward)?;
        let vertical = normalize(vertical)?;
        let lean = dot(forward, vertical);
        if lean == 0.0 {
            return Some(Self {
                seed: [0.0; 3],
                far: depth,
                reach: depth * 0.5,
            });
        }
        let normal = normalize(sub(forward, scale(vertical, lean)))?;
        let level = dot(forward, normal);
        if level <= 1e-3 {
            return None;
        }
        let right = normalize(cross(forward, vertical))?;
        let up = normalize(cross(right, forward))?;
        let seed = [
            -dot(scale(right, half_height * aspect), normal) / level,
            -dot(scale(up, half_height), normal) / level,
            depth * 0.5 * (level - 1.0) / level,
        ];
        let far = depth / level;
        let spread = seed[0].abs() + seed[1].abs() + seed[2].abs();
        Some(Self {
            seed,
            far,
            reach: spread + far - depth * 0.5,
        })
    }
}

impl TraceCamera {
    pub fn perspective(
        eye: [f32; 3],
        target: [f32; 3],
        up: [f32; 3],
        vertical_fov: f32,
        aspect: f32,
        far: f32,
    ) -> Option<Self> {
        if !(vertical_fov > 0.0 && vertical_fov < std::f32::consts::PI && aspect > 0.0 && far > 0.0)
        {
            return None;
        }
        let forward = normalize(sub(target, eye))?;
        let right_unit = normalize(cross(forward, up))?;
        let up_unit = normalize(cross(right_unit, forward))?;
        let half_height = (vertical_fov * 0.5).tan();
        Some(Self {
            origin: eye,
            projection: PERSPECTIVE,
            forward,
            far,
            right: scale(right_unit, half_height * aspect),
            _right_pad: 0.0,
            up: scale(up_unit, half_height),
            _up_pad: 0.0,
            wall: [0.0; 4],
        })
    }

    pub fn orthographic_slab(
        centre: [f32; 3],
        forward: [f32; 3],
        up: [f32; 3],
        half_height: f32,
        aspect: f32,
        depth: f32,
    ) -> Option<Self> {
        if !(half_height > 0.0 && aspect > 0.0 && depth > 0.0) {
            return None;
        }
        let forward = normalize(forward)?;
        let right_unit = normalize(cross(forward, up))?;
        let up_unit = normalize(cross(right_unit, forward))?;
        let wall = SlabWall::new(forward, up, half_height, aspect, depth).unwrap_or(SlabWall {
            seed: [0.0; 3],
            far: depth,
            reach: depth * 0.5,
        });
        Some(Self {
            origin: sub(centre, scale(forward, depth * 0.5)),
            projection: ORTHOGRAPHIC,
            forward,
            far: wall.far,
            right: scale(right_unit, half_height * aspect),
            _right_pad: 0.0,
            up: scale(up_unit, half_height),
            _up_pad: 0.0,
            wall: [wall.seed[0], wall.seed[1], wall.seed[2], 0.0],
        })
    }

    #[cfg(test)]
    pub(crate) fn without_front_wall(mut self, depth: f32) -> Self {
        self.wall = [0.0; 4];
        self.far = depth;
        self
    }

    fn from_flight(flight: &Flight) -> Self {
        let forward = [
            flight.yaw.sin() * flight.pitch.cos(),
            flight.pitch.sin(),
            flight.yaw.cos() * flight.pitch.cos(),
        ];
        let target = add(flight.eye, forward);
        let vertical_fov = 2.0 * ((flight.fov * 0.5).tan() / LEGACY_ASPECT).atan();
        Self::perspective(
            flight.eye,
            target,
            [0.0, 1.0, 0.0],
            vertical_fov,
            LEGACY_ASPECT,
            flight.far,
        )
        .expect("Flight carries a valid camera")
    }

    pub fn ray_at(self, ndc: [f32; 2]) -> Option<([f32; 3], [f32; 3])> {
        if !ndc.into_iter().all(f32::is_finite)
            || !self.far.is_finite()
            || self.far <= 0.0
            || !matches!(self.projection, ORTHOGRAPHIC | PERSPECTIVE)
            || (self.projection == ORTHOGRAPHIC
                && (dot(self.forward, self.forward) - 1.0).abs() > 8.0 * f32::EPSILON)
        {
            return None;
        }
        let ray = if self.projection == ORTHOGRAPHIC {
            let advance = self.wall[0] * ndc[0] + self.wall[1] * ndc[1] + self.wall[2];
            (
                add(
                    add(
                        self.origin,
                        add(scale(self.right, ndc[0]), scale(self.up, ndc[1])),
                    ),
                    scale(self.forward, advance),
                ),
                self.forward,
            )
        } else {
            (
                self.origin,
                normalize(add(
                    self.forward,
                    add(scale(self.right, ndc[0]), scale(self.up, ndc[1])),
                ))?,
            )
        };
        (ray.0.into_iter().chain(ray.1).all(f32::is_finite) && dot(ray.1, ray.1) > 1e-12)
            .then_some(ray)
    }

    pub const fn far(self) -> f32 {
        self.far
    }
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(value: [f32; 3], amount: f32) -> [f32; 3] {
    [value[0] * amount, value[1] * amount, value[2] * amount]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(value: [f32; 3]) -> Option<[f32; 3]> {
    let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    (length > 1e-6).then(|| scale(value, 1.0 / length))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BrickRevision(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrickChange<'a> {
    #[default]
    Full,
    Slots(&'a [u32]),
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct SightlineCut {
    /// Subject centre in terrain cell coordinates.
    pub target: [f32; 3],
    /// Cylinder radius in terrain cell units (`<= 0.0` disables the cut).
    pub radius: f32,
}

impl SightlineCut {
    pub fn clips_voxel(self, voxel: [i32; 3], forward: [f32; 3]) -> bool {
        if self.radius <= 0.0 || !self.radius.is_finite() {
            return false;
        }
        let len = dot(forward, forward).sqrt();
        if len <= 1e-6 {
            return false;
        }
        let fwd = scale(forward, 1.0 / len);
        let to_voxel = [0, 1, 2].map(|k| voxel[k] as f32 + 0.5 - self.target[k]);
        let along = dot(to_voxel, fwd);
        if along >= -0.5 {
            return false;
        }
        let perp = sub(to_voxel, scale(fwd, along));
        dot(perp, perp) <= self.radius * self.radius
    }
}

#[derive(Clone, Copy)]
pub struct BrickFrameInput<'a> {
    pub map: &'a BrickMap,
    pub revision: BrickRevision,
    pub change: BrickChange<'a>,
    pub camera: TraceCamera,
    pub grade: &'a Grade,
    pub terrain_appearance: Option<TerrainAppearance>,
    pub terrain_palette: Option<&'a TerrainPalette>,
    pub pose: Option<&'a CritterPose>,
    pub roster: &'a [CritterPose],
    pub leased_atlas: Option<LeasedAtlas<'a>>,
    pub clip_from_world: Option<[[f32; 4]; 4]>,
    pub expected_read_epoch: Option<u64>,
    pub light: Option<&'a LightBlock>,
    pub sightline: Option<SightlineCut>,
}

impl<'a> BrickFrameInput<'a> {
    pub fn new(
        map: &'a BrickMap,
        revision: BrickRevision,
        flight: &'a Flight,
        grade: &'a Grade,
    ) -> Self {
        Self::for_camera(map, revision, TraceCamera::from_flight(flight), grade)
    }

    pub fn for_camera(
        map: &'a BrickMap,
        revision: BrickRevision,
        camera: TraceCamera,
        grade: &'a Grade,
    ) -> Self {
        Self {
            map,
            revision,
            change: BrickChange::Full,
            camera,
            grade,
            terrain_appearance: None,
            terrain_palette: None,
            pose: None,
            roster: &[],
            leased_atlas: None,
            clip_from_world: None,
            expected_read_epoch: None,
            light: None,
            sightline: None,
        }
    }

    pub fn with_sightline(mut self, sightline: Option<SightlineCut>) -> Self {
        self.sightline = sightline;
        self
    }

    pub fn with_light(mut self, light: &'a LightBlock) -> Self {
        self.light = Some(light);
        self
    }

    pub fn changed(mut self, change: BrickChange<'a>) -> Self {
        self.change = change;
        self
    }

    pub fn with_leased_atlas(mut self, leased: LeasedAtlas<'a>) -> Self {
        self.leased_atlas = Some(leased);
        self
    }

    pub fn with_pose(mut self, pose: &'a CritterPose) -> Self {
        self.pose = Some(pose);
        self
    }

    pub fn with_roster(mut self, roster: &'a [CritterPose]) -> Self {
        self.roster = roster;
        self
    }

    pub fn with_clip_from_world(mut self, clip_from_world: [[f32; 4]; 4]) -> Self {
        self.clip_from_world = Some(clip_from_world);
        self
    }

    pub fn with_expected_read_epoch(mut self, epoch: u64) -> Self {
        self.expected_read_epoch = Some(epoch);
        self
    }

    pub fn with_terrain_appearance(mut self, appearance: TerrainAppearance) -> Self {
        self.terrain_appearance = Some(appearance);
        self
    }

    pub fn with_terrain_palette(mut self, palette: &'a TerrainPalette) -> Self {
        self.terrain_palette = Some(palette);
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct BrickDiagnostics {
    pub cpu_prepare_us: u64,
    pub brick_upload_bytes: u64,
    pub pointer_write_calls: u32,
    pub atlas_write_calls: u32,
    pub uniform_write_calls: u32,
    pub map_revision_unchanged: bool,
    pub full_map_upload: bool,
    pub changed_slots_declared: usize,
    pub leased_atlas_bytes: u64,
    pub observed_read_epoch: Option<u64>,
    pub stale_lease_rejections: u32,
    pub projection_lease_rejections: u32,
    pub epoch_lease_rejections: u32,
    pub misfit_lease_rejections: u32,
    pub incomplete_lease_rejections: u32,
    pub uniform_upload_bytes: u64,
    pub roster_members: u32,
    pub roster_dropped: u32,
    pub roster_capsules_dropped: u32,
    pub resource_creations: u32,
    pub bind_group_rebuilds: u32,
    pub map_recreated: bool,
    pub projection_replaced: bool,
    pub trace_passes: u32,
    pub readback_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct BrickCapture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub diagnostics: BrickDiagnostics,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrickTraceError {
    CaptureFormat(wgpu::TextureFormat),
    TooManyCapsules {
        actual: usize,
        maximum: usize,
    },
    UnknownBrickSlot(u32),
    MissingClipFromWorld,
    DevicePoll(String),
    Readback(String),
    Light(LightError),
}

impl std::fmt::Display for BrickTraceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CaptureFormat(format) => {
                write!(
                    f,
                    "brick capture requires Rgba8Unorm output, not {format:?}"
                )
            },
            Self::TooManyCapsules { actual, maximum } => {
                write!(f, "brick trace has {actual} capsules; maximum is {maximum}")
            },
            Self::UnknownBrickSlot(slot) => {
                write!(f, "brick change names unknown atlas slot {slot}")
            },
            Self::MissingClipFromWorld => {
                write!(
                    f,
                    "the depth join needs a clip_from_world matrix on its frame input"
                )
            },
            Self::DevicePoll(message) => write!(f, "device poll failed: {message}"),
            Self::Readback(message) => write!(f, "readback failed: {message}"),
            Self::Light(error) => write!(f, "terrain light: {error}"),
        }
    }
}

impl std::error::Error for BrickTraceError {}

#[cfg(test)]
mod camera_tests;
