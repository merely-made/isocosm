use std::collections::BTreeSet;

use bytemuck::{Pod, Zeroable};
use isometer_core::{PartId, Yaw};
use isometer_mesh::{BodyMesh, Quad};
use sha2::{Digest, Sha256};

use super::{Skeleton, SkinError, SkinSettings, WEIGHT_UNIT};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct SkinnedVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub palette: u32,
    pub joints: [u16; 4],
    pub weights: [f32; 4],
    /// Undeformed part coordinates and local occlusion, independent of bone blending.
    pub local_ao: [f32; 4],
    pub extent: [u32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkinnedMesh {
    pub vertices: Vec<SkinnedVertex>,
    pub indices: Vec<u32>,
    pub parts: Vec<PartId>,
    pub key: [u8; 32],
}

fn local_domain(volume:Option<&isometer_mesh::Volume>,face:&Quad,mut point:[f32;3])->[f32;4] {
    let axis=usize::from(face.axis);
    let sign=if face.positive{1}else{-1};
    point[axis]-=sign as f32*0.02;
    let mut ao=1.0;
    if let Some(volume)=volume{
        let mut front=point.map(|v|v.floor() as i64);
        for tangent in face.plane_axes(){
            front[tangent]=front[tangent].clamp(i64::from(face.origin[tangent]),i64::from(face.origin[tangent])+i64::from(face.size[usize::from(tangent==face.plane_axes()[1])])-1);
        }
        front[axis]+=sign;
        for tangent in face.plane_axes(){
            for delta in [-1,1]{
                let mut adjacent=front;
                adjacent[tangent]+=delta;
                if volume.get_signed(adjacent)!=0{ao-=0.075;}
            }
        }
    }
    [point[0],point[1],point[2],ao]
}

fn inverse(yaw: Yaw) -> Yaw {
    match yaw {
        Yaw::Zero => Yaw::Zero,
        Yaw::Quarter => Yaw::ThreeQuarter,
        Yaw::Half => Yaw::Half,
        Yaw::ThreeQuarter => Yaw::Quarter,
    }
}

fn to_body(at: [i32; 3], pivot: [i32; 3], yaw: Yaw, local: [i32; 3]) -> [i32; 3] {
    let swung = yaw.rotate([0, 1, 2].map(|k| local[k] - pivot[k]));
    [0, 1, 2].map(|k| at[k] + swung[k])
}

fn to_local(at: [i32; 3], pivot: [i32; 3], yaw: Yaw, body: [i32; 3]) -> [i32; 3] {
    let back = inverse(yaw).rotate([0, 1, 2].map(|k| body[k] - at[k]));
    [0, 1, 2].map(|k| pivot[k] + back[k])
}

type Box3 = [[i32; 3]; 2];

fn bounds(points: impl Iterator<Item = [i32; 3]>) -> Option<Box3> {
    points.fold(None, |acc: Option<Box3>, p| {
        Some(match acc {
            None => [p, p],
            Some([lo, hi]) => [
                [0, 1, 2].map(|k| lo[k].min(p[k])),
                [0, 1, 2].map(|k| hi[k].max(p[k])),
            ],
        })
    })
}

fn distance(p: [f32; 3], [lo, hi]: Box3) -> f32 {
    let gap = [0, 1, 2].map(|k| (lo[k] as f32 - p[k]).max(p[k] - hi[k] as f32).max(0.0));
    (gap[0] * gap[0] + gap[1] * gap[1] + gap[2] * gap[2]).sqrt()
}

pub(super) fn quantize(mut scores: Vec<(u16, f32)>) -> ([u16; 4], [f32; 4]) {
    scores.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    scores.truncate(4);
    let total: f64 = scores.iter().map(|s| f64::from(s.1)).sum();
    let exact: Vec<f64> = scores
        .iter()
        .map(|s| f64::from(s.1) / total * f64::from(WEIGHT_UNIT))
        .collect();
    let mut units: Vec<u32> = exact.iter().map(|e| e.floor() as u32).collect();
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by(|&a, &b| {
        (exact[b] - exact[b].floor())
            .total_cmp(&(exact[a] - exact[a].floor()))
            .then(a.cmp(&b))
    });
    let short = WEIGHT_UNIT - units.iter().sum::<u32>();
    for &k in order.iter().cycle().take(short as usize) {
        units[k] += 1;
    }
    let (mut joints, mut weights) = ([0u16; 4], [0f32; 4]);
    for (k, (score, n)) in scores.iter().zip(units).enumerate() {
        joints[k] = score.0;
        weights[k] = n as f32 / WEIGHT_UNIT as f32;
    }
    (joints, weights)
}

fn cuts(lo: f32, hi: f32, axis: usize, boxes: &[Box3], band: f32) -> Vec<f32> {
    let mut out = vec![lo, hi];
    for b in boxes {
        let (min, max) = (b[0][axis] as f32, b[1][axis] as f32);
        for c in [min - band, min, max, max + band] {
            if c > lo && c < hi {
                out.push(c);
            }
        }
    }
    out.sort_by(f32::total_cmp);
    out.dedup();
    out
}

/// Classifies rigid gear, weapons, armor plates, shells, and held items that
/// stay pinned to a single parent joint (`weight = 1.0`) under skinned bending.
pub fn is_rigid_shape(shape: &str) -> bool {
    let bare = shape.strip_prefix("part-shape:").unwrap_or(shape);
    let lower = bare.to_ascii_lowercase();
    [
        "plate", "shell", "carapace", "shield", "blade", "sword", "axe", "spear",
        "bow", "staff", "weapon", "helm", "helmet", "armor", "armour", "gear",
        "tool", "clasp", "buckle", "rigid", "horn", "antler", "beak", "claw",
    ]
    .iter()
    .any(|token| lower == *token || lower.contains(token))
}

impl SkinnedMesh {
    pub fn new(vertices: Vec<SkinnedVertex>, indices: Vec<u32>, parts: Vec<PartId>) -> Self {
        let mut hash = Sha256::new();
        for part in &parts {
            hash.update(part.0.to_le_bytes());
        }
        hash.update(bytemuck::cast_slice(&vertices));
        hash.update(bytemuck::cast_slice(&indices));
        Self {
            vertices,
            indices,
            parts,
            key: hash.finalize().into(),
        }
    }

    pub fn build(
        skeleton: &Skeleton,
        mesh: &BodyMesh,
        settings: SkinSettings,
    ) -> Result<Self, SkinError> {
        Self::build_with_rigid(skeleton, mesh, settings, &BTreeSet::new())
    }

    /// Builds a 4-joint skinned voxel mesh where organic skeletal pairs blend
    /// across `settings.band` while parts in `rigid_parts` stay pinned to a
    /// single joint (`weight = 1.0`, zero bending).
    pub fn build_with_rigid(
        skeleton: &Skeleton,
        mesh: &BodyMesh,
        settings: SkinSettings,
        rigid_parts: &BTreeSet<PartId>,
    ) -> Result<Self, SkinError> {
        let band = settings.band;
        if !band.is_finite() || band < 0.0 {
            return Err(SkinError::Band);
        }
        if skeleton.len() != mesh.placements.len()
            || skeleton
                .joints
                .iter()
                .zip(&mesh.placements)
                .any(|(j, p)| j.part != p.part)
        {
            return Err(SkinError::Mismatch);
        }
        let mut quads: Vec<&[Quad]> = Vec::with_capacity(skeleton.len());
        for placement in &mesh.placements {
            let part = mesh
                .mesh_for(placement.volume)
                .ok_or(SkinError::MissingMesh {
                    part: placement.part,
                })?;
            quads.push(&part.quads);
        }
        let boxes: Vec<Option<Box3>> = mesh
            .placements
            .iter()
            .zip(&quads)
            .map(|(p, qs)| {
                bounds(
                    qs.iter()
                        .flat_map(Quad::corners)
                        .map(|c| to_body(p.pivot_at, p.pivot, p.yaw, c)),
                )
            })
            .collect();
        let children = skeleton.children();
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        for (i, placement) in mesh.placements.iter().enumerate() {
            let (at, pivot, yaw) = (placement.pivot_at, placement.pivot, placement.yaw);
            let self_rigid = rigid_parts.contains(&placement.part);
            let joined: Vec<(u16, Box3)> = if self_rigid {
                Vec::new()
            } else {
                skeleton.joints[i]
                    .parent
                    .into_iter()
                    .chain(children[i].iter().copied())
                    .filter(|&j| !rigid_parts.contains(&skeleton.joints[j].part))
                    .filter_map(|j| {
                        let [lo, hi] = boxes[j]?;
                        let local = bounds((0..8).map(|corner: u8| {
                            let pick = [0, 1, 2]
                                .map(|k| if corner >> k & 1 == 1 { hi[k] } else { lo[k] });
                            to_local(at, pivot, yaw, pick)
                        }))?;
                        Some((j as u16, local))
                    })
                    .collect()
            };
            let near: Vec<Box3> = joined.iter().map(|j| j.1).collect();
            let volume=mesh.mesh_for(mesh.placements[i].volume).and_then(|p|p.voxels.as_deref());
            for quad in quads[i] {
                let [u, v] = quad.plane_axes();
                let a = quad.origin;
                let us = cuts(
                    a[u] as f32,
                    (a[u] + quad.size[0] as i32) as f32,
                    u,
                    &near,
                    band,
                );
                let vs = cuts(
                    a[v] as f32,
                    (a[v] + quad.size[1] as i32) as f32,
                    v,
                    &near,
                    band,
                );
                let mut normal = [0i32; 3];
                normal[usize::from(quad.axis)] = if quad.positive { 1 } else { -1 };
                let normal = yaw.rotate(normal).map(|n| n as f32);
                let swing = super::skeleton::turn(yaw);
                let base = vertices.len() as u32;
                for &s in &vs {
                    for &r in &us {
                        let mut local = a.map(|c| c as f32);
                        local[u] = r;
                        local[v] = s;
                        let mut scores = vec![(i as u16, 1.0f32)];
                        if band > 0.0 {
                            for &(j, b) in &joined {
                                let d = distance(local, b);
                                if d < band {
                                    scores.push((j, 1.0 - d / band));
                                }
                            }
                        }
                        let (joints, weights) = quantize(scores);
                        let rel =
                            glam::Vec3::from_array([0, 1, 2].map(|k| local[k] - pivot[k] as f32));
                        let body = swing * rel + glam::Vec3::from_array(at.map(|c| c as f32));
                        vertices.push(SkinnedVertex {
                            position: body.to_array(),
                            local_ao: local_domain(volume,quad,local),
                            extent: volume.map_or([1;3],|v|v.size),
                            normal,
                            palette: u32::from(quad.material),
                            joints,
                            weights,
                        });
                    }
                }
                let row = us.len() as u32;
                for t in 0..vs.len() as u32 - 1 {
                    for s in 0..row - 1 {
                        let at = |ds: u32, dt: u32| base + (t + dt) * row + s + ds;
                        let corners = if quad.positive {
                            [at(0, 0), at(1, 0), at(1, 1), at(0, 1)]
                        } else {
                            [at(0, 0), at(0, 1), at(1, 1), at(1, 0)]
                        };
                        indices.extend([0, 1, 2, 0, 2, 3].map(|k| corners[k]));
                    }
                }
            }
        }
        let parts = skeleton.joints.iter().map(|j| j.part).collect();
        Ok(Self::new(vertices, indices, parts))
    }
}
