// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The skinned rung inside the live body pass (hunks plan H11): one cached
//! mesh per [`SkinnedMesh`] key, and per body one uniform slot holding its
//! world matrix, lanes and bones, bound by dynamic offset. It shares the
//! pass's frame (light block and slab), colour tables, depth and fragment
//! stage.

use super::*;
use crate::skinned::{Bone, MAX_JOINTS, SkinnedMesh, SkinnedVertex};
use isometer_core::Yaw;

/// A skinned body's mesh and its bones this frame, from
/// [`crate::skinned::Pose::bones`] over the skeleton the mesh was built on.
#[derive(Clone, Copy, Debug)]
pub struct SkinnedPose<'a> {
    pub mesh: &'a SkinnedMesh,
    pub bones: &'a [Bone],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BoneRecord {
    rows: Bone,
    tint: [f32; 4],
    expression: [f32; 4],
    expression_tail: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SlotHead {
    model: [[f32; 4]; 4],
    lanes: [f32; 4],
}

const SLOT: usize = size_of::<SlotHead>() + MAX_JOINTS * size_of::<BoneRecord>();
const STRIDE: usize = SLOT.next_multiple_of(256);

const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: size_of::<SkinnedVertex>() as wgpu::BufferAddress,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Uint32,
        3 => Uint16x4,
        4 => Float32x4,
    ],
};

struct CachedSkin {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
    last_used: u64,
}

/// One recorded skinned draw.
pub(super) struct SkinDraw {
    key: [u8; 32],
    slot: u32,
    palette: u32,
}

pub(super) struct SkinGpu {
    pipeline: wgpu::RenderPipeline,
    frame_group: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    fallback: wgpu::Buffer,
    slots: wgpu::Buffer,
    capacity: usize,
    group: wgpu::BindGroup,
    meshes: BTreeMap<[u8; 32], CachedSkin>,
}

fn uniform_entry(binding: u32, dynamic: bool, size: usize) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: wgpu::BufferSize::new(size as u64),
        },
        count: None,
    }
}

impl SkinGpu {
    pub(super) fn new(
        device: &wgpu::Device,
        colour_format: wgpu::TextureFormat,
        frame_buffer: &wgpu::Buffer,
        palette_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("live body skinned"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    &crate::light::light_wgsl(),
                    &crate::shadow::shadow_wgsl(super::SHADOW_GROUP),
                    &format!("const SKIN_JOINTS: u32 = {MAX_JOINTS}u;\n"),
                    include_str!("../ordered_dither.wgsl"),
                    include_str!("../body_shade.wgsl"),
                    include_str!("../live_body.wgsl"),
                    include_str!("../skinned.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("live body skinned frame layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let frame_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("live body skinned frame"),
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buffer.as_entire_binding(),
            }],
        });
        let table = PALETTE_ENTRIES * 16;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("live body skin layout"),
            entries: &[uniform_entry(0, true, SLOT), uniform_entry(1, false, table)],
        });
        let colours: Vec<[f32; 4]> = (0..PALETTE_ENTRIES)
            .map(|m| {
                let [r, g, b] = crate::geometry::material_colour(m as u8);
                [r, g, b, 1.0]
            })
            .collect();
        let fallback = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("live body skin fallback colours"),
            contents: bytemuck::cast_slice(&colours),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("live body skinned layout"),
            bind_group_layouts: &[Some(&frame_layout), Some(palette_layout), Some(&layout), Some(&crate::shadow::shadow_layout(device))],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("live body skinned pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_skin"),
                buffers: &[Some(LAYOUT)],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: colour_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let (slots, group) = Self::slots(device, &layout, &fallback, 1);
        Self {
            pipeline,
            frame_group,
            layout,
            fallback,
            slots,
            capacity: 1,
            group,
            meshes: BTreeMap::new(),
        }
    }

    fn slots(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        fallback: &wgpu::Buffer,
        capacity: usize,
    ) -> (wgpu::Buffer, wgpu::BindGroup) {
        let slots = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("live body skin slots"),
            size: (capacity * STRIDE) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("live body skin slots"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &slots,
                        offset: 0,
                        size: wgpu::BufferSize::new(SLOT as u64),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: fallback.as_entire_binding(),
                },
            ],
        });
        (slots, group)
    }

    /// Caches each skinned body's mesh and writes its slot; returns the
    /// draws in body order.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        write: &mut impl FnMut(&wgpu::Buffer, u64, &[u8]),
        bodies: &[LiveBody<'_>],
        palettes: &[u32],
        lanes: &[[f32; 2]],
        clock: u64,
        limit: usize,
        stats: &mut BodyDrawStats,
    ) -> Vec<SkinDraw> {
        let skinned: Vec<usize> = (0..bodies.len())
            .filter(|&i| bodies[i].skin.is_some())
            .collect();
        if skinned.is_empty() {
            return Vec::new();
        }
        if skinned.len() > self.capacity {
            self.capacity = skinned.len().next_power_of_two();
            (self.slots, self.group) =
                Self::slots(device, &self.layout, &self.fallback, self.capacity);
        }
        let mut bytes = vec![0u8; skinned.len() * STRIDE];
        let mut draws = Vec::with_capacity(skinned.len());
        for (slot, &index) in skinned.iter().enumerate() {
            let body = bodies[index];
            let skin = body.skin.expect("filtered to skinned bodies");
            self.cache(device, skin.mesh, clock, limit, stats);
            let head = SlotHead {
                model: model_matrix(body, Yaw::Zero, [0; 3], [0; 3]).to_cols_array_2d(),
                lanes: [lanes[index][0], lanes[index][1], 0.0, 0.0],
            };
            let at = slot * STRIDE;
            bytes[at..at + size_of::<SlotHead>()].copy_from_slice(bytemuck::bytes_of(&head));
            for (joint, (rows, part)) in skin.bones.iter().zip(&skin.mesh.parts).enumerate() {
                let look = part_appearance(body, *part);
                let record = BoneRecord {
                    rows: *rows,
                    tint: look.tint,
                    expression: look.expression,
                    expression_tail: look.expression_tail,
                };
                let start = at + size_of::<SlotHead>() + joint * size_of::<BoneRecord>();
                bytes[start..start + size_of::<BoneRecord>()]
                    .copy_from_slice(bytemuck::bytes_of(&record));
            }
            draws.push(SkinDraw {
                key: skin.mesh.key,
                slot: slot as u32,
                palette: palettes[index],
            });
            stats.skinned += 1;
        }
        write(&self.slots, 0, &bytes);
        stats.instance_upload_bytes += bytes.len();
        draws
    }

    fn cache(
        &mut self,
        device: &wgpu::Device,
        mesh: &SkinnedMesh,
        clock: u64,
        limit: usize,
        stats: &mut BodyDrawStats,
    ) {
        if let Some(cached) = self.meshes.get_mut(&mesh.key) {
            cached.last_used = clock;
            return;
        }
        while self.meshes.len() >= limit.max(1) {
            let oldest = self
                .meshes
                .iter()
                .min_by_key(|(_, m)| m.last_used)
                .map(|(key, _)| *key)
                .expect("nonempty over capacity");
            self.meshes.remove(&oldest);
            stats.evictions += 1;
        }
        // An empty mesh still holds a buffer; it records no draw.
        let init = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: if contents.is_empty() {
                    &[0; 64]
                } else {
                    contents
                },
                usage,
            })
        };
        let vertices = init(
            "live body skinned vertices",
            bytemuck::cast_slice(&mesh.vertices),
            wgpu::BufferUsages::VERTEX,
        );
        let indices = init(
            "live body skinned indices",
            bytemuck::cast_slice(&mesh.indices),
            wgpu::BufferUsages::INDEX,
        );
        stats.mesh_builds += 1;
        stats.mesh_uploads += 1;
        stats.mesh_upload_bytes +=
            size_of_val(mesh.vertices.as_slice()) + size_of_val(mesh.indices.as_slice());
        stats.static_vertices_uploaded += mesh.vertices.len();
        self.meshes.insert(
            mesh.key,
            CachedSkin {
                vertices,
                indices,
                count: mesh.indices.len() as u32,
                last_used: clock,
            },
        );
    }

    pub(super) fn record(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        palettes: &wgpu::BindGroup,
        draws: &[SkinDraw],
    ) -> usize {
        if draws.is_empty() {
            return 0;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.frame_group, &[]);
        let mut recorded = 0;
        for draw in draws {
            let Some(mesh) = self.meshes.get(&draw.key) else {
                continue;
            };
            if mesh.count == 0 {
                continue;
            }
            pass.set_bind_group(1, palettes, &[PaletteTable::offset(draw.palette)]);
            pass.set_bind_group(2, &self.group, &[draw.slot * STRIDE as u32]);
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.count, 0, 0..1);
            recorded += 1;
        }
        recorded
    }
}

/// A skinned body's bones must be one per joint of its mesh, finite. A
/// vertex naming a joint past them reads a zeroed bone.
pub(super) fn valid_skin(skin: Option<SkinnedPose<'_>>) -> bool {
    skin.is_none_or(|s| {
        s.bones.len() == s.mesh.parts.len()
            && s.bones.len() <= MAX_JOINTS
            && s.bones.iter().flatten().flatten().all(|v| v.is_finite())
    })
}

#[cfg(test)]
#[path = "skin_tests.rs"]
mod tests;
