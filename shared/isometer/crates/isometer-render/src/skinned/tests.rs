// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H11 draws on the CPU, each beside a control: every
//! vertex's weights sum to one, and the band reaches as far as it is set;
//! at rest every bone is the identity; a pose read from frames gives the
//! frames back; a clip reads its own samples; and a written file reads back,
//! through another program's reader, with the same joints, weights and clip
//! samples.

use glam::{Mat4, Quat, Vec3};
use isometer_core::{Attachment, BodyDocument, PartId, Yaw};
use isometer_mesh::{BodyMesh, LiveBodyProjector, Volume, VolumeMap};

use super::*;

pub(crate) fn draw(seed: u64, k: u64, n: u64) -> u64 {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"skinned");
    h.update(seed.to_le_bytes());
    h.update(k.to_le_bytes());
    u64::from_le_bytes(h.finalize()[..8].try_into().unwrap()) % n.max(1)
}

const YAWS: [Yaw; 4] = [Yaw::Zero, Yaw::Quarter, Yaw::Half, Yaw::ThreeQuarter];

fn volume(seed: u64, k: u64, half: [i32; 3]) -> Volume {
    let size = half.map(|h| (2 * h) as u32);
    let mut v = Volume::solid(size, 1 + draw(seed, 7000 + k, 6) as u8);
    for x in 0..size[0] {
        for y in 0..size[1] {
            for z in 0..size[2] {
                let c = u64::from(x + 31 * y + 961 * z);
                match draw(seed, 10_000 * (k + 1) + c, 9) {
                    0 => v.set(x, y, z, 0),
                    1 => v.set(x, y, z, 1 + draw(seed, 900_000 + c, 6) as u8),
                    _ => {},
                }
            }
        }
    }
    v
}

/// A drawn body: a root and two to six more parts, each flush against a
/// drawn face of a drawn earlier part at a drawn yaw, each its own drawn
/// volume.
pub(crate) fn drawn(seed: u64) -> (BodyDocument, BodyMesh) {
    let half = |k: u64| [0, 1, 2].map(|a| 1 + draw(seed, k * 3 + a, 3) as i32);
    let mut volumes = VolumeMap::new();
    let root = volume(seed, 0, half(0));
    let mut doc = BodyDocument::new(root.content_ref(), half(0));
    volumes.insert(root.content_ref(), root);
    let n = 2 + draw(seed, 900, 5);
    for k in 1..=n {
        let parent = PartId(draw(seed, 1000 + k, k) as u32);
        let ph = doc.part(parent).unwrap().half_extent;
        let h = half(k);
        let yaw = YAWS[draw(seed, 1100 + k, 4) as usize];
        let rh = yaw.rotate(h).map(i32::abs);
        let axis = draw(seed, 1200 + k, 3) as usize;
        let sign = if draw(seed, 1300 + k, 2) == 0 { 1 } else { -1 };
        let mut offset = [0; 3];
        for b in 0..3 {
            offset[b] = if b == axis {
                sign * (ph[b] + rh[b])
            } else {
                draw(seed, 1400 + k * 3 + b as u64, (2 * ph[b] + 1) as u64) as i32 - ph[b]
            };
        }
        let v = volume(seed, k, h);
        doc.attach(
            v.content_ref(),
            h,
            Attachment {
                parent,
                offset,
                yaw,
            },
            None,
        )
        .unwrap();
        volumes.insert(v.content_ref(), v);
    }
    let (mesh, _) = LiveBodyProjector::new()
        .project_body(&doc, &volumes)
        .unwrap();
    (doc, mesh)
}

/// Each non-root joint swings about its own x and z as `t` runs; the root
/// rises and turns.
pub(crate) fn motor(skeleton: &Skeleton, t: f32) -> Pose {
    Pose {
        joints: (0..skeleton.len())
            .map(|i| {
                let phase = t * 2.0 + i as f32 * 0.7;
                if skeleton.joints[i].parent.is_none() {
                    JointPose {
                        translation: [0.0, 0.3 * phase.sin(), 0.0],
                        rotation: Quat::from_rotation_y(0.2 * phase.cos()).to_array(),
                        scale: [1.0; 3],
                    }
                } else {
                    JointPose {
                        translation: [0.0; 3],
                        rotation: (Quat::from_rotation_x(0.6 * phase.sin())
                            * Quat::from_rotation_z(0.3 * phase.cos()))
                        .to_array(),
                        scale: [1.0; 3],
                    }
                }
            })
            .collect(),
    }
}

fn built(seed: u64, settings: SkinSettings) -> (Skeleton, SkinnedMesh, BodyMesh) {
    let (doc, mesh) = drawn(seed);
    let skeleton = Skeleton::of(&doc, &mesh).unwrap();
    let skinned = SkinnedMesh::build(&skeleton, &mesh, settings).unwrap();
    (skeleton, skinned, mesh)
}

#[test]
fn every_vertex_s_weights_sum_to_one_and_the_band_blends_across_joints() {
    let (mut blended, mut total) = (0usize, 0usize);
    for seed in 0..24 {
        let (skeleton, skinned, _) = built(seed, SkinSettings::default());
        for v in &skinned.vertices {
            let sum = v.weights[0] + v.weights[1] + v.weights[2] + v.weights[3];
            assert_eq!(sum, 1.0, "seed {seed}: {v:?}");
            let units: u32 = v
                .weights
                .iter()
                .map(|w| (w * WEIGHT_UNIT as f32) as u32)
                .sum();
            assert_eq!(units, WEIGHT_UNIT, "seed {seed}: weights are whole units");
            for k in 0..4 {
                assert!(usize::from(v.joints[k]) < skeleton.len());
                assert!(v.weights[k] >= 0.0);
                if v.weights[k] == 0.0 {
                    assert_eq!(v.joints[k], 0, "seed {seed}: an empty slot names joint 0");
                }
            }
            assert!(
                v.weights[0] >= v.weights[1],
                "seed {seed}: the own part leads"
            );
            blended += usize::from(v.weights[1] > 0.0);
            total += 1;
        }
        // Control: with no band, every vertex follows its own part alone.
        let (_, rigid, _) = built(seed, SkinSettings { band: 0.0 });
        assert!(
            rigid
                .vertices
                .iter()
                .all(|v| v.weights == [1.0, 0.0, 0.0, 0.0])
        );
        assert_ne!(rigid.key, skinned.key);
    }
    assert!(
        blended > total / 20,
        "the band blends some vertices: {blended} of {total}"
    );
}

/// A 4-cube root with a 2-cube child on top: a vertex at distance `d` from
/// the child's box takes it at `1 - d / band` against its own 1.
#[test]
fn the_band_reaches_as_far_as_it_is_set() {
    let root = Volume::solid([4, 4, 4], 1);
    let child = Volume::solid([2, 2, 2], 2);
    let mut doc = BodyDocument::new(root.content_ref(), [2, 2, 2]);
    let attachment = Attachment {
        parent: doc.root,
        offset: [0, 3, 0],
        yaw: Yaw::Zero,
    };
    doc.attach(child.content_ref(), [1, 1, 1], attachment, None)
        .unwrap();
    let mut volumes = VolumeMap::new();
    volumes.insert(root.content_ref(), root);
    volumes.insert(child.content_ref(), child);
    let (mesh, _) = LiveBodyProjector::new()
        .project_body(&doc, &volumes)
        .unwrap();
    let skeleton = Skeleton::of(&doc, &mesh).unwrap();
    assert_eq!(skeleton.joints[1].parent, Some(0));
    let skinned = SkinnedMesh::build(&skeleton, &mesh, SkinSettings { band: 2.0 }).unwrap();
    // The root spans -2..2 and its top face is y = 2; the child spans -1..1
    // in x and z above it.
    let weight = |at: [f32; 3], joint: u16| -> f32 {
        let v = skinned
            .vertices
            .iter()
            .find(|v| v.position == at && v.normal == [0.0, 1.0, 0.0] && v.joints[0] == 0)
            .unwrap_or_else(|| panic!("a top vertex at {at:?}"));
        (0..4)
            .filter(|&k| v.joints[k] == joint && v.weights[k] > 0.0)
            .map(|k| v.weights[k])
            .sum()
    };
    // Within a unit: the build rounds to whole units.
    let near = |a: f32, b: f32| (a - b).abs() <= 1.0 / WEIGHT_UNIT as f32;
    assert_eq!(weight([1.0, 2.0, 1.0], 1), 0.5, "at the joint, half each");
    assert!(
        near(weight([2.0, 2.0, 1.0], 0), 2.0 / 3.0),
        "a voxel out: 1 against 1/2"
    );
    assert!(near(weight([2.0, 2.0, 1.0], 1), 1.0 / 3.0));
    let r = 1.0 - 2f32.sqrt() / 2.0;
    assert!(
        near(weight([-2.0, 2.0, -2.0], 1), r / (1.0 + r)),
        "a corner out"
    );
    // Control: the root's bottom face, two voxels past the band, does not
    // follow the child.
    let bottom = skinned
        .vertices
        .iter()
        .filter(|v| v.normal == [0.0, -1.0, 0.0] && v.position[1] == -2.0)
        .collect::<Vec<_>>();
    assert!(!bottom.is_empty());
    assert!(bottom.iter().all(|v| v.weights == [1.0, 0.0, 0.0, 0.0]));
    // The top face is cut where the band starts and ends, and at the faces.
    let xs: std::collections::BTreeSet<i32> = skinned
        .vertices
        .iter()
        .filter(|v| v.normal == [0.0, 1.0, 0.0] && v.joints[0] == 0)
        .map(|v| v.position[0] as i32)
        .collect();
    assert_eq!(xs.into_iter().collect::<Vec<_>>(), vec![-2, -1, 1, 2]);
}

#[test]
fn at_rest_every_bone_is_the_identity_and_the_skin_lands_on_the_rigid_parts() {
    for seed in 0..24 {
        let (skeleton, skinned, mesh) = built(seed, SkinSettings::default());
        let bones = Pose::rest(&skeleton).bones(&skeleton).unwrap();
        let identity = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        assert!(bones.iter().all(|b| *b == identity), "seed {seed}");
        // Skinning on the CPU as the shader does lands every vertex exactly.
        for v in &skinned.vertices {
            let mut at = [0f32; 3];
            for k in 0..4 {
                let b = bones[usize::from(v.joints[k])];
                for r in 0..3 {
                    let p = b[r][0] * v.position[0]
                        + b[r][1] * v.position[1]
                        + b[r][2] * v.position[2]
                        + b[r][3];
                    at[r] += v.weights[k] * p;
                }
            }
            assert_eq!(at, v.position, "seed {seed}");
        }
        // The cut surface has the rigid quads' area, part by part.
        let area = |positions: [[f32; 3]; 3]| {
            let [a, b, c] = positions.map(Vec3::from_array);
            (b - a).cross(c - a).length() / 2.0
        };
        let skinned_area: f32 = skinned
            .indices
            .chunks(3)
            .map(|t| area([0, 1, 2].map(|k| skinned.vertices[t[k] as usize].position)))
            .sum();
        let rigid_area: u32 = mesh
            .placements
            .iter()
            .map(|p| mesh.mesh_for(p.volume).unwrap().covered_area())
            .sum();
        assert!(
            (skinned_area - rigid_area as f32).abs() < 1e-3,
            "seed {seed}"
        );
        // Control: a posed body's bones are not all the identity.
        let posed = motor(&skeleton, 0.9).bones(&skeleton).unwrap();
        assert!(posed.iter().any(|b| *b != identity));
    }
}

#[test]
fn a_pose_read_from_frames_gives_the_frames_back() {
    for seed in 0..12 {
        let (skeleton, _, _) = built(seed, SkinSettings::default());
        let pose = motor(&skeleton, seed as f32 * 0.37);
        let frames = pose.frames(&skeleton).unwrap();
        let again = Pose::from_frames(&skeleton, &frames).unwrap();
        for (a, b) in again.frames(&skeleton).unwrap().iter().zip(&frames) {
            assert!(a.abs_diff_eq(*b, 1e-4), "seed {seed}: {a} vs {b}");
        }
        // The root joint's frame at rest is its bind.
        let rest = Pose::rest(&skeleton).frames(&skeleton).unwrap();
        for (frame, joint) in rest.iter().zip(&skeleton.joints) {
            assert_eq!(*frame, joint.bind);
        }
        // Control: frames of another pose read as another pose.
        let other = motor(&skeleton, seed as f32 * 0.37 + 1.0)
            .frames(&skeleton)
            .unwrap();
        assert_ne!(Pose::from_frames(&skeleton, &other).unwrap(), again);
    }
}

#[test]
fn a_clip_reads_its_own_samples_and_between_them_as_glTF_s_linear_sampler() {
    let (skeleton, _, _) = built(3, SkinSettings::default());
    let times: Vec<f32> = (0..9).map(|k| k as f32 / 8.0).collect();
    let clip = Clip::sample(&skeleton, &times, |t| motor(&skeleton, t)).unwrap();
    for (t, pose) in times.iter().zip(&clip.poses) {
        assert_eq!(clip.at(*t), *pose);
    }
    assert_eq!(clip.at(-1.0), clip.poses[0]);
    assert_eq!(clip.at(5.0), clip.poses[8]);
    let mid = clip.at(1.5 / 8.0);
    let (a, b) = (&clip.poses[1].joints[0], &clip.poses[2].joints[0]);
    let t = (a.translation[1] + b.translation[1]) / 2.0;
    assert!((mid.joints[0].translation[1] - t).abs() < 1e-6);
    let q = Quat::from_array(a.rotation).slerp(Quat::from_array(b.rotation), 0.5);
    assert!(Quat::from_array(mid.joints[0].rotation).abs_diff_eq(q, 1e-6));
    // Refusals: times out of order, empty, or a pose of the wrong length.
    assert_eq!(
        Clip::sample(&skeleton, &[0.0, 0.0], |t| motor(&skeleton, t)),
        Err(SkinError::Times)
    );
    assert_eq!(
        Clip::sample(&skeleton, &[], |t| motor(&skeleton, t)),
        Err(SkinError::Times)
    );
    assert_eq!(
        Clip::sample(&skeleton, &[0.0], |_| Pose { joints: vec![] }),
        Err(SkinError::Pose)
    );
}

#[test]
fn a_written_file_reads_back_with_the_same_joints_weights_and_clip_samples() {
    for seed in 0..8 {
        let (skeleton, skinned, _) = built(seed, SkinSettings::default());
        let walk: Vec<f32> = (0..13).map(|k| k as f32 / 12.0).collect();
        let idle: Vec<f32> = vec![0.0, 0.5, 2.0];
        let walking = Clip::sample(&skeleton, &walk, |t| motor(&skeleton, t)).unwrap();
        let idling = Clip::sample(&skeleton, &idle, |t| motor(&skeleton, t * 0.1)).unwrap();
        let bytes = glb(
            &skeleton,
            &skinned,
            &[("walk", &walking), ("idle", &idling)],
        )
        .unwrap();
        let file = gltf::Gltf::from_slice(&bytes).expect("a valid file");
        let blob = file.blob.clone().expect("a BIN chunk");
        let buffers = |_: gltf::Buffer<'_>| Some(blob.as_slice());

        let skin = file.skins().next().unwrap();
        let joints: Vec<usize> = skin.joints().map(|n| n.index()).collect();
        assert_eq!(joints, (0..skeleton.len()).collect::<Vec<_>>());
        let binds: Vec<[[f32; 4]; 4]> = skin
            .reader(buffers)
            .read_inverse_bind_matrices()
            .unwrap()
            .collect();
        for (read, want) in binds.iter().zip(skeleton.inverse_binds()) {
            assert_eq!(Mat4::from_cols_array_2d(read), want, "seed {seed}");
        }
        // Each joint node's children are its skeleton children.
        let children = skeleton.children();
        for node in file.nodes().take(skeleton.len()) {
            let read: Vec<usize> = node.children().map(|c| c.index()).collect();
            assert_eq!(read, children[node.index()]);
        }

        let primitive = file.meshes().next().unwrap().primitives().next().unwrap();
        let reader = primitive.reader(buffers);
        let positions: Vec<[f32; 3]> = reader.read_positions().unwrap().collect();
        let read_joints: Vec<[u16; 4]> = reader.read_joints(0).unwrap().into_u16().collect();
        let weights: Vec<[f32; 4]> = reader.read_weights(0).unwrap().into_f32().collect();
        let indices: Vec<u32> = reader.read_indices().unwrap().into_u32().collect();
        assert_eq!(
            positions,
            skinned
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            read_joints,
            skinned
                .vertices
                .iter()
                .map(|v| v.joints)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            weights,
            skinned
                .vertices
                .iter()
                .map(|v| v.weights)
                .collect::<Vec<_>>()
        );
        assert_eq!(indices, skinned.indices);
        let palette = primitive
            .get(&gltf::Semantic::Extras("PALETTE".into()))
            .expect("the colour table index rides as _PALETTE");
        let read: Vec<f32> = gltf::accessor::Iter::new(palette, buffers)
            .unwrap()
            .collect();
        assert_eq!(
            read,
            skinned
                .vertices
                .iter()
                .map(|v| v.palette as f32)
                .collect::<Vec<_>>()
        );

        let animations: Vec<_> = file.animations().collect();
        assert_eq!(animations.len(), 2);
        for (animation, clip) in animations.iter().zip([&walking, &idling]) {
            let nodes: Vec<Vec<JointPose>> =
                clip.poses.iter().map(|p| p.nodes(&skeleton)).collect();
            let mut read = vec![vec![JointPose::REST; skeleton.len()]; clip.times.len()];
            for channel in animation.channels() {
                let reader = channel.reader(buffers);
                let times: Vec<f32> = reader.read_inputs().unwrap().collect();
                assert_eq!(times, clip.times);
                assert_eq!(
                    channel.sampler().interpolation(),
                    gltf::animation::Interpolation::Linear
                );
                let joint = channel.target().node().index();
                use gltf::animation::util::ReadOutputs;
                match reader.read_outputs().unwrap() {
                    ReadOutputs::Translations(t) => t
                        .enumerate()
                        .for_each(|(k, v)| read[k][joint].translation = v),
                    ReadOutputs::Rotations(r) => r
                        .into_f32()
                        .enumerate()
                        .for_each(|(k, v)| read[k][joint].rotation = v),
                    ReadOutputs::Scales(s) => {
                        s.enumerate().for_each(|(k, v)| read[k][joint].scale = v)
                    },
                    ReadOutputs::MorphTargetWeights(_) => panic!("no morph targets are written"),
                }
            }
            assert_eq!(read, nodes, "seed {seed}: every sample as written");
            // The samples, read back as a pose, give the clip's bones.
            for (k, pose) in clip.poses.iter().enumerate() {
                let frames: Vec<Mat4> = {
                    let mut out: Vec<Mat4> = Vec::new();
                    for (j, n) in read[k].iter().enumerate() {
                        let local = n.matrix();
                        out.push(skeleton.joints[j].parent.map_or(local, |p| out[p] * local));
                    }
                    out
                };
                let want = pose.frames(&skeleton).unwrap();
                for (a, b) in frames.iter().zip(&want) {
                    assert!(a.abs_diff_eq(*b, 1e-4), "seed {seed}");
                }
            }
        }
        // Control: another body's file differs in its weights.
        let (_, other, _) = built(seed + 100, SkinSettings::default());
        assert_ne!(other.vertices, skinned.vertices);
    }
}

#[test]
fn a_mesh_over_another_skeleton_and_a_bad_band_are_refused() {
    let (doc, mesh) = drawn(1);
    let skeleton = Skeleton::of(&doc, &mesh).unwrap();
    let (other_doc, other_mesh) = drawn(2);
    let other = Skeleton::of(&other_doc, &other_mesh).unwrap();
    if other
        .joints
        .iter()
        .map(|j| j.part)
        .ne(skeleton.joints.iter().map(|j| j.part))
    {
        assert_eq!(
            SkinnedMesh::build(&other, &mesh, SkinSettings::default()),
            Err(SkinError::Mismatch)
        );
    }
    for band in [-1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(
            SkinnedMesh::build(&skeleton, &mesh, SkinSettings { band }),
            Err(SkinError::Band)
        );
    }
    let skinned = SkinnedMesh::build(&skeleton, &mesh, SkinSettings::default()).unwrap();
    let mut bad = Pose::rest(&skeleton);
    bad.joints[0].scale = [0.0; 3];
    assert_eq!(bad.bones(&skeleton), Err(SkinError::Pose));
    let clip = Clip {
        times: vec![0.0],
        poses: vec![bad],
    };
    assert_eq!(
        glb(&skeleton, &skinned, &[("bad", &clip)]),
        Err(SkinError::Pose)
    );
}
