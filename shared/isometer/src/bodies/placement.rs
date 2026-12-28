use super::{SceneBody, SlabWindow};

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct BodyFrameStats {
    pub material_parts: usize,
    pub secretory_parts: usize,
    pub candidates: usize,
    pub body_scale: f32,
    pub voxel_bodies: usize,
    pub voxel_parts: usize,
    pub carcasses: usize,
    pub fallback_bodies: usize,
    pub fallback_parts_dropped: usize,
    pub omitted_bodies: usize,
    pub missing_volumes: usize,
    pub projection_failures: usize,
    pub last_error: Option<String>,
    pub controlled_drawn: bool,
    pub mesh_builds: usize,
    pub mesh_upload_bytes: u64,
    pub march_upload_bytes: u64,
    pub march_loads: usize,
    pub marched: usize,
    pub unresident: usize,
    pub instance_upload_bytes: u64,
    pub frame_upload_bytes: u64,
    pub draw_parts: usize,
    pub smooth_primitives: usize,
    pub posed_joints: usize,
    pub foot_contacts: usize,
    pub planted_contacts: usize,
    pub swinging_contacts: usize,
    pub weight_shifting_bodies: usize,
    pub planted_body_transfers: usize,
    pub pivoting_bodies: usize,
    pub support_contacts: usize,
    pub body_tenant_internal_submissions: u64,
    pub body_upload_measurement: Option<&'static str>,
}

pub fn body_origin(body: &SceneBody<'_>) -> [f32; 3] {
    let mut origin = body.pose.position;
    if body.grounded {
        origin[1] -= body.document.aabb().min[1] as f32 * body.scale;
    }
    origin
}

pub fn distance(at: [f32; 3], centre: [f32; 3]) -> f32 {
    (0..3).map(|i| (at[i] - centre[i]).powi(2)).sum()
}

pub fn intersects((min, max): ([f32; 3], [f32; 3]), window: SlabWindow) -> bool {
    if let Some(frustum) = &window.frustum {
        return frustum.touches(&window.axes, (min, max));
    }
    let middle = [0, 1, 2].map(|i| (min[i] + max[i]) * 0.5 - window.centre[i]);
    let half = [0, 1, 2].map(|i| (max[i] - min[i]) * 0.5);
    (0..3).all(|axis| {
        let extent: f32 = (0..3).map(|i| half[i] * window.axes[axis][i].abs()).sum();
        dot(middle, window.axes[axis]).abs() <= window.half[axis] + extent
    })
}

pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

pub fn depth_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("section body and terrain depth"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    (texture, view)
}
