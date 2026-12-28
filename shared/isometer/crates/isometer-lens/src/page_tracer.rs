#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use std::sync::Arc;

use isometer_render::shadow::{ShadowMap, shadow_layout, shadow_wgsl};
use modulus::{
    BrickMap as SharedBrickMap, BrickProjectionRevision, PAGE_DDA_WGSL,
    pages::{Cells, Directory, Limits, Pages},
};

use crate::{
    ATLAS_BUDGET_BYTES, BrickChange, BrickDiagnostics, BrickFrameInput, BrickRevision,
    BrickTraceError, FRAME_FORMAT, MAX_ROSTER, MAX_ROSTER_CAPSULES,
    tracer::{
        light,
        params::{
            ROSTER_BUFFER_BYTES, ROSTER_HEADER_BYTES, RosterPose, TERRAIN_BASE, TERRAIN_ENTRIES,
            TraceParams, validates_change, validates_pose,
        },
    },
};

struct ResidentPages {
    pointer_extent: [u32; 3],
    atlas_extent: [u32; 3],
    revision: BrickRevision,
    projection_revision: BrickProjectionRevision,
    slot_cells: Vec<Option<Box<Cells>>>,
    pages: Arc<Pages>,
    buffer: wgpu::Buffer,
    capacity_bytes: u64,
    bind: wgpu::BindGroup,
}

/// Hierarchical terrain ray-marcher over `modulus::pages` (`PAGE_DDA_WGSL`:
/// `Empty`, `Uniform`, `Packed` with 64-bit `2x2x2` occupancy masks, and
/// `Dense` with 8-bit `4x4x4` octant masks) bounded by a body + far-face
/// depth/colour prepass (cases 1466 to 1468).
pub struct PageTracer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    depth_pipeline: wgpu::RenderPipeline,
    hits_pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    prepass_layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
    roster: wgpu::Buffer,
    resident: Option<ResidentPages>,
    cached_prepass: Option<(wgpu::Texture, wgpu::Texture, wgpu::BindGroup)>,
    empty_prepass: wgpu::BindGroup,
    pending_resource_creations: u32,
    last_diagnostics: Option<BrickDiagnostics>,
    last_params: Option<TraceParams>,
    last_roster: Vec<RosterPose>,
    shadows: wgpu::BindGroup,
    unshadowed: wgpu::BindGroup,
}

impl PageTracer {
    pub fn with_format(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let storage = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let uniform = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("page tracer layout"),
            entries: &[storage(0), uniform(2), uniform(3)],
        });
        let prepass_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("page tracer prepass layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let shader_source = format!(
            "{PAGE_DDA_WGSL}\nconst ROSTER_MEMBERS = {MAX_ROSTER};\nconst ROSTER_PAIRS = {};\n\
             const TERRAIN_BASE = {TERRAIN_BASE}u;\nconst TERRAIN_ENTRIES = {TERRAIN_ENTRIES}u;\n{}{}{}",
            MAX_ROSTER_CAPSULES * 2,
            light::light_wgsl(),
            shadow_wgsl(1),
            concat!(
                include_str!("prepass_tex.wgsl"),
                "\n",
                include_str!("surface.wgsl"),
                "\n",
                include_str!("tracer.wgsl"),
                "\n",
                include_str!("tracer_roster.wgsl")
            )
        );
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("page tracer"),
            source: wgpu::ShaderSource::Wgsl(shader_source.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("page tracer"),
            bind_group_layouts: &[
                Some(&layout),
                Some(&shadow_layout(&device)),
                Some(&prepass_layout),
            ],
            immediate_size: 0,
        });
        let make_pipeline = |entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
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
            })
        };
        let depth_pipeline = make_pipeline("fs_depth");
        let hits_pipeline = make_pipeline("fs_depth_hits");
        let uniform_buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let params = uniform_buffer("page tracer params", size_of::<TraceParams>() as u64);
        let roster = uniform_buffer("page tracer roster", ROSTER_BUFFER_BYTES);
        let empty_prepass = create_empty_prepass(&device, &queue, &prepass_layout);
        let unshadowed = ShadowMap::off(&device).in_cells().clone();
        Self {
            shadows: unshadowed.clone(),
            unshadowed,
            device,
            queue,
            format,
            depth_pipeline,
            hits_pipeline,
            layout,
            prepass_layout,
            params,
            roster,
            resident: None,
            cached_prepass: None,
            empty_prepass,
            pending_resource_creations: 2,
            last_diagnostics: None,
            last_params: None,
            last_roster: Vec::new(),
        }
    }

    pub fn set_shadows(&mut self, shadows: Option<&wgpu::BindGroup>) {
        self.shadows = shadows.unwrap_or(&self.unshadowed).clone();
    }

    pub fn last_diagnostics(&self) -> Option<BrickDiagnostics> {
        self.last_diagnostics
    }

    pub fn invalidate_prepass(&mut self) {
        self.cached_prepass = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn encode_with_prepass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        prepass: Option<(&wgpu::Texture, &wgpu::TextureView, &wgpu::Texture, &wgpu::TextureView)>,
        hits_only: bool,
        input: BrickFrameInput<'_>,
    ) -> Result<BrickDiagnostics, BrickTraceError> {
        if input.clip_from_world.is_none() {
            return Err(BrickTraceError::MissingClipFromWorld);
        }
        let mut diagnostics = self.prepare_frame(input)?;
        let prepass_bind = if let Some((col_tex, col_view, dep_tex, dep_view)) = prepass {
            let matches = self
                .cached_prepass
                .as_ref()
                .is_some_and(|(c, d, _)| c == col_tex && d == dep_tex);
            if !matches {
                let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("page tracer prepass"),
                    layout: &self.prepass_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(col_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(dep_view),
                        },
                    ],
                });
                self.cached_prepass = Some((col_tex.clone(), dep_tex.clone(), bind));
            }
            &self.cached_prepass.as_ref().expect("cached").2
        } else {
            &self.empty_prepass
        };
        let bind = &self.resident.as_ref().expect("pages ensured").bind;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("page trace depth join"),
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
        pass.set_pipeline(if hits_only {
            &self.hits_pipeline
        } else {
            &self.depth_pipeline
        });
        pass.set_bind_group(0, bind, &[]);
        pass.set_bind_group(1, &self.shadows, &[]);
        pass.set_bind_group(2, prepass_bind, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        diagnostics.trace_passes = 1;
        let _ = self.format;
        self.last_diagnostics = Some(diagnostics);
        Ok(diagnostics)
    }

    fn prepare_frame(
        &mut self,
        input: BrickFrameInput<'_>,
    ) -> Result<BrickDiagnostics, BrickTraceError> {
        let started = Instant::now();
        validates_pose(input)?;
        validates_change(input)?;
        let mut diagnostics = BrickDiagnostics {
            resource_creations: std::mem::take(&mut self.pending_resource_creations),
            ..Default::default()
        };
        self.ensure_pages(input, &mut diagnostics);
        let mut params = TraceParams::from_input(input)?;
        if let Some(resident) = &self.resident {
            params.space = resident.pages.space(input.map.origin(), 0);
        }
        if self.last_params != Some(params) {
            self.queue
                .write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
            diagnostics.uniform_upload_bytes += size_of::<TraceParams>() as u64;
            diagnostics.uniform_write_calls += 1;
            self.last_params = Some(params);
        }
        self.write_roster(input, &mut diagnostics);
        diagnostics.cpu_prepare_us = started.elapsed().as_micros() as u64;
        Ok(diagnostics)
    }

    fn ensure_pages(&mut self, input: BrickFrameInput<'_>, diagnostics: &mut BrickDiagnostics) {
        let shared = input.map;
        let capacity = shared.capacity();
        let shape_recreated = self.resident.as_ref().is_none_or(|r| {
            r.pointer_extent != shared.pointer_extent()
                || r.atlas_extent != shared.atlas_extent()
                || r.slot_cells.len() != capacity + 1
        });
        let full = shape_recreated || matches!(input.change, BrickChange::Full);
        let projection_changed = self
            .resident
            .as_ref()
            .is_none_or(|r| r.projection_revision != input.map.projection_revision());
        if let Some(resident) = &self.resident
            && resident.revision == input.revision
            && !projection_changed
            && !full
        {
            diagnostics.map_revision_unchanged = true;
            return;
        }
        diagnostics.map_recreated = shape_recreated;
        diagnostics.projection_replaced = projection_changed && !shape_recreated;
        diagnostics.full_map_upload = full;

        let mut slot_cells = if full {
            let mut all = vec![None; capacity + 1];
            for slot in 1..=capacity as u32 {
                all[slot as usize] = extract_slot_yzx(shared, slot);
            }
            all
        } else {
            let mut prev = std::mem::take(
                &mut self
                    .resident
                    .as_mut()
                    .expect("resident checked above")
                    .slot_cells,
            );
            if let BrickChange::Slots(slots) = input.change {
                diagnostics.changed_slots_declared = slots.len();
                for &slot in slots {
                    if (slot as usize) < prev.len() {
                        prev[slot as usize] = extract_slot_yzx(shared, slot);
                    }
                }
            }
            prev
        };

        let [sx, sy, sz] = shared.pointer_extent();
        let total_entries = (sx * sy * sz).max(1);
        let empty: Cells = [0u8; 512];
        let mut refs: Vec<Option<&Cells>> = Vec::with_capacity(total_entries as usize);
        for by in 0..sy {
            for bz in 0..sz {
                for bx in 0..sx {
                    let slot = shared.pointer_at([bx, by, bz]).unwrap_or(0) as usize;
                    let cell_ref = if slot == 0 {
                        Some(&empty)
                    } else {
                        slot_cells
                            .get(slot)
                            .and_then(|c| c.as_deref())
                            .or(Some(&empty))
                    };
                    refs.push(cell_ref);
                }
            }
        }

        let max_binding = u64::from(self.device.limits().max_storage_buffer_binding_size);
        let budget = (u64::from(total_entries) * 544 + 4096)
            .max(ATLAS_BUDGET_BYTES * 2)
            .min(max_binding);
        let mut directory = Directory::new(Limits {
            budget,
            max_binding,
            max_entries: total_entries.max(512),
            alignment: 16,
        });
        let candidate = directory
            .stage(0, [sx, sy, sz], &refs)
            .expect("staged within computed page budget");
        let pages = directory.publish(candidate).expect("fresh directory");
        let byte_len = pages.bytes().max(16);

        let need_buffer = self
            .resident
            .as_ref()
            .is_none_or(|r| r.capacity_bytes < byte_len);
        let (buffer, capacity_bytes, bind) = if need_buffer {
            let alloc = byte_len.next_power_of_two().max(65_536).min(max_binding);
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("modulus classed terrain pages"),
                size: alloc,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("page tracer bind group"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: self.params.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: self.roster.as_entire_binding(),
                    },
                ],
            });
            diagnostics.resource_creations += 1;
            diagnostics.bind_group_rebuilds += 1;
            (buffer, alloc, bind)
        } else {
            let prev = self.resident.take().expect("resident exists");
            (prev.buffer, prev.capacity_bytes, prev.bind)
        };

        self.queue
            .write_buffer(&buffer, 0, bytemuck::cast_slice(pages.words()));
        diagnostics.brick_upload_bytes += pages.bytes();
        diagnostics.atlas_write_calls += 1;

        // Avoid unused mut warning when slot_cells isn't mutated further.
        let _ = &mut slot_cells;
        self.resident = Some(ResidentPages {
            pointer_extent: shared.pointer_extent(),
            atlas_extent: shared.atlas_extent(),
            revision: input.revision,
            projection_revision: input.map.projection_revision(),
            slot_cells,
            pages,
            buffer,
            capacity_bytes,
            bind,
        });
    }

    fn write_roster(&mut self, input: BrickFrameInput<'_>, diagnostics: &mut BrickDiagnostics) {
        let roster = crate::tracer::params::roster_of(input);
        diagnostics.roster_members = roster.len() as u32;
        diagnostics.roster_dropped = input.roster.len().saturating_sub(MAX_ROSTER) as u32;
        diagnostics.roster_capsules_dropped = crate::tracer::params::roster_capsules_dropped(input);
        if self.last_roster == roster {
            return;
        }
        let count = [roster.len() as u32, 0, 0, 0];
        self.queue
            .write_buffer(&self.roster, 0, bytemuck::bytes_of(&count));
        diagnostics.uniform_upload_bytes += ROSTER_HEADER_BYTES;
        diagnostics.uniform_write_calls += 1;
        if !roster.is_empty() {
            self.queue.write_buffer(
                &self.roster,
                ROSTER_HEADER_BYTES,
                bytemuck::cast_slice(&roster),
            );
            diagnostics.uniform_upload_bytes += size_of_val(roster.as_slice()) as u64;
            diagnostics.uniform_write_calls += 1;
        }
        self.last_roster = roster;
    }
}

fn extract_slot_yzx(map: &SharedBrickMap, slot: u32) -> Option<Box<Cells>> {
    let [base_x, base_y, base_z] = map.atlas_slot_origin(slot)?;
    let [width, height, _] = map.atlas_extent();
    let atlas = map.atlas();
    let mut cells = Box::new([0u8; 512]);
    let mut any_solid = false;
    for y in 0..8u32 {
        for z in 0..8u32 {
            let row_start = (((base_z + z) * height + (base_y + y)) * width + base_x) as usize;
            let dst_start = ((y * 8 + z) * 8) as usize;
            let slice = &atlas[row_start..row_start + 8];
            cells[dst_start..dst_start + 8].copy_from_slice(slice);
            any_solid |= slice.iter().any(|&m| m != 0);
        }
    }
    any_solid.then_some(cells)
}

fn create_empty_prepass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::BindGroup {
    let colour = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("empty prepass colour"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FRAME_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("empty prepass depth"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let depth_view = depth.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("init empty prepass depth"),
    });
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("clear empty prepass depth"),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    }));
    queue.submit([encoder.finish()]);
    let colour_view = colour.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("empty prepass bind"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&colour_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&depth_view),
            },
        ],
    })
}
