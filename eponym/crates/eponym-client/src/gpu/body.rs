// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The body half: isometer's shared body pass drawing the room and the body
//! into a texture netrender composites (wing rulings 471, 734 to 736, L7;
//! case 1313). Each triangle list the scene builds is one mesh of the pass's
//! skinned pipeline with a single joint at rest, lit by the stack's light
//! block, so the pass draws it as it draws any body.

use super::MeshVertex;
use glam::Vec3;
use isometer::core::PartId;
use isometer::mesh::BodyMesh;
use isometer::render::live_body::{
    BodyDrawStats, LiveBody, LiveBodyRenderer, MaterialPalette, PaletteColour, SkinnedPose,
};
use isometer::render::skinned::{Bone, SkinnedMesh, SkinnedVertex};
use netrender::WgpuHandles;
use tenant::LightBlock;

/// The producer path the frame-health and opaque-tenant receipts name.
pub const PRODUCER_PATH: &str = "isometer::render::LiveBodyRenderer::draw (opaque)";
/// The pass's colour target: it writes display-encoded values, as the
/// tracer's target holds them.
pub const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Underground dark, not black: the room reads as a place with air in it.
pub const ROOM_BACKGROUND: [f32; 4] = [0.03, 0.03, 0.045, 1.0];

/// The pass's bound on distinct volumes; the room and body are meshes.
const CACHE: usize = 16;
const REST: Bone = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];

/// `geometry::face_shade` at each axis, blended by the normal's squares, as
/// the skinned pipeline's fixed shade reads it.
fn face_shade(n: Vec3) -> f32 {
    let q = n * n / n.length_squared().max(1e-12);
    let x = if n.x > 0.0 { 0.78 } else { 0.66 };
    let y = if n.y > 0.0 { 1.0 } else { 0.45 };
    let z = if n.z > 0.0 { 0.86 } else { 0.58 };
    q.x * x + q.y * y + q.z * z
}

fn display(linear: f32) -> u8 {
    let v = linear.clamp(0.0, 1.0);
    let encoded = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

/// A triangle list as one single-joint mesh and its colour table. A
/// vertex's colour carries its face shade, which the pass applies itself,
/// so the table holds the colour without it; past 256 colours a vertex
/// takes the nearest entry.
fn mesh_of(vertices: &[MeshVertex]) -> (SkinnedMesh, Vec<PaletteColour>) {
    let mut palette: Vec<PaletteColour> = Vec::new();
    let mut out = Vec::with_capacity(vertices.len());
    for triangle in vertices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(triangle[k].position));
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let shade = face_shade(normal).max(1e-3);
        for v in triangle {
            let colour = v.color.map(|c| display(c / shade));
            let index = match palette.iter().position(|p| *p == colour) {
                Some(i) => i,
                None if palette.len() < 256 => {
                    palette.push(colour);
                    palette.len() - 1
                },
                None => (0..palette.len())
                    .min_by_key(|&i| {
                        (0..3)
                            .map(|k| (i32::from(palette[i][k]) - i32::from(colour[k])).pow(2))
                            .sum::<i32>()
                    })
                    .expect("a full table"),
            };
            out.push(SkinnedVertex {
                position: v.position,
                normal: normal.to_array(),
                palette: index as u32,
                joints: [0; 4],
                weights: [1.0, 0.0, 0.0, 0.0],
            });
        }
    }
    let indices = (0..out.len() as u32).collect();
    (SkinnedMesh::new(out, indices, vec![PartId(0)]), palette)
}

/// The room and the body, drawn into a texture netrender will composite.
pub struct Tenant {
    pub view: wgpu::TextureView,
    target: wgpu::Texture,
    depth: wgpu::TextureView,
    size: [u32; 2],
    queue: wgpu::Queue,
    device: wgpu::Device,
    pass: LiveBodyRenderer,
    room: Option<(SkinnedMesh, Vec<PaletteColour>)>,
    body: Option<(SkinnedMesh, Vec<PaletteColour>)>,
    clip_from_world: [[f32; 4]; 4],
    background: [f32; 4],
    prepass: Option<wgpu::TextureView>,
}

impl Tenant {
    pub fn new(handles: &WgpuHandles, size: [u32; 2]) -> Self {
        let texture = |label, format, usage| {
            handles.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            })
        };
        let target = texture(
            "room body target",
            TARGET_FORMAT,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
        );
        let depth = texture(
            "room body depth",
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::empty(),
        );
        Self {
            view: target.create_view(&Default::default()),
            depth: depth.create_view(&Default::default()),
            target,
            size,
            queue: handles.queue.clone(),
            device: handles.device.clone(),
            pass: LiveBodyRenderer::new(&handles.device, TARGET_FORMAT, CACHE),
            room: None,
            body: None,
            clip_from_world: glam::Mat4::IDENTITY.to_cols_array_2d(),
            background: ROOM_BACKGROUND,
            prepass: None,
        }
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// The physical colour target, borrowed by netrender's opaque tenant.
    pub fn target_texture(&self) -> &wgpu::Texture {
        &self.target
    }

    pub fn set_room(&mut self, vertices: &[MeshVertex]) {
        self.room = Some(mesh_of(vertices));
    }

    pub fn set_body(&mut self, vertices: &[MeshVertex]) {
        self.body = Some(mesh_of(vertices));
    }

    /// Lights the next frames; the torch is `scene::torch`.
    pub fn light(&mut self, block: &LightBlock) {
        self.pass
            .set_light(Some(block))
            .expect("invalid light block");
    }

    pub fn look(&mut self, camera: &crate::scene::Camera) {
        self.clip_from_world = camera.tenant().clip_from_world();
    }

    pub fn set_background(&mut self, rgba: [f32; 4]) {
        self.background = rgba;
    }

    /// Starts each frame from a tracer's depth (D1), drawing into it, or
    /// clears with `None`.
    pub fn set_depth_prepass(&mut self, depth: Option<&wgpu::Texture>) {
        self.prepass = depth.map(|d| d.create_view(&Default::default()));
    }

    /// Draws one frame into the target, recorded into one encoder this
    /// submits; the pass itself submits nothing.
    pub fn draw(&mut self) -> BodyDrawStats {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("eponym body frame"),
            });
        let depth = self.prepass.as_ref().unwrap_or(&self.depth);
        let [r, g, b, a] = self.background.map(f64::from);
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("eponym body clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: if self.prepass.is_some() {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(1.0)
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        }));
        let empty = BodyMesh::default();
        let bones = [REST];
        let bodies: Vec<LiveBody<'_>> = [&self.room, &self.body]
            .into_iter()
            .flatten()
            .map(|(mesh, palette)| LiveBody {
                palette: Some(MaterialPalette::new(palette)),
                skin: Some(SkinnedPose {
                    mesh,
                    bones: &bones,
                }),
                ..LiveBody::new(&empty, [0.0; 3])
            })
            .collect();
        let stats = self
            .pass
            .draw(
                &self.device,
                &self.queue,
                &mut encoder,
                &self.view,
                depth,
                self.clip_from_world,
                None,
                &bodies,
            )
            .expect("room and body frame");
        self.queue.submit(std::iter::once(encoder.finish()));
        stats
    }
}
