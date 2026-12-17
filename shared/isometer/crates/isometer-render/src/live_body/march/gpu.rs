// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The march's device side: the pointer pool and atlas textures, the box
//! pipeline, and the frame's one instance buffer.

use wgpu::util::DeviceExt;

use super::{MarchContents, MarchInstance};
use crate::geometry::material_colour;

const CUBE: [[f32; 3]; 36] = {
    let (o, i) = (0.0, 1.0);
    [
        [o, o, o],
        [i, o, o],
        [i, i, o],
        [o, o, o],
        [i, i, o],
        [o, i, o],
        [o, o, i],
        [i, i, i],
        [i, o, i],
        [o, o, i],
        [o, i, i],
        [i, i, i],
        [o, o, o],
        [o, i, o],
        [o, i, i],
        [o, o, o],
        [o, i, i],
        [o, o, i],
        [i, o, o],
        [i, o, i],
        [i, i, i],
        [i, o, o],
        [i, i, i],
        [i, i, o],
        [o, o, o],
        [o, o, i],
        [i, o, i],
        [o, o, o],
        [i, o, i],
        [i, o, o],
        [o, i, o],
        [i, i, o],
        [i, i, i],
        [o, i, o],
        [i, i, i],
        [o, i, i],
    ]
};

const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 11] = {
    use wgpu::VertexFormat::{Float32x4, Uint32x4};
    let formats = [
        Float32x4, Float32x4, Float32x4, Float32x4, Float32x4, Float32x4, Float32x4, Float32x4,
        Uint32x4, Uint32x4, Uint32x4,
    ];
    let mut out = [wgpu::VertexAttribute {
        format: Float32x4,
        offset: 0,
        shader_location: 0,
    }; 11];
    let mut i = 0;
    while i < 11 {
        out[i] = wgpu::VertexAttribute {
            format: formats[i],
            offset: (i * 16) as u64,
            shader_location: 2 + i as u32,
        };
        i += 1;
    }
    out
};

/// The march's pipeline and textures.
pub(in crate::live_body) struct MarchGpu {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    pointers: wgpu::Texture,
    atlas: wgpu::Texture,
    cube: wgpu::Buffer,
    instances: Option<(wgpu::Buffer, usize)>,
    /// The instance bytes last written, so an unchanged frame writes none.
    written: Vec<u8>,
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 3],
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: size[2],
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Uint,
            view_dimension: wgpu::TextureViewDimension::D3,
            multisampled: false,
        },
        count: None,
    }
}

fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

impl MarchGpu {
    pub(in crate::live_body) fn new(
        device: &wgpu::Device,
        colour_format: wgpu::TextureFormat,
        frame: &wgpu::Buffer,
        palettes: &wgpu::BindGroupLayout,
        contents: &MarchContents,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("isometer march"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    modulus::BRICK_DDA_WGSL,
                    &crate::light::light_wgsl(),
                    &crate::shadow::shadow_wgsl(crate::live_body::SHADOW_GROUP),
                    include_str!("../../ordered_dither.wgsl"),
                    include_str!("../../body_shade.wgsl"),
                    include_str!("../../march.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let pointers = texture(
            device,
            "isometer march pointers",
            contents.map.pool_extent(),
            wgpu::TextureFormat::R32Uint,
        );
        let atlas = texture(
            device,
            "isometer march atlas",
            contents.map.atlas_extent(),
            wgpu::TextureFormat::R8Uint,
        );
        let mut colours = [[0.0f32; 4]; 256];
        for (m, entry) in colours.iter_mut().enumerate() {
            let [r, g, b] = material_colour(m as u8);
            *entry = [r, g, b, 1.0];
        }
        let defaults = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("isometer march material colours"),
            contents: bytemuck::cast_slice(&colours),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("isometer march layout"),
            entries: &[
                texture_entry(0),
                texture_entry(1),
                uniform_entry(2, wgpu::ShaderStages::VERTEX_FRAGMENT),
                uniform_entry(3, wgpu::ShaderStages::FRAGMENT),
            ],
        });
        let views = [&pointers, &atlas].map(|t| t.create_view(&Default::default()));
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("isometer march bind group"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: frame.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: defaults.as_entire_binding(),
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("isometer march pipeline layout"),
            bind_group_layouts: &[Some(&layout), Some(palettes), None, Some(&crate::shadow::shadow_layout(device))],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("isometer march pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_march"),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        }],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<MarchInstance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &INSTANCE_ATTRIBUTES,
                    }),
                ],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_march"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: colour_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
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
        let cube = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("isometer march box"),
            contents: bytemuck::cast_slice(&CUBE),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Self {
            pipeline,
            bind_group,
            pointers,
            atlas,
            cube,
            instances: None,
            written: Vec::new(),
        }
    }

    /// Uploads each newly loaded content's pointer page and slots. Returns
    /// the bytes written.
    pub(in crate::live_body) fn upload(
        &self,
        device: &wgpu::Device,
        queue: Option<&wgpu::Queue>,
        encoder: &mut wgpu::CommandEncoder,
        contents: &MarchContents,
        loaded: &[[u8; 32]],
    ) -> usize {
        let map = &contents.map;
        let pool = map.pool_extent();
        let mut bytes = 0;
        for address in loaded {
            let Some(space) = map.space(*address) else {
                continue;
            };
            let base = [0, 1, 2].map(|k| space.pointer_base[k]);
            let grid = [0, 1, 2].map(|k| space.pointer_extent[k]);
            let mut page = Vec::with_capacity((grid[0] * grid[1] * grid[2]) as usize);
            for z in 0..grid[2] {
                for y in 0..grid[1] {
                    for x in 0..grid[0] {
                        let at = [base[0] + x, base[1] + y, base[2] + z];
                        page.push(
                            map.pointers()[((at[2] * pool[1] + at[1]) * pool[0] + at[0]) as usize],
                        );
                    }
                }
            }
            let data = bytemuck::cast_slice(&page);
            bytes += data.len();
            write_box(device, queue, encoder, &self.pointers, base, grid, 4, data);
            for slot in map
                .slots(*address)
                .unwrap_or(&[])
                .iter()
                .filter(|s| **s != 0)
            {
                let Some(texels) = map.slot_texels(*slot) else {
                    continue;
                };
                let index = slot - 1;
                let origin = [(index % 16) * 8, (index / 256) * 8, ((index / 16) % 16) * 8];
                bytes += texels.len();
                write_box(
                    device,
                    queue,
                    encoder,
                    &self.atlas,
                    origin,
                    [8; 3],
                    1,
                    &texels,
                );
            }
        }
        bytes
    }

    /// Writes this frame's instances into the one buffer, growing it as
    /// needed. Returns the bytes written.
    pub(in crate::live_body) fn write_instances(
        &mut self,
        device: &wgpu::Device,
        queue: Option<&wgpu::Queue>,
        encoder: &mut wgpu::CommandEncoder,
        instances: &[MarchInstance],
    ) -> usize {
        if instances.is_empty() {
            return 0;
        }
        let bytes: &[u8] = bytemuck::cast_slice(instances);
        if self.instances.is_some() && self.written == bytes {
            return 0;
        }
        if self
            .instances
            .as_ref()
            .is_none_or(|(_, cap)| *cap < instances.len())
        {
            let capacity = instances.len().next_power_of_two();
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("isometer march instances"),
                size: (capacity * size_of::<MarchInstance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.instances = Some((buffer, capacity));
        }
        let buffer = &self.instances.as_ref().expect("made above").0;
        match queue {
            Some(queue) => queue.write_buffer(buffer, 0, bytes),
            None => crate::live_body::upload_in_order(device, encoder, buffer, 0, bytes),
        }
        self.written = bytes.to_vec();
        bytes.len()
    }

    /// Records the frame's runs, each `(palette offset, instance range)`.
    pub(in crate::live_body) fn record(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        palettes: &wgpu::BindGroup,
        runs: &[(u32, std::ops::Range<u32>)],
    ) -> usize {
        let Some((instances, _)) = &self.instances else {
            return 0;
        };
        if runs.is_empty() {
            return 0;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.cube.slice(..));
        pass.set_vertex_buffer(1, instances.slice(..));
        for (offset, range) in runs {
            pass.set_bind_group(1, palettes, &[*offset]);
            pass.draw(0..36, range.clone());
        }
        runs.len()
    }
}

/// Writes a box of texels at `origin` of `texture`: by the queue when one is
/// lent, else through a staging buffer in encoder order, as a bake's
/// uploads go.
#[allow(clippy::too_many_arguments)]
fn write_box(
    device: &wgpu::Device,
    queue: Option<&wgpu::Queue>,
    encoder: &mut wgpu::CommandEncoder,
    texture: &wgpu::Texture,
    origin: [u32; 3],
    size: [u32; 3],
    texel: u32,
    data: &[u8],
) {
    let extent = wgpu::Extent3d {
        width: size[0],
        height: size[1],
        depth_or_array_layers: size[2],
    };
    let at = wgpu::Origin3d {
        x: origin[0],
        y: origin[1],
        z: origin[2],
    };
    let row = size[0] * texel;
    match queue {
        Some(queue) => queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: at,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(size[1]),
            },
            extent,
        ),
        None => {
            let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
            let mut staged = vec![0u8; (padded * size[1] * size[2]) as usize];
            for (i, line) in data.chunks(row as usize).enumerate() {
                let start = i * padded as usize;
                staged[start..start + line.len()].copy_from_slice(line);
            }
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("isometer march staging"),
                contents: &staged,
                usage: wgpu::BufferUsages::COPY_SRC,
            });
            encoder.copy_buffer_to_texture(
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(padded),
                        rows_per_image: Some(size[1]),
                    },
                },
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: 0,
                    origin: at,
                    aspect: wgpu::TextureAspect::All,
                },
                extent,
            );
        },
    }
}
