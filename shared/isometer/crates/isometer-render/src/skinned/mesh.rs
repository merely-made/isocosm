// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! One mesh from the part tree. Each placement's greedy quads go to body space
//! at rest; a quad is cut where a joined part's blend band starts and ends,
//! so the band bends across its own width and not the whole face; and each
//! vertex takes its own part and every joined part within the band.

use bytemuck::{Pod, Zeroable};
use isometer_core::{PartId, Yaw};
use isometer_mesh::{BodyMesh, Quad};
use sha2::{Digest, Sha256};

use super::{Skeleton, SkinError, SkinSettings, WEIGHT_UNIT};

/// One vertex at rest, in body space.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct SkinnedVertex {
    pub position: [f32; 3],
    /// The face's unit normal, body space.
    pub normal: [f32; 3],
    /// The voxel's material: its colour table index.
    pub palette: u32,
    /// Joint indices; the first is the vertex's own part.
    pub joints: [u16; 4],
    /// Whole multiples of `1 / WEIGHT_UNIT` that add to exactly one; a slot
    /// past the vertex's joints weighs zero and names joint 0.
    pub weights: [f32; 4],
}

/// A body's skinned geometry, indexed triangles over [`Skeleton::of`]'s
/// joints.
#[derive(Clone, Debug, PartialEq)]
pub struct SkinnedMesh {
    pub vertices: Vec<SkinnedVertex>,
    pub indices: Vec<u32>,
    /// The part of each joint, in joint order.
    pub parts: Vec<PartId>,
    /// SHA-256 of the parts, vertices and indices: the pass's cache key.
    pub key: [u8; 32],
}

fn inverse(yaw: Yaw) -> Yaw {
    match yaw {
        Yaw::Zero => Yaw::Zero,
        Yaw::Quarter => Yaw::ThreeQuarter,
        Yaw::Half => Yaw::Half,
        Yaw::ThreeQuarter => Yaw::Quarter,
    }
}

/// Body space from a part's voxel space, in integers.
fn to_body(at: [i32; 3], pivot: [i32; 3], yaw: Yaw, local: [i32; 3]) -> [i32; 3] {
    let swung = yaw.rotate([0, 1, 2].map(|k| local[k] - pivot[k]));
    [0, 1, 2].map(|k| at[k] + swung[k])
}

/// A part's voxel space from body space, in integers.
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

/// Splits `scores` (joint, raw weight; own part first at 1) into at most
/// four weights in whole `1 / WEIGHT_UNIT`s that sum to `WEIGHT_UNIT`: the
/// largest raw weights are kept, then rounded down, and the remainder goes
/// one unit at a time to the largest fractions, earlier joints first on a
/// tie.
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

/// The cuts of `[lo, hi]` along one axis by each box's band edges and faces.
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

impl SkinnedMesh {
    /// A mesh over `parts`' joints from vertices and triangles a host built
    /// itself, keyed by their content.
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

    /// Weights `mesh`'s placements over `skeleton`, which must be
    /// [`Skeleton::of`] the same mesh.
    pub fn build(
        skeleton: &Skeleton,
        mesh: &BodyMesh,
        settings: SkinSettings,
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
        // Each part's surface box in body space, from its quads' corners.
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
            // Joined parts' boxes in this part's voxel space.
            let joined: Vec<(u16, Box3)> = skeleton.joints[i]
                .parent
                .into_iter()
                .chain(children[i].iter().copied())
                .filter_map(|j| {
                    let [lo, hi] = boxes[j]?;
                    let local = bounds((0..8).map(|corner: u8| {
                        let pick =
                            [0, 1, 2].map(|k| if corner >> k & 1 == 1 { hi[k] } else { lo[k] });
                        to_local(at, pivot, yaw, pick)
                    }))?;
                    Some((j as u16, local))
                })
                .collect();
            let near: Vec<Box3> = joined.iter().map(|j| j.1).collect();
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
