// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The occlusion volume on the device, and the walk every pass takes through
//! it for shadows and ambient occlusion (case 472, destructible volumes brief
//! §10). Terrain and bodies bind the same texture, so each falls in the
//! other's shadow. A light asks for shadows with its own `casts_shadows`.

use bytemuck::{Pod, Zeroable};

/// Cells a brick side, as the volume's.
const BRICK: u32 = 8;
/// Words of one brick: 8 cells along x by 4 along y each, then z.
pub const BRICK_WORDS: usize = 16;

/// One brick's bits, in the volume's word order.
pub struct ShadowBrick {
    /// The brick, from the volume's low corner.
    pub at: [u32; 3],
    pub ground: [u32; BRICK_WORDS],
    /// What stands over the ground; a bit the ground holds too may be set.
    pub movers: [u32; BRICK_WORDS],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Space {
    low: [i32; 4],
    scale: [f32; 4],
}

/// The WGSL a pass prepends after the light block: the volume at `group`,
/// then the walk.
pub fn shadow_wgsl(group: u32) -> String {
    format!(
        "@group({group}) @binding(0) var<uniform> shadow_space: ShadowSpace;\n\
         @group({group}) @binding(1) var shadow_cells: texture_3d<u32>;\n{}\n",
        include_str!("shadow.wgsl")
    )
}

/// The layout [`shadow_wgsl`] reads, equal for every pass on a device.
pub fn shadow_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("shadow volume"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Uint,
                    view_dimension: wgpu::TextureViewDimension::D3,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

/// The volume's texture, bound twice: for a pass whose positions are cells,
/// as the terrain tracer's are, and for one in world units.
pub struct ShadowMap {
    texture: wgpu::Texture,
    bricks: [u32; 3],
    spaces: [wgpu::Buffer; 2],
    groups: [wgpu::BindGroup; 2],
}

impl ShadowMap {
    /// A volume that shades nothing.
    pub fn off(device: &wgpu::Device) -> Self {
        Self::sized(device, [1; 3], [1, 1, 1])
    }

    /// A clear volume of `bricks` a side, or `None` past the device's 3D
    /// texture edge. Nothing is shaded until [`Self::place`].
    pub fn new(device: &wgpu::Device, bricks: [u32; 3]) -> Option<Self> {
        let size = [bricks[0], bricks[1] * 2, bricks[2] * BRICK];
        let edge = device.limits().max_texture_dimension_3d;
        size.iter()
            .all(|side| (1..=edge).contains(side))
            .then(|| Self::sized(device, bricks, size))
    }

    fn sized(device: &wgpu::Device, bricks: [u32; 3], [width, height, depth]: [u32; 3]) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadow volume"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: depth },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rg32Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let layout = shadow_layout(device);
        let spaces = std::array::from_fn(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("shadow space"),
                size: size_of::<Space>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let groups = std::array::from_fn(|i| {
            let space: &wgpu::Buffer = &spaces[i];
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("shadow volume"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: space.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                ],
            })
        });
        Self { texture, bricks, spaces, groups }
    }

    pub fn bricks(&self) -> [u32; 3] {
        self.bricks
    }

    /// Puts the volume's low corner at brick `low` of a world whose cells are
    /// `cell` units wide, and turns it on. `ambient` weighs the ambient
    /// occlusion from 0, none, to 1.
    pub fn place(&self, queue: &wgpu::Queue, low: [i32; 3], cell: f32, ambient: f32) {
        let low = low.map(|k| k * BRICK as i32);
        for (buffer, cells) in self.spaces.iter().zip([1.0, 1.0 / cell]) {
            let space = Space {
                low: [low[0], low[1], low[2], 1],
                scale: [cells, ambient.clamp(0.0, 1.0), 0.0, 0.0],
            };
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(&space));
        }
    }

    /// Uploads `bricks`, one write each, or the whole volume in one when
    /// `whole`, where a brick not given is clear.
    pub fn write(&self, queue: &wgpu::Queue, bricks: &[ShadowBrick], whole: bool) {
        let texels = |brick: &ShadowBrick| -> [[u32; 2]; BRICK_WORDS] {
            std::array::from_fn(|w| [brick.ground[w], brick.movers[w]])
        };
        if !whole {
            for brick in bricks {
                let [x, y, z] = brick.at;
                self.upload(queue, [x, y * 2, z * BRICK], [1, 2, BRICK], &texels(brick));
            }
            return;
        }
        let [width, height, depth] = [self.bricks[0], self.bricks[1] * 2, self.bricks[2] * BRICK];
        let mut all = vec![[0u32; 2]; (width * height * depth) as usize];
        for brick in bricks {
            let [x, y, z] = brick.at;
            for (w, texel) in texels(brick).into_iter().enumerate() {
                let (row, layer) = (y * 2 + (w as u32 & 1), z * BRICK + (w as u32 >> 1));
                all[((layer * height + row) * width + x) as usize] = texel;
            }
        }
        self.upload(queue, [0; 3], [width, height, depth], &all);
    }

    fn upload(&self, queue: &wgpu::Queue, [x, y, z]: [u32; 3], [width, height, depth]: [u32; 3], texels: &[[u32; 2]]) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z },
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 8),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: depth },
        );
    }

    /// For a pass whose positions are the volume's cells.
    pub fn in_cells(&self) -> &wgpu::BindGroup {
        &self.groups[0]
    }

    /// For a pass whose positions are world units.
    pub fn in_world(&self) -> &wgpu::BindGroup {
        &self.groups[1]
    }
}
