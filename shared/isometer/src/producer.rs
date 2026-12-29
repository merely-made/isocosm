use cambium_rootstock::{
    ProducedTexture, ProducerContext, SourceAlpha, SourceEncoding, TextureProducer,
};

use crate::bodies::{Pose, SceneBody, SubjectKey};
use crate::camera::SlabCamera;

mod staging;
mod upscale;
use upscale::Upscale;

pub const SCENE_ALPHA: SourceAlpha = SourceAlpha::Straight;
pub const SCENE_ENCODING: SourceEncoding = SourceEncoding::Srgb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodySignature {
    pub subject: SubjectKey,
    pub revision: u64,
    pub pose: Pose,
    pub scale: f32,
    pub grounded: bool,
    pub tint: [f32; 3],
    pub always_visible: bool,
}

impl BodySignature {
    pub fn of(body: &SceneBody<'_>, revision: u64) -> Self {
        Self {
            subject: body.subject,
            revision,
            pose: body.pose,
            scale: body.scale,
            grounded: body.grounded,
            tint: body.tint,
            always_visible: body.always_visible,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneSignature {
    pub size: [u32; 2],
    pub render_scale: u32,
    pub camera: Option<SlabCamera>,
    pub terrain_revision: Option<u64>,
    pub bodies: Vec<BodySignature>,
    pub host: Vec<u64>,
}

#[derive(Clone, Copy)]
pub struct FrameRequest<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub size: [u32; 2],
    pub aspect: f32,
    pub color: Option<[f32; 4]>,
    pub needs_frame: bool,
    pub render_scale: u32,
}

impl<'a> FrameRequest<'a> {
    pub fn of(cx: &'a ProducerContext<'a>) -> FrameRequest<'a> {
        let size = cx.frame.physical_size;
        FrameRequest {
            device: cx.device,
            queue: cx.queue,
            size,
            aspect: size[0] as f32 / size[1].max(1) as f32,
            color: cx.frame.appearance.color(),
            needs_frame: cx.frame.needs_frame,
            render_scale: 1,
        }
    }

    pub fn scale(&self) -> u32 {
        self.render_scale.max(1)
    }

    pub fn for_scene(&self) -> FrameRequest<'a> {
        let scale = self.scale();
        FrameRequest {
            size: [(self.size[0] / scale).max(1), (self.size[1] / scale).max(1)],
            ..*self
        }
    }
}

pub trait SceneSource {
    fn needs_animation_frame(&self) -> bool {
        false
    }

    fn inputs(&mut self, request: &FrameRequest<'_>) -> Result<SceneSignature, String>;

    fn frame(&mut self, request: &FrameRequest<'_>) -> Result<Option<wgpu::TextureView>, String>;

    fn supports_native_staging(&self) -> bool {
        false
    }

    fn stage_frame(
        &mut self,
        _request: &FrameRequest<'_>,
    ) -> Result<Option<wgpu::TextureView>, String> {
        Err("scene source does not support native staging".into())
    }

    fn stage_retained(&mut self, _request: &FrameRequest<'_>) -> Result<(), String> {
        Ok(())
    }
    fn publish_staged(&mut self) {}
    fn discard_staged(&mut self) {}
    fn staged_is_live(&self) -> bool {
        true
    }

    fn presented_camera(&self) -> Option<SlabCamera> {
        None
    }

    fn cached_bodies(&self) -> usize {
        0
    }

    fn suspend(&mut self) {}

    fn retire(&mut self) {
        self.suspend();
    }
}

pub struct SceneProducer<S: SceneSource> {
    source: S,
    staged: Option<staging::StagedFrame>,
    signature: SceneSignature,
    produced: bool,
    presented: Option<SlabCamera>,
    renders: u64,
    error: Option<String>,
    render_scale: u32,
    upscale: Option<Upscale>,
    display: Option<(wgpu::Texture, wgpu::TextureView, [u32; 2])>,
    spare_display: Option<(wgpu::Texture, wgpu::TextureView, [u32; 2])>,
}

impl<S: SceneSource> SceneProducer<S> {
    pub fn new(source: S) -> Self {
        Self {
            source,
            staged: None,
            signature: SceneSignature::default(),
            produced: false,
            presented: None,
            renders: 0,
            error: None,
            render_scale: 1,
            upscale: None,
            display: None,
            spare_display: None,
        }
    }

    pub fn set_render_scale(&mut self, scale: u32) {
        self.render_scale = scale.max(1);
    }

    pub fn render_scale(&self) -> u32 {
        self.render_scale
    }

    pub fn source(&self) -> &S {
        &self.source
    }

    pub fn source_mut(&mut self) -> &mut S {
        &mut self.source
    }

    pub fn renders(&self) -> u64 {
        self.renders
    }

    pub fn presented_camera(&self) -> Option<SlabCamera> {
        self.presented
    }

    pub fn signature(&self) -> &SceneSignature {
        &self.signature
    }

    pub fn cached_bodies(&self) -> usize {
        self.source.cached_bodies()
    }

    pub fn last_error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn render_scene(
        &mut self,
        request: &FrameRequest<'_>,
    ) -> Result<Option<wgpu::TextureView>, String> {
        self.discard_candidate();
        let scene = request.for_scene();
        let mut current = self.source.inputs(&scene)?;
        current.render_scale = request.scale();
        if !request.needs_frame && !self.source.needs_animation_frame()
            && self.produced && self.signature == current {
            return Ok(None);
        }
        let mut view = self.source.frame(&scene)?;
        if request.scale() > 1 {
            if let Some(drawn) = view.clone() {
                view = Some(self.present(request, &drawn)?);
            }
        }
        if view.is_some() {
            self.signature = current;
            self.produced = true;
            self.presented = self.source.presented_camera();
            self.renders = self
                .renders
                .checked_add(1)
                .expect("scene frame generation exhausted");
        }
        Ok(view)
    }

    fn forget(&mut self) {
        self.signature = SceneSignature::default();
        self.produced = false;
        self.presented = None;
    }

    fn present(
        &mut self,
        request: &FrameRequest<'_>,
        scene: &wgpu::TextureView,
    ) -> Result<wgpu::TextureView, String> {
        let size = [request.size[0].max(1), request.size[1].max(1)];
        let upscale = self
            .upscale
            .get_or_insert_with(|| Upscale::new(request.device));
        let display = match self.display.take() {
            Some(display) if display.2 == size => display,
            _ => {
                let (texture, view) = crate::scene::target(
                    request.device,
                    size[0],
                    size[1],
                    crate::scene::CAPTURE_FORMAT,
                    "scene presentation",
                );
                (texture, view, size)
            },
        };
        let mut encoder = request
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("scene presentation"),
            });
        upscale.draw(request.device, &mut encoder, scene, &display.1);
        request.queue.submit([encoder.finish()]);
        let view = display.1.clone();
        self.display = Some(display);
        Ok(view)
    }
}

impl<S: SceneSource> TextureProducer for SceneProducer<S> {
    fn supports_native_staging(&self) -> bool {
        self.source.supports_native_staging()
    }
    fn render_staged(
        &mut self,
        cx: &ProducerContext<'_>,
    ) -> Result<Option<ProducedTexture>, cambium_rootstock::RasterizeFailure> {
        let request = FrameRequest {
            render_scale: self.render_scale,
            ..FrameRequest::of(cx)
        };
        self.render_scene_staged(&request)
            .map(|view| {
                view.map(|view| ProducedTexture {
                    view,
                    generation: self.staged.as_ref().map_or(self.renders, |s| s.generation),
                    alpha: SCENE_ALPHA,
                    encoding: SCENE_ENCODING,
                })
            })
            .map_err(cambium_rootstock::RasterizeFailure::SourceError)
    }
    fn publish_staged(&mut self) {
        self.publish_candidate();
    }
    fn discard_staged(&mut self) {
        self.discard_candidate();
    }
    fn staged_is_live(&self) -> bool {
        self.source.staged_is_live()
    }

    fn render(&mut self, cx: &ProducerContext<'_>) -> Option<ProducedTexture> {
        let request = FrameRequest {
            render_scale: self.render_scale,
            ..FrameRequest::of(cx)
        };
        match self.render_scene(&request) {
            Ok(view) => {
                self.error = None;
                view.map(|view| ProducedTexture {
                    view,
                    generation: self.renders,
                    alpha: SCENE_ALPHA,
                    encoding: SCENE_ENCODING,
                })
            },
            Err(why) => {
                self.error = Some(why);
                None
            },
        }
    }

    fn suspend(&mut self) {
        self.discard_candidate();
        self.source.suspend();
        self.forget();
    }

    fn retire(&mut self) {
        self.discard_candidate();
        self.source.retire();
        self.forget();
        self.display = None;
        self.spare_display = None;
        self.upscale = None;
    }
}

impl<S: SceneSource> std::ops::Deref for SceneProducer<S> {
    type Target = S;

    fn deref(&self) -> &S {
        &self.source
    }
}

impl<S: SceneSource> std::ops::DerefMut for SceneProducer<S> {
    fn deref_mut(&mut self) -> &mut S {
        &mut self.source
    }
}

#[cfg(test)]
mod tests;
