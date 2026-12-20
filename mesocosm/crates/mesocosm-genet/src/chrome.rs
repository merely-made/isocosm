use isometer::render::composite::Composite;
use netrender::{ColorLoad, Renderer as NetRenderer, Scene, WgpuHandles, create_netrender_instance};
#[cfg(test)]
use netrender::{Compositor, ExternalTextureComposite, ExternalTexturePlacement, OpaqueTenantInput,
    OpaqueTenantMetadata, OpaqueTenantReceipt, PresentedFrame, SurfaceKey};

#[cfg(test)]
pub(crate) struct FrameMaster {
    pub texture: wgpu::Texture,
    pub receipt: OpaqueTenantReceipt,
}

const FRAME_MASTER_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[cfg(test)]
#[derive(Default)]
struct MasterCapture {
    texture: Option<wgpu::Texture>,
}

#[cfg(test)]
impl Compositor for MasterCapture {
    fn declare_surface(&mut self, _key: SurfaceKey, _world_bounds: [f32; 4]) {}

    fn destroy_surface(&mut self, _key: SurfaceKey) {}

    fn present_frame(&mut self, frame: PresentedFrame<'_>) {
        assert!(
            frame.layers.is_empty(),
            "Mesocosm's frame scene has no OS compositor layers"
        );
        self.texture = Some(frame.master.clone());
    }
}

pub struct Chrome {
    net: NetRenderer,
    master_composite: Composite,
    surface_composite: Composite,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

pub struct Raster {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sample_texture: wgpu::Texture,
    sample_view: wgpu::TextureView,
    size: (u32, u32),
}

impl Raster {
    pub fn new(device: &wgpu::Device, label: &str, width: u32, height: u32) -> Self {
        let extent = wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let sample_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Self {
            view: texture.create_view(&Default::default()),
            sample_view: sample_texture.create_view(&Default::default()),
            texture,
            sample_texture,
            size: (extent.width, extent.height),
        }
    }

    pub fn sample_view(&self) -> &wgpu::TextureView {
        &self.sample_view
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }
}

impl Chrome {
    pub fn new(handles: WgpuHandles, format: wgpu::TextureFormat, tiles: u32) -> Option<Self> {
        let device = handles.device.clone();
        let queue = handles.queue.clone();
        let net = create_netrender_instance(
            handles,
            netrender::NetrenderOptions {
                tile_cache_size: Some(tiles),
                enable_vello: true,
                ..Default::default()
            },
        )
        .ok()?;
        Some(Self {
            master_composite: Composite::new(&device, FRAME_MASTER_FORMAT),
            surface_composite: Composite::new(&device, format),
            net,
            device,
            queue,
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    #[cfg(test)]
    pub(crate) fn frame_master(
        &self,
        section: &wgpu::Texture,
        frame: (u32, u32),
        fallback_count: u64,
        bodies: Option<&wgpu::TextureView>,
    ) -> FrameMaster {
        let scene = Scene::new(frame.0, frame.1);
        let metadata = OpaqueTenantMetadata::new(
            "mesocosm-terrain",
            "isometer::lens::BrickTracer (terrain import)",
            fallback_count,
            0,
            ExternalTexturePlacement::new([0.0, 0.0, frame.0 as f32, frame.1 as f32]),
        )
        .with_reported_physical_submission_count(1);
        let tenant = OpaqueTenantInput::new(section, metadata);
        let mut capture = MasterCapture::default();
        let receipt = self.net.render_with_opaque_tenant(
            &scene,
            FRAME_MASTER_FORMAT,
            &mut capture,
            netrender::peniko::Color::new([0.0, 0.0, 0.0, 0.0]),
            &tenant,
        );
        if let Some(bodies) = bodies {
            let terrain = section.create_view(&Default::default());
            let place = ExternalTexturePlacement::new([0.0, 0.0, frame.0 as f32, frame.1 as f32]);
            let layers = [
                ExternalTextureComposite::new(&terrain, place).with_scene_op_boundary(0),
                ExternalTextureComposite::new(bodies, place).with_scene_op_boundary(0),
            ];
            self.net.render_with_compositor_and_external_textures(
                &scene,
                FRAME_MASTER_FORMAT,
                &mut capture,
                netrender::peniko::Color::new([0.0, 0.0, 0.0, 0.0]),
                &layers,
            );
        }
        FrameMaster {
            texture: capture
                .texture
                .expect("Netrender returns one master for an opaque tenant frame"),
            receipt,
        }
    }

    pub fn raster(&self, raster: &Raster, scene: &Scene) {
        self.net.render_vello(
            scene,
            &raster.view,
            ColorLoad::Clear(wgpu::Color::TRANSPARENT),
        );
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("srgb twin"),
            });
        encoder.copy_texture_to_texture(
            raster.texture.as_image_copy(),
            raster.sample_texture.as_image_copy(),
            wgpu::Extent3d {
                width: raster.size.0,
                height: raster.size.1,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));
    }

    pub fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        content: &wgpu::TextureView,
        dest: (f32, f32, f32, f32),
        frame: (u32, u32),
    ) {
        self.master_composite.draw(
            &self.device,
            &self.queue,
            encoder,
            target,
            content,
            dest,
            frame,
        );
    }

    pub fn draw_surface(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        content: &wgpu::TextureView,
        frame: (u32, u32),
    ) {
        self.surface_composite.draw(
            &self.device,
            &self.queue,
            encoder,
            target,
            content,
            (0.0, 0.0, frame.0 as f32, frame.1 as f32),
            frame,
        );
    }

    pub fn draw_as(
        &self,
        format: wgpu::TextureFormat,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        content: &wgpu::TextureView,
        dest: (f32, f32, f32, f32),
        frame: (u32, u32),
    ) {
        Composite::new(&self.device, format).draw(
            &self.device,
            &self.queue,
            encoder,
            target,
            content,
            dest,
            frame,
        );
    }
}

#[cfg(test)]
mod tests {
    include!("chrome/tests.rs");
}
