// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The glTF writer (Bodies 2, case 26): the skinned mesh, its joints at rest
//! and its clips, from the same buffers the pass draws, as one binary glTF
//! file. Nothing renders it here; it is the body's interchange form.

use serde_json::{Value, json};

use super::{Clip, JointPose, Skeleton, SkinError, SkinnedMesh};
use crate::geometry::material_colour;

const FLOAT: u32 = 5126;
const UNSIGNED_SHORT: u32 = 5123;
const UNSIGNED_INT: u32 = 5125;
const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;

#[derive(Default)]
struct Bin {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Bin {
    /// Appends `data` as its own view, 4-aligned, and an accessor over it.
    fn push(&mut self, data: &[u8], target: Option<u32>, mut accessor: Value) -> usize {
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        let mut view = json!({
            "buffer": 0,
            "byteOffset": self.bytes.len(),
            "byteLength": data.len(),
        });
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.bytes.extend_from_slice(data);
        self.views.push(view);
        accessor["bufferView"] = json!(self.views.len() - 1);
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }

    fn floats(&mut self, values: &[f32], kind: &str, width: usize, target: Option<u32>) -> usize {
        self.push(
            bytemuck::cast_slice(values),
            target,
            json!({"componentType": FLOAT, "count": values.len() / width, "type": kind}),
        )
    }
}

fn extent(values: &[[f32; 3]]) -> (Vec<f32>, Vec<f32>) {
    let mut lo = vec![f32::INFINITY; 3];
    let mut hi = vec![f32::NEG_INFINITY; 3];
    for v in values {
        for k in 0..3 {
            lo[k] = lo[k].min(v[k]);
            hi[k] = hi[k].max(v[k]);
        }
    }
    (lo, hi)
}

fn node(pose: &JointPose, children: &[usize]) -> Value {
    let mut node = json!({
        "translation": pose.translation,
        "rotation": pose.rotation,
        "scale": pose.scale,
    });
    if !children.is_empty() {
        node["children"] = json!(children);
    }
    node
}

/// Writes `mesh` over `skeleton`, with each named clip as an animation of a
/// linear sampler per joint and path, as one binary glTF file. Node `i` is
/// joint `i`; the node after the joints holds the mesh.
pub fn glb(
    skeleton: &Skeleton,
    mesh: &SkinnedMesh,
    clips: &[(&str, &Clip)],
) -> Result<Vec<u8>, SkinError> {
    if mesh.parts.len() != skeleton.len()
        || mesh
            .parts
            .iter()
            .zip(&skeleton.joints)
            .any(|(p, j)| *p != j.part)
        || mesh.vertices.is_empty()
    {
        return Err(SkinError::Mismatch);
    }
    for (_, clip) in clips {
        if clip.times.is_empty() || clip.poses.len() != clip.times.len() {
            return Err(SkinError::Times);
        }
        for pose in &clip.poses {
            pose.frames(skeleton)?;
        }
    }
    let mut bin = Bin::default();
    let positions: Vec<[f32; 3]> = mesh.vertices.iter().map(|v| v.position).collect();
    let (lo, hi) = extent(&positions);
    let position = bin.push(
        bytemuck::cast_slice(&positions),
        Some(ARRAY_BUFFER),
        json!({"componentType": FLOAT, "count": positions.len(), "type": "VEC3", "min": lo, "max": hi}),
    );
    let flat = |f: &dyn Fn(&super::SkinnedVertex) -> Vec<f32>| -> Vec<f32> {
        mesh.vertices.iter().flat_map(f).collect()
    };
    let normal = bin.floats(&flat(&|v| v.normal.to_vec()), "VEC3", 3, Some(ARRAY_BUFFER));
    let colour = bin.floats(
        &flat(&|v| material_colour(v.palette as u8).to_vec()),
        "VEC3",
        3,
        Some(ARRAY_BUFFER),
    );
    let palette = bin.floats(
        &flat(&|v| vec![v.palette as f32]),
        "SCALAR",
        1,
        Some(ARRAY_BUFFER),
    );
    let joints: Vec<u16> = mesh.vertices.iter().flat_map(|v| v.joints).collect();
    let joints = bin.push(
        bytemuck::cast_slice(&joints),
        Some(ARRAY_BUFFER),
        json!({"componentType": UNSIGNED_SHORT, "count": mesh.vertices.len(), "type": "VEC4"}),
    );
    let weights = bin.floats(
        &flat(&|v| v.weights.to_vec()),
        "VEC4",
        4,
        Some(ARRAY_BUFFER),
    );
    let indices = bin.push(
        bytemuck::cast_slice(&mesh.indices),
        Some(ELEMENT_ARRAY_BUFFER),
        json!({"componentType": UNSIGNED_INT, "count": mesh.indices.len(), "type": "SCALAR"}),
    );
    let binds: Vec<f32> = skeleton
        .inverse_binds()
        .iter()
        .flat_map(|m| m.to_cols_array())
        .collect();
    let binds = bin.floats(&binds, "MAT4", 16, None);

    let children = skeleton.children();
    let rest = super::Pose::rest(skeleton).nodes(skeleton);
    let mut nodes: Vec<Value> = rest
        .iter()
        .zip(&children)
        .map(|(p, c)| node(p, c))
        .collect();
    nodes.push(json!({"mesh": 0, "skin": 0}));
    let roots: Vec<usize> = (0..skeleton.len())
        .filter(|&i| skeleton.joints[i].parent.is_none())
        .collect();
    let mut skin = json!({
        "joints": (0..skeleton.len()).collect::<Vec<_>>(),
        "inverseBindMatrices": binds,
    });
    if let [root] = roots[..] {
        skin["skeleton"] = json!(root);
    }

    let mut animations = Vec::new();
    for (name, clip) in clips {
        let lo = clip.times[0];
        let hi = clip.times[clip.times.len() - 1];
        let input = bin.push(
            bytemuck::cast_slice(&clip.times),
            None,
            json!({"componentType": FLOAT, "count": clip.times.len(), "type": "SCALAR", "min": [lo], "max": [hi]}),
        );
        let sampled: Vec<Vec<JointPose>> = clip.poses.iter().map(|p| p.nodes(skeleton)).collect();
        let (mut samplers, mut channels) = (Vec::new(), Vec::new());
        for joint in 0..skeleton.len() {
            for (path, kind, width) in [
                ("translation", "VEC3", 3),
                ("rotation", "VEC4", 4),
                ("scale", "VEC3", 3),
            ] {
                let values: Vec<f32> = sampled
                    .iter()
                    .flat_map(|nodes| {
                        let n = &nodes[joint];
                        match path {
                            "translation" => n.translation.to_vec(),
                            "rotation" => n.rotation.to_vec(),
                            _ => n.scale.to_vec(),
                        }
                    })
                    .collect();
                let output = bin.floats(&values, kind, width, None);
                channels.push(
                    json!({"sampler": samplers.len(), "target": {"node": joint, "path": path}}),
                );
                samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
            }
        }
        animations.push(json!({"name": name, "samplers": samplers, "channels": channels}));
    }

    bin.bytes.resize(bin.bytes.len().next_multiple_of(4), 0);
    let mut scene_nodes = vec![skeleton.len()];
    scene_nodes.extend(&roots);
    let mut document = json!({
        "asset": {"version": "2.0", "generator": "isometer-render skinned"},
        "scene": 0,
        "scenes": [{"nodes": scene_nodes}],
        "nodes": nodes,
        "meshes": [{"primitives": [{
            "attributes": {
                "POSITION": position,
                "NORMAL": normal,
                "COLOR_0": colour,
                "_PALETTE": palette,
                "JOINTS_0": joints,
                "WEIGHTS_0": weights,
            },
            "indices": indices,
            "mode": 4,
        }]}],
        "skins": [skin],
        "buffers": [{"byteLength": bin.bytes.len()}],
        "bufferViews": bin.views,
        "accessors": bin.accessors,
    });
    if !animations.is_empty() {
        document["animations"] = json!(animations);
    }
    let mut text = serde_json::to_vec(&document).expect("a JSON value always serializes");
    text.resize(text.len().next_multiple_of(4), b' ');
    let total = 12 + 8 + text.len() + 8 + bin.bytes.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&text);
    out.extend_from_slice(&(bin.bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin.bytes);
    Ok(out)
}
