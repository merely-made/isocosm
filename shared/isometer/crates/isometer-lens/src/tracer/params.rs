use bytemuck::{Pod, Zeroable};
use modulus::BrickTraceSpace;

use super::types::{BrickChange, BrickFrameInput, BrickTraceError};
use crate::{CritterPose, MAX_CAPSULES, MAX_ROSTER, MAX_ROSTER_CAPSULES, MAX_TERRAIN_MATERIALS};

pub(crate) const TERRAIN_BASE: usize = 7;

pub(crate) const TERRAIN_ENTRIES: usize = TERRAIN_BASE + MAX_TERRAIN_MATERIALS;

pub(super) const IDENTITY: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct TraceParams {
    pub camera: super::TraceCamera,
    pub space: BrickTraceSpace,
    pub fog: [f32; 4],
    pub look: [f32; 4],
    pub terrain: [[f32; 4]; TERRAIN_ENTRIES],
    pub clip_from_world: [[f32; 4]; 4],
    pub light: [[f32; 4]; super::light::LIGHT_LEN],
    pub sightline: [f32; 4],
    pub critter: CritterParams,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct CritterParams {
    pub bounds: [f32; 4],
    pub tint_count: [f32; 4],
    pub eyes: [[f32; 4]; 2],
    pub pairs: [[f32; 4]; MAX_CAPSULES * 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct RosterPose {
    pub bounds: [f32; 4],
    pub tint_count: [f32; 4],
    pub pairs: [[f32; 4]; MAX_ROSTER_CAPSULES * 2],
}

pub(crate) const ROSTER_HEADER_BYTES: u64 = 16;

pub(crate) const ROSTER_BUFFER_BYTES: u64 =
    ROSTER_HEADER_BYTES + (MAX_ROSTER * size_of::<RosterPose>()) as u64;

impl TraceParams {
    pub(crate) fn from_input(input: BrickFrameInput<'_>) -> Result<Self, BrickTraceError> {
        Ok(Self {
            camera: input.camera,
            space: {
                let [x,y,z]=input.map.origin().map(|n|f32::from(n)*8.);
                let [w,h,d]=input.map.pointer_extent();
                let [sx,sy,sz]=input.map.slots();
                BrickTraceSpace{world_min:[x,y,z,0.],pointer_extent:[w,h,d,0],atlas_slots:[sx,sy,sz,0],pointer_base:[0;4]}
            },
            fog: [
                input.grade.fog[0],
                input.grade.fog[1],
                input.grade.fog[2],
                input.grade.fog_start,
            ],
            look: [
                input.grade.dither,
                input.grade.fog_bands,
                input.grade.palette_len as f32,
                0.0,
            ],
            terrain: terrain_of(input),
            clip_from_world: input.clip_from_world.unwrap_or(IDENTITY),
            light: super::light::packed(input.light).map_err(BrickTraceError::Light)?,
            sightline: input.sightline.map_or([0.0; 4], |s| {
                [s.target[0], s.target[1], s.target[2], s.radius.max(0.0)]
            }),
            critter: CritterParams::from_pose(input.pose),
        })
    }
}

fn terrain_of(input: BrickFrameInput<'_>) -> [[f32; 4]; TERRAIN_ENTRIES] {
    let mut terrain = [[0.0; 4]; TERRAIN_ENTRIES];
    if let Some(appearance) = input.terrain_appearance {
        terrain[0][0] = 1.0;
        for (slot, colour) in [
            appearance.soil,
            appearance.rock,
            appearance.unknown,
            appearance.sky,
            appearance.underground,
            appearance.section_centre,
        ]
        .into_iter()
        .enumerate()
        {
            terrain[slot + 1][..3].copy_from_slice(&colour);
        }
        terrain[6][3] = appearance.clearing_y;
    }
    if let Some(palette) = input.terrain_palette {
        for (index, colour) in palette.colours().iter().enumerate() {
            terrain[TERRAIN_BASE + index][..3].copy_from_slice(colour);
            if let Some(surface) = palette.surfaces.get(index) {
                terrain[TERRAIN_BASE + index][3] = *surface as u8 as f32;
            }
        }
        for (axis, phase) in palette.origin.iter().enumerate() {
            terrain[1 + axis][3] = f32::from(*phase);
        }
        let [spacing, x, z] = palette.grid();
        terrain[0][3] = spacing as f32;
        terrain[4][3] = x as f32;
        terrain[5][3] = z as f32;
        terrain[0][1] = palette.len() as f32;
        if palette.has_surfaces() {
            terrain[0][2] = 1.0;
        }
    }
    terrain
}

impl CritterParams {
    fn from_pose(pose: Option<&CritterPose>) -> Self {
        let Some(pose) = pose else {
            return Self::zeroed();
        };
        let mut pairs = [[0.0; 4]; MAX_CAPSULES * 2];
        for (index, capsule) in pose.capsules.iter().enumerate() {
            pairs[index * 2] = [capsule.a[0], capsule.a[1], capsule.a[2], capsule.ra];
            pairs[index * 2 + 1] = [capsule.b[0], capsule.b[1], capsule.b[2], capsule.rb];
        }
        Self {
            bounds: [
                pose.bounds_centre[0],
                pose.bounds_centre[1],
                pose.bounds_centre[2],
                pose.bounds_radius,
            ],
            tint_count: [
                pose.tint[0],
                pose.tint[1],
                pose.tint[2],
                pose.capsules.len() as f32,
            ],
            eyes: pose.eyes,
            pairs,
        }
    }
}

impl RosterPose {
    pub(super) fn from_pose(pose: &CritterPose) -> Self {
        let mut pairs = [[0.0; 4]; MAX_ROSTER_CAPSULES * 2];
        let count = pose.capsules.len().min(MAX_ROSTER_CAPSULES);
        for (index, kept) in widest(&pose.capsules).into_iter().enumerate() {
            let capsule = &pose.capsules[kept];
            pairs[index * 2] = [capsule.a[0], capsule.a[1], capsule.a[2], capsule.ra];
            pairs[index * 2 + 1] = [capsule.b[0], capsule.b[1], capsule.b[2], capsule.rb];
        }
        Self {
            bounds: [
                pose.bounds_centre[0],
                pose.bounds_centre[1],
                pose.bounds_centre[2],
                pose.bounds_radius,
            ],
            tint_count: [pose.tint[0], pose.tint[1], pose.tint[2], count as f32],
            pairs,
        }
    }
}

fn widest(capsules: &[crate::critter::Capsule]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..capsules.len()).collect();
    if order.len() > MAX_ROSTER_CAPSULES {
        let extent = |index: &usize| {
            let capsule = &capsules[*index];
            let radius = capsule.ra.max(capsule.rb);
            let axis = [0, 1, 2].map(|k| capsule.b[k] - capsule.a[k]);
            let length = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
            radius * radius * (length + 2.0 * radius)
        };
        order.sort_by(|a, b| extent(b).total_cmp(&extent(a)).then(a.cmp(b)));
        order.truncate(MAX_ROSTER_CAPSULES);
        order.sort_unstable();
    }
    order
}

pub(crate) fn roster_capsules_dropped(input: BrickFrameInput<'_>) -> u32 {
    input
        .roster
        .iter()
        .take(MAX_ROSTER)
        .map(|pose| pose.capsules.len().saturating_sub(MAX_ROSTER_CAPSULES))
        .sum::<usize>() as u32
}

pub(crate) fn roster_of(input: BrickFrameInput<'_>) -> Vec<RosterPose> {
    input
        .roster
        .iter()
        .take(MAX_ROSTER)
        .map(RosterPose::from_pose)
        .collect()
}

pub(crate) fn validates_pose(input: BrickFrameInput<'_>) -> Result<(), BrickTraceError> {
    let actual = input.pose.map_or(0, |pose| pose.capsules.len());
    if actual > MAX_CAPSULES {
        return Err(BrickTraceError::TooManyCapsules {
            actual,
            maximum: MAX_CAPSULES,
        });
    }
    Ok(())
}

pub(crate) fn validates_change(input: BrickFrameInput<'_>) -> Result<(), BrickTraceError> {
    if let BrickChange::Slots(slots) = input.change {
        for slot in slots {
            if input.map.pointer_coord(*slot).is_none() {
                return Err(BrickTraceError::UnknownBrickSlot(*slot));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::critter::Capsule;

    #[test]
    fn a_long_thin_capsule_outranks_a_short_fat_one() {
        let bead = |index: usize| Capsule {
            a: [index as f32, 0.0, 0.0],
            ra: 1.0,
            b: [index as f32, 0.2, 0.0],
            rb: 1.0,
        };
        let frond = |index: usize| Capsule {
            a: [index as f32, 0.0, 0.0],
            ra: 0.75,
            b: [index as f32, 6.0, 0.0],
            rb: 0.75,
        };
        let capsules: Vec<Capsule> = (0..MAX_ROSTER_CAPSULES)
            .map(bead)
            .chain((MAX_ROSTER_CAPSULES..MAX_ROSTER_CAPSULES * 2).map(frond))
            .collect();
        let pose = CritterPose::from_capsules(capsules, [[0.0; 4]; 2], [0.0; 3]);
        let uploaded = RosterPose::from_pose(&pose);
        for index in 0..MAX_ROSTER_CAPSULES {
            assert_eq!(
                uploaded.pairs[index * 2][3],
                0.75,
                "capsule {index} is a frond"
            );
        }
    }

    #[test]
    fn a_ball_shaped_capsule_still_ranks_by_its_radius() {
        let ball = |index: usize| Capsule {
            a: [index as f32, 0.0, 0.0],
            ra: 2.0,
            b: [index as f32, 0.0, 0.0],
            rb: 2.0,
        };
        let sliver = |index: usize| Capsule {
            a: [index as f32, 0.0, 0.0],
            ra: 0.5,
            b: [index as f32, 8.0, 0.0],
            rb: 0.5,
        };
        let capsules: Vec<Capsule> = (0..MAX_ROSTER_CAPSULES)
            .map(sliver)
            .chain((MAX_ROSTER_CAPSULES..MAX_ROSTER_CAPSULES * 2).map(ball))
            .collect();
        let pose = CritterPose::from_capsules(capsules, [[0.0; 4]; 2], [0.0; 3]);
        let uploaded = RosterPose::from_pose(&pose);
        for index in 0..MAX_ROSTER_CAPSULES {
            assert_eq!(
                uploaded.pairs[index * 2][3],
                2.0,
                "capsule {index} is a ball"
            );
        }
    }

    #[test]
    fn a_truncated_member_keeps_its_widest_capsules() {
        let capsules: Vec<Capsule> = (0..MAX_ROSTER_CAPSULES * 2)
            .map(|index| {
                let radius = if index < MAX_ROSTER_CAPSULES {
                    0.1
                } else {
                    0.6
                };
                Capsule {
                    a: [index as f32, 0.0, 0.0],
                    ra: radius,
                    b: [index as f32, 1.0, 0.0],
                    rb: radius,
                }
            })
            .collect();
        let pose = CritterPose::from_capsules(capsules, [[0.0; 4]; 2], [0.0; 3]);
        let uploaded = RosterPose::from_pose(&pose);
        assert_eq!(uploaded.tint_count[3], MAX_ROSTER_CAPSULES as f32);
        for index in 0..MAX_ROSTER_CAPSULES {
            assert_eq!(uploaded.pairs[index * 2][3], 0.6, "capsule {index} is fat");
        }
        let xs: Vec<f32> = (0..MAX_ROSTER_CAPSULES)
            .map(|index| uploaded.pairs[index * 2][0])
            .collect();
        assert!(xs.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn equal_radii_truncate_to_document_order() {
        let capsules: Vec<Capsule> = (0..MAX_ROSTER_CAPSULES + 5)
            .map(|index| Capsule {
                a: [index as f32, 0.0, 0.0],
                ra: 0.5,
                b: [index as f32, 1.0, 0.0],
                rb: 0.5,
            })
            .collect();
        let pose = CritterPose::from_capsules(capsules, [[0.0; 4]; 2], [0.0; 3]);
        let uploaded = RosterPose::from_pose(&pose);
        for index in 0..MAX_ROSTER_CAPSULES {
            assert_eq!(uploaded.pairs[index * 2][0], index as f32);
        }
    }

    #[test]
    fn the_roster_binding_fits_the_downlevel_uniform_limit() {
        let limit = wgpu::Limits::downlevel_webgl2_defaults().max_uniform_buffer_binding_size;
        assert_eq!(limit, 16_384);
        assert_eq!(size_of::<CritterParams>(), 8256);
        assert_eq!(size_of::<RosterPose>(), 384);
        assert_eq!(ROSTER_BUFFER_BYTES, 15_376);
        assert!(ROSTER_BUFFER_BYTES < limit);
        assert!((size_of::<TraceParams>() as u64) < limit);
        assert_eq!(size_of::<TraceParams>(), 10_224);
        assert_eq!(ROSTER_BUFFER_BYTES * 100 / limit, 93);
        assert_eq!(MAX_ROSTER * (MAX_ROSTER_CAPSULES + 1), 480);
        assert_eq!(MAX_ROSTER * (MAX_ROSTER_CAPSULES + 2), 520);
        assert_eq!(
            (limit - ROSTER_HEADER_BYTES) / size_of::<CritterParams>() as u64,
            1
        );
    }
}
