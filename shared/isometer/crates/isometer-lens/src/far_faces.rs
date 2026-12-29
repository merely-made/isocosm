#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use bytemuck::{Pod, Zeroable};
use isometer_render::shadow::{ShadowMap, shadow_layout, shadow_wgsl};
use modulus::{BRICK_EDGE, BrickProjectionRevision};
use crate::BrickMap as SharedBrickMap;

use crate::{
    BrickChange, BrickDiagnostics, BrickFrameInput, BrickRevision, BrickTraceError,
    tracer::{
        light,
        params::{TERRAIN_BASE, TERRAIN_ENTRIES, TraceParams, validates_change},
    },
};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
struct FarVertex {
    position: [f32; 3],
    normal_mat: u32,
}

struct CachedMesh {
    revision: BrickRevision,
    projection_revision: BrickProjectionRevision,
    origin: [i16; 3],
    slot_quads: Vec<Vec<FarVertex>>,
    vertex_count: u32,
    quad_count: usize,
    buffer: wgpu::Buffer,
    capacity_vertices: usize,
}

/// Cost-gated merged coplanar directional face prepass for stable coarse
/// horizon pages (Svet ADR-0095 / landscape plan §D / case 1467).
pub struct FarFacePass {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    params: wgpu::Buffer,
    bind: wgpu::BindGroup,
    mesh: Option<CachedMesh>,
    last_params: Option<TraceParams>,
    shadows: wgpu::BindGroup,
    unshadowed: wgpu::BindGroup,
}

impl FarFacePass {
    pub fn with_format(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("far faces layout"),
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
        let shader_source = format!(
            "{}\nconst TERRAIN_BASE = {TERRAIN_BASE}u;\nconst TERRAIN_ENTRIES = {TERRAIN_ENTRIES}u;\n{}{}{}",
            modulus::BRICK_DDA_WGSL,
            light::light_wgsl(),
            shadow_wgsl(1),
            concat!(
                include_str!("surface.wgsl"),
                "\n",
                include_str!("far_faces.wgsl")
            )
        );
        // Note: BRICK_DDA_WGSL declares bindings 0 and 1 in group 0 if unused,
        // so provide only BrickTraceSpace + brick_crossing instead of bindings!
        let _ = shader_source;
        let minimal_space_wgsl = r#"
struct BrickTraceSpace {
    world_min: vec4<f32>,
    pointer_extent: vec4<u32>,
    atlas_slots: vec4<u32>,
    pointer_base: vec4<u32>,
};
fn brick_crossing(origin: f32, direction: f32, voxel: i32) -> f32 {
    if (direction > 1e-6) { return (f32(voxel + 1) - origin) / direction; }
    if (direction < -1e-6) { return (f32(voxel) - origin) / direction; }
    return 1e30;
}
"#;
        let clean_source = format!(
            "{minimal_space_wgsl}\nconst TERRAIN_BASE = {TERRAIN_BASE}u;\nconst TERRAIN_ENTRIES = {TERRAIN_ENTRIES}u;\n{}{}{}",
            light::light_wgsl(),
            shadow_wgsl(1),
            concat!(
                include_str!("surface.wgsl"),
                "\n",
                include_str!("far_faces.wgsl")
            )
        );
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("far faces"),
            source: wgpu::ShaderSource::Wgsl(clean_source.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("far faces pipeline layout"),
            bind_group_layouts: &[Some(&layout), Some(&shadow_layout(&device))],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("far faces"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_far"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<FarVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Uint32,
                            offset: 12,
                            shader_location: 1,
                        },
                    ],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_far"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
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
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("far faces params"),
            size: size_of::<TraceParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("far faces bind"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        let unshadowed = ShadowMap::off(&device).in_cells().clone();
        Self {
            shadows: unshadowed.clone(),
            unshadowed,
            device,
            queue,
            pipeline,
            params,
            bind,
            mesh: None,
            last_params: None,
        }
    }

    pub fn set_shadows(&mut self, shadows: Option<&wgpu::BindGroup>) {
        self.shadows = shadows.unwrap_or(&self.unshadowed).clone();
    }

    /// Evaluates the ADR-0095 cost gate and, when merged faces win over
    /// fullscreen ray-marching for this coarse page, rasterizes them into
    /// `(target, depth)`. Returns `Ok(None)` when the cost gate selects
    /// hierarchical ray-marching instead.
    #[allow(clippy::too_many_arguments)]
    pub fn encode_if_cheaper(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        viewport: [u32; 2],
        input: BrickFrameInput<'_>,
    ) -> Result<Option<BrickDiagnostics>, BrickTraceError> {
        if input.clip_from_world.is_none() {
            return Err(BrickTraceError::MissingClipFromWorld);
        }
        let started = Instant::now();
        validates_change(input)?;
        if let BrickChange::Slots(slots) = input.change
            && slots.len() > 96
        {
            return Ok(None);
        }
        let mut diagnostics = BrickDiagnostics::default();
        self.ensure_mesh(input, &mut diagnostics);
        let Some(mesh) = &self.mesh else {
            return Ok(None);
        };
        let pixel_budget = ((viewport[0] as usize) * (viewport[1] as usize)).max(1);
        let quad_cap = (pixel_budget * 3 / 4).max(24_576);
        if mesh.quad_count > quad_cap {
            return Ok(None);
        }
        let params = TraceParams::from_input(input)?;
        if self.last_params != Some(params) {
            self.queue
                .write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
            diagnostics.uniform_upload_bytes += size_of::<TraceParams>() as u64;
            diagnostics.uniform_write_calls += 1;
            self.last_params = Some(params);
        }
        if mesh.vertex_count > 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("far faces prepass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadows, &[]);
            pass.set_vertex_buffer(0, mesh.buffer.slice(..));
            pass.draw(0..mesh.vertex_count, 0..1);
        }
        diagnostics.trace_passes = 1;
        diagnostics.cpu_prepare_us = started.elapsed().as_micros() as u64;
        Ok(Some(diagnostics))
    }

    fn ensure_mesh(&mut self, input: BrickFrameInput<'_>, diagnostics: &mut BrickDiagnostics) {
        let shared = input.map;
        let capacity = shared.capacity();
        let origin = shared.origin();
        let projection_changed = self
            .mesh
            .as_ref()
            .is_none_or(|m| m.projection_revision != input.map.projection_revision() || m.origin != origin || m.slot_quads.len() != capacity + 1);
        let full = projection_changed || matches!(input.change, BrickChange::Full);
        if let Some(mesh) = &self.mesh
            && mesh.revision == input.revision
            && !full
        {
            diagnostics.map_revision_unchanged = true;
            return;
        }
        let [sx, sy, sz] = shared.pointer_extent();
        let mut slot_coords = vec![None; capacity + 1];
        for bz in 0..sz {
            for by in 0..sy {
                for bx in 0..sx {
                    if let Some(slot) = shared.pointer_at([bx, by, bz])
                        && slot > 0
                        && (slot as usize) <= capacity
                    {
                        slot_coords[slot as usize] = Some([
                            i32::from(origin[0]) + bx as i32,
                            i32::from(origin[1]) + by as i32,
                            i32::from(origin[2]) + bz as i32,
                        ]);
                    }
                }
            }
        }

        let mut slot_quads = if full {
            let mut all = vec![Vec::new(); capacity + 1];
            for slot in 1..=capacity {
                if let Some(brick_key) = slot_coords[slot] {
                    all[slot] = merge_brick_faces(shared, brick_key);
                }
            }
            all
        } else {
            let mut prev = std::mem::take(&mut self.mesh.as_mut().expect("mesh").slot_quads);
            if let BrickChange::Slots(slots) = input.change {
                diagnostics.changed_slots_declared = slots.len();
                let mut dirty = std::collections::BTreeSet::new();
                for &slot in slots {
                    dirty.insert(slot as usize);
                    if let Some(coord) = shared.pointer_coord(slot) {
                        for [dx, dy, dz] in [
                            [1i32, 0, 0],
                            [-1, 0, 0],
                            [0, 1, 0],
                            [0, -1, 0],
                            [0, 0, 1],
                            [0, 0, -1],
                        ] {
                            let n = [
                                coord[0] as i32 + dx,
                                coord[1] as i32 + dy,
                                coord[2] as i32 + dz,
                            ];
                            if n.iter().all(|&v| v >= 0)
                                && let Some(ns) = shared.pointer_at(n.map(|v| v as u32))
                                && ns > 0
                            {
                                dirty.insert(ns as usize);
                            }
                        }
                    }
                }
                for slot in dirty {
                    if slot < prev.len() {
                        prev[slot] = slot_coords[slot]
                            .map(|k| merge_brick_faces(shared, k))
                            .unwrap_or_default();
                    }
                }
            }
            prev
        };

        let total_vertices: usize = slot_quads.iter().map(Vec::len).sum();
        let mut vertices = Vec::with_capacity(total_vertices);
        for v in &slot_quads {
            vertices.extend_from_slice(v);
        }
        let quad_count = total_vertices / 6;

        let need_alloc = self
            .mesh
            .as_ref()
            .is_none_or(|m| m.capacity_vertices < vertices.len().max(6));
        let (buffer, capacity_vertices) = if need_alloc {
            let cap = vertices.len().max(1536).next_power_of_two();
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("far faces vertices"),
                size: (cap * size_of::<FarVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            diagnostics.resource_creations += 1;
            (buf, cap)
        } else {
            let prev = self.mesh.take().expect("mesh");
            (prev.buffer, prev.capacity_vertices)
        };

        if !vertices.is_empty() {
            let bytes = bytemuck::cast_slice(&vertices);
            self.queue.write_buffer(&buffer, 0, bytes);
            diagnostics.brick_upload_bytes += bytes.len() as u64;
        }
        let _ = &mut slot_quads;
        self.mesh = Some(CachedMesh {
            revision: input.revision,
            projection_revision: input.map.projection_revision(),
            origin,
            slot_quads,
            vertex_count: vertices.len() as u32,
            quad_count,
            buffer,
            capacity_vertices,
        });
    }
}

fn merge_brick_faces(map: &SharedBrickMap, brick_key: [i32; 3]) -> Vec<FarVertex> {
    let edge = BRICK_EDGE as i32;
    let base = brick_key.map(|k| k * edge);
    let mut out = Vec::new();
    // 6 faces: 0=+X, 1=-X, 2=+Y, 3=-Y, 4=+Z, 5=-Z
    let faces: [(u32, usize, i32, usize, usize, bool); 6] = [
        (0, 0, 1, 2, 1, false),
        (1, 0, -1, 2, 1, true),
        (2, 1, 1, 0, 2, false),
        (3, 1, -1, 0, 2, true),
        (4, 2, 1, 0, 1, true),
        (5, 2, -1, 0, 1, false),
    ];
    for (face_id, w_axis, dir, u_axis, v_axis, flip) in faces {
        for w in 0..edge {
            let mut mask = [[0u8; 8]; 8];
            let mut any = false;
            for v in 0..edge {
                for u in 0..edge {
                    let mut p = base;
                    p[w_axis] += w;
                    p[u_axis] += u;
                    p[v_axis] += v;
                    let m = map.material_at(p);
                    if m == 0 {
                        continue;
                    }
                    let mut n = p;
                    n[w_axis] += dir;
                    if map.material_at(n) == 0 && !map.missing(n.map(|v|v.div_euclid(8))) {
                        mask[v as usize][u as usize] = m;
                        any = true;
                    }
                }
            }
            if !any {
                continue;
            }
            for v in 0..8usize {
                for u in 0..8usize {
                    let m = mask[v][u];
                    if m == 0 {
                        continue;
                    }
                    let mut du = 1usize;
                    while u + du < 8 && mask[v][u + du] == m {
                        du += 1;
                    }
                    let mut dv = 1usize;
                    'rows: while v + dv < 8 {
                        for k in 0..du {
                            if mask[v + dv][u + k] != m {
                                break 'rows;
                            }
                        }
                        dv += 1;
                    }
                    for rv in 0..dv {
                        for ru in 0..du {
                            mask[v + rv][u + ru] = 0;
                        }
                    }
                    let plane_w = base[w_axis] + w + i32::from(dir > 0);
                    let u0 = (base[u_axis] + u as i32) as f32;
                    let u1 = (base[u_axis] + (u + du) as i32) as f32;
                    let v0 = (base[v_axis] + v as i32) as f32;
                    let v1 = (base[v_axis] + (v + dv) as i32) as f32;
                    let mk = |uu: f32, vv: f32| {
                        let mut pos = [0.0f32; 3];
                        pos[w_axis] = plane_w as f32;
                        pos[u_axis] = uu;
                        pos[v_axis] = vv;
                        FarVertex {
                            position: pos,
                            normal_mat: face_id | (u32::from(m) << 8),
                        }
                    };
                    let (p00, p10, p11, p01) = (mk(u0, v0), mk(u1, v0), mk(u1, v1), mk(u0, v1));
                    if flip {
                        out.extend_from_slice(&[p00, p01, p11, p00, p11, p10]);
                    } else {
                        out.extend_from_slice(&[p00, p10, p11, p00, p11, p01]);
                    }
                }
            }
        }
    }
    out
}
