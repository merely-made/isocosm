use isometer_core::{Attachment, BodyDocument, Yaw};

use super::{Sculpt, Wolf};
use crate::volume::{Volume, VolumeMap};
use crate::voxel::Voxels;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HumanZone {
    Torso = 0,
    Head = 1,
    LeftArm = 2,
    RightArm = 3,
    LeftLeg = 4,
    RightLeg = 5,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WolfZone {
    Torso = 0,
    Head = 1,
    FrontLeft = 2,
    FrontRight = 3,
    HindLeft = 4,
    HindRight = 5,
    Tail = 6,
}

/// Split a dressed figure (`28 x 48 x 24` humanoid or `28 x 48 x 64` wolf,
/// including any worn equipment layers already applied by `figure::over`) into
/// an articulated multi-part `BodyDocument` with seeded natural rest stance.
pub fn articulate_dressed(
    parts: &[Sculpt],
    dressed: &Voxels,
    pose_seed: u64,
) -> Option<(BodyDocument, VolumeMap)> {
    if dressed.filled() == 0 {
        return None;
    }
    let is_wolf = parts.contains(&Wolf) || dressed.dz >= 48;
    if is_wolf {
        articulate_wolf(dressed, pose_seed)
    } else {
        articulate_humanoid(dressed, pose_seed)
    }
}

fn pose_hash(seed: u64, salt: u64) -> u64 {
    let mut h = (seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 30;
    h.wrapping_mul(0x94d0_49bb_1331_11eb) ^ (h >> 27)
}

fn articulate_humanoid(dressed: &Voxels, pose_seed: u64) -> Option<(BodyDocument, VolumeMap)> {
    let [dx, dy, dz] = [dressed.dx, dressed.dy, dressed.dz];
    if dx < 16 || dy < 32 || dz < 12 {
        return None;
    }
    let mid_x = dx / 2;
    let classify_voxel = |x: i32, y: i32, _z: i32| -> HumanZone {
        if y >= 36 {
            HumanZone::Head
        } else if x <= mid_x - 6 && y >= 14 {
            HumanZone::LeftArm
        } else if x >= mid_x + 6 && y >= 14 {
            HumanZone::RightArm
        } else if y < 18 {
            if x < mid_x {
                HumanZone::LeftLeg
            } else {
                HumanZone::RightLeg
            }
        } else {
            HumanZone::Torso
        }
    };

    // Fixed even-sized part envelopes so `aabb` matches the full 48-cell stature
    // and centered `[dx/2, dz/2]` footprint regardless of hat or weapon choice.
    let boxes: [([i32; 3], [i32; 3], &str); 6] = [
        ([mid_x - 6, 18, 0], [mid_x + 6, 36, dz], "part-shape:lump"),   // Torso (root)
        ([0, 36, 0], [dx, dy, dz], "part-shape:lump"),                  // Head + hat
        ([0, 14, 0], [mid_x - 4, 36, dz], "part-shape:rod"),            // Left arm + off-hand
        ([mid_x + 4, 14, 0], [dx, 36, dz], "part-shape:rod"),           // Right arm + main-hand
        ([0, 0, 0], [mid_x, 18, dz], "part-shape:rod"),                 // Left leg
        ([mid_x, 0, 0], [dx, 18, dz], "part-shape:rod"),                // Right leg
    ];

    let mut sub_vols: Vec<Volume> = boxes
        .iter()
        .map(|(lo, hi, _)| {
            Volume::empty([
                (hi[0] - lo[0]).max(2) as u32,
                (hi[1] - lo[1]).max(2) as u32,
                (hi[2] - lo[2]).max(2) as u32,
            ])
        })
        .collect();

    for (x, y, z, pal_idx) in dressed.iter() {
        let zone = classify_voxel(x, y, z) as usize;
        let (lo, _, _) = boxes[zone];
        let lx = x - lo[0];
        let ly = y - lo[1];
        let lz = z - lo[2];
        if lx >= 0 && ly >= 0 && lz >= 0 {
            sub_vols[zone].set(lx as u32, ly as u32, lz as u32, pal_idx.saturating_add(1));
        }
    }

    // Subtle seeded contrapposto stride, arm carriage, and head poise so cast
    // members read as living individuals without altering physical reach or height.
    let (stride, arm_swing, head_shift) = if pose_seed == 0 {
        (0, 0, 0)
    } else {
        let s = (pose_hash(pose_seed, 1) % 3) as i32 - 1; // -1, 0, +1
        let a = (pose_hash(pose_seed, 2) % 3) as i32 - 1;
        let h = (pose_hash(pose_seed, 3) % 3) as i32 - 1;
        (s, a, h)
    };
    let deltas: [[i32; 3]; 6] = [
        [0, 0, 0],
        [head_shift, 0, 0],
        [0, 0, -arm_swing],
        [0, 0, arm_swing],
        [0, 0, stride],
        [0, 0, -stride],
    ];

    assemble_parts(&boxes, sub_vols, &deltas)
}

fn articulate_wolf(dressed: &Voxels, pose_seed: u64) -> Option<(BodyDocument, VolumeMap)> {
    let [dx, dy, dz] = [dressed.dx, dressed.dy, dressed.dz];
    if dx < 16 || dy < 32 || dz < 44 {
        return None;
    }
    let mid_x = dx / 2;
    let even_dx = (dx + 1) & !1;
    let even_dy = (dy + 1) & !1;
    let even_dz = (dz + 1) & !1;
    let classify_voxel = |x: i32, y: i32, z: i32| -> WolfZone {
        if z >= 42 {
            WolfZone::Tail
        } else if y < 16 {
            match (x < mid_x, z < 28) {
                (true, true) => WolfZone::FrontLeft,
                (false, true) => WolfZone::FrontRight,
                (true, false) => WolfZone::HindLeft,
                (false, false) => WolfZone::HindRight,
            }
        } else if z < 18 {
            WolfZone::Head
        } else {
            WolfZone::Torso
        }
    };

    let boxes: [([i32; 3], [i32; 3], &str); 7] = [
        ([0, 16, 18], [even_dx, even_dy, 42], "part-shape:lump"), // Torso (root)
        ([0, 16, 0], [even_dx, even_dy, 18], "part-shape:snout"), // Head + ears + snout
        ([0, 0, 0], [mid_x, 16, 28], "part-shape:rod"),           // Front-left leg
        ([mid_x, 0, 0], [even_dx, 16, 28], "part-shape:rod"),     // Front-right leg
        ([0, 0, 28], [mid_x, 16, 42], "part-shape:rod"),          // Hind-left leg
        ([mid_x, 0, 28], [even_dx, 16, 42], "part-shape:rod"),    // Hind-right leg
        ([0, 0, 42], [even_dx, even_dy, even_dz], "part-shape:horn"), // Tail
    ];

    let mut sub_vols: Vec<Volume> = boxes
        .iter()
        .map(|(lo, hi, _)| {
            Volume::empty([
                (hi[0] - lo[0]).max(2) as u32,
                (hi[1] - lo[1]).max(2) as u32,
                (hi[2] - lo[2]).max(2) as u32,
            ])
        })
        .collect();

    for (x, y, z, pal_idx) in dressed.iter() {
        let zone = classify_voxel(x, y, z) as usize;
        let (lo, _, _) = boxes[zone];
        let lx = x - lo[0];
        let ly = y - lo[1];
        let lz = z - lo[2];
        if lx >= 0 && ly >= 0 && lz >= 0 {
            sub_vols[zone].set(lx as u32, ly as u32, lz as u32, pal_idx.saturating_add(1));
        }
    }

    let (gait, sway) = if pose_seed == 0 {
        (0, 0)
    } else {
        let g = (pose_hash(pose_seed, 11) % 3) as i32 - 1;
        let w = (pose_hash(pose_seed, 13) % 3) as i32 - 1;
        (g, w)
    };
    let deltas: [[i32; 3]; 7] = [
        [0, 0, 0],
        [sway, 0, 0],
        [0, 0, gait],
        [0, 0, -gait],
        [0, 0, -gait],
        [0, 0, gait],
        [-sway, 0, 0],
    ];

    assemble_parts(&boxes, sub_vols, &deltas)
}

fn assemble_parts(
    boxes: &[([i32; 3], [i32; 3], &str)],
    sub_vols: Vec<Volume>,
    deltas: &[[i32; 3]],
) -> Option<(BodyDocument, VolumeMap)> {
    if sub_vols.first().is_none_or(Volume::is_empty) {
        return None;
    }
    let mut map = VolumeMap::new();
    let (rlo, rhi, rshape) = boxes[0];
    let rhalf = [0, 1, 2].map(|k| (rhi[k] - rlo[k]) / 2);
    let rcentre = [0, 1, 2].map(|k| rlo[k] + rhalf[k]);
    let root_ref = sub_vols[0].content_ref();
    let mut iter = sub_vols.into_iter();
    map.insert(root_ref, iter.next()?);

    let mut doc = BodyDocument::new(root_ref, rhalf);
    doc.parts[0].shape = (*rshape).into();

    for (idx, vol) in (1..).zip(iter) {
        if vol.is_empty() {
            continue;
        }
        let (clo, chi, cshape) = boxes[idx];
        let chalf = [0, 1, 2].map(|k| (chi[k] - clo[k]) / 2);
        let ccentre = [0, 1, 2].map(|k| clo[k] + chalf[k]);
        let delta = deltas[idx];
        let offset = [0, 1, 2].map(|k| ccentre[k] - rcentre[k] + delta[k]);
        let cref = vol.content_ref();
        map.insert(cref, vol);
        let pid = doc
            .attach(
                cref,
                chalf,
                Attachment {
                    parent: doc.root,
                    offset,
                    yaw: Yaw::Zero,
                },
                None,
            )
            .ok()?;
        if let Some(part) = doc.parts.iter_mut().find(|p| p.id == pid) {
            part.shape = (*cshape).into();
        }
    }
    Some((doc, map))
}

#[cfg(test)]
mod tests {
    use super::super::{Regular, Short, Tunic, Wolf, dress};
    use super::*;
    use crate::live::LiveBodyProjector;

    #[test]
    fn articulated_humanoid_and_wolf_preserve_voxels_stature_and_distinct_parts() {
        for (cuts, expected_parts) in [
            (&[Regular, Tunic, Short][..], 6usize),
            (&[Wolf, Tunic][..], 7usize),
        ] {
            let mut palette = vec![[180, 140, 110]; 12];
            let flat = dress(cuts, &mut palette).unwrap();
            let (doc, volumes) = articulate_dressed(cuts, &flat, 42).unwrap();
            assert_eq!(doc.parts.len(), expected_parts);
            let aabb = doc.aabb();
            assert_eq!(aabb.max[1] - aabb.min[1], 48, "stature stays 48 fine cells");
            let total_solid: usize = doc
                .parts
                .iter()
                .map(|p| crate::VolumeSource::volume(&volumes, p.volume).unwrap().solid_count())
                .sum();
            assert_eq!(total_solid, flat.filled(), "every dressed voxel lands in an articulated part");
            let mut projector = LiveBodyProjector::new();
            let (mesh, _) = projector.project_body(&doc, &volumes).unwrap();
            assert_eq!(mesh.placement_count(), expected_parts);
        }
    }
}
