use isometer::{FrameRequest, Scene, SceneProducer, SceneSignature, SceneSource, SlabCamera};

mod tokens;

pub use tokens::{LookBodies, owner_tint};

pub(crate) enum Leaf {
    Encounter(crate::encounter::Pass),
    Map(Box<crate::table_map::Pass>),
}

impl Leaf {
    fn inputs(&self, request: &FrameRequest<'_>) -> SceneSignature {
        match self {
            Leaf::Encounter(pass) => pass.inputs(request),
            Leaf::Map(pass) => pass.inputs(request),
        }
    }

    fn matches(&self, signature: &SceneSignature) -> bool {
        match self {
            Leaf::Encounter(pass) => pass.matches(signature),
            Leaf::Map(pass) => pass.matches(signature),
        }
    }

    fn accepted(&self, signature: Option<&SceneSignature>) {
        if let Leaf::Encounter(pass) = self {
            pass.accepted(signature);
        }
    }

    fn animating(&self) -> bool {
        match self {
            Leaf::Encounter(_) => false,
            Leaf::Map(pass) => pass.animating(),
        }
    }

    fn draw(
        &mut self,
        request: &FrameRequest<'_>,
        scene: &mut Scene,
    ) -> Result<wgpu::TextureView, String> {
        match self {
            Leaf::Encounter(pass) => pass.draw(request, scene),
            Leaf::Map(pass) => pass.draw(request, scene),
        }
    }
}

struct Blank {
    view: wgpu::TextureView,
    size: [u32; 2],
}

#[derive(Default)]
pub struct MapSource {
    pub(crate) family: Option<Leaf>,
    pending: Option<SceneSignature>,
    camera: Option<SlabCamera>,
    scene: Option<Scene>,
    scene_size: [u32; 2],
    error: Option<String>,
    blank: Option<Blank>,
}

pub type MapProducer = SceneProducer<MapSource>;

impl MapSource {
    fn ensure_scene(&mut self, request: &FrameRequest<'_>) -> Result<(), String> {
        let size = [request.size[0].max(1), request.size[1].max(1)];
        match &mut self.scene {
            None => {
                self.scene = Some(Scene::new(
                    request.device.clone(),
                    request.queue.clone(),
                    size[0],
                    size[1],
                )?);
            },
            Some(scene) if self.scene_size != size => scene.resize(size[0], size[1]),
            Some(_) => {},
        }
        self.scene_size = size;
        Ok(())
    }

    fn drawn(&mut self, request: &FrameRequest<'_>) -> wgpu::TextureView {
        let draw = self.ensure_scene(request).and_then(|()| {
            let scene = self.scene.as_mut().ok_or("the scene is absent")?;
            self.family
                .as_mut()
                .ok_or("no picture is disclosed")?
                .draw(request, scene)
        });
        match draw {
            Ok(view) => {
                self.error = None;
                view
            },
            Err(why) => {
                if self.error.as_ref() != Some(&why) {
                    eprintln!("[isocosm] encounter scene: {why}");
                    self.error = Some(why);
                }
                self.withdrawn(request)
            },
        }
    }

    fn withdrawn(&mut self, request: &FrameRequest<'_>) -> wgpu::TextureView {
        let size = [request.size[0].max(1), request.size[1].max(1)];
        if self.blank.as_ref().is_none_or(|blank| blank.size != size) {
            let texture = request.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("withdrawn table picture"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            self.blank = Some(Blank { view, size });
        }
        let view = self.blank.as_ref().map(|blank| blank.view.clone()).unwrap();
        let mut encoder = request
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("withdrawn table picture"),
            });
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("withdrawn table picture"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        request.queue.submit(Some(encoder.finish()));
        view
    }

    #[cfg(test)]
    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    #[cfg(test)]
    pub(crate) fn family_scene(&self) -> &Scene {
        self.scene.as_ref().unwrap()
    }

    #[cfg(test)]
    pub(crate) fn terrain_diagnostics(&self) -> Option<isometer::lens::BrickDiagnostics> {
        self.scene.as_ref()?.terrain_diagnostics()
    }
}

impl SceneSource for MapSource {
    fn supports_native_staging(&self) -> bool {
        true
    }

    fn stage_frame(
        &mut self,
        request: &FrameRequest<'_>,
    ) -> Result<Option<wgpu::TextureView>, String> {
        self.stage_retained(request)?;
        Ok(Some(self.drawn(request)))
    }

    fn stage_retained(&mut self, request: &FrameRequest<'_>) -> Result<(), String> {
        let pass = self.family.as_ref().ok_or("retired encounter")?;
        self.pending = Some(pass.inputs(request));
        Ok(())
    }

    fn publish_staged(&mut self) {
        if let Some(pass) = &self.family {
            if let Some(signature) = self.pending.take().filter(|held| pass.matches(held)) {
                self.camera = signature.camera;
                pass.accepted(Some(&signature));
            }
        }
    }

    fn discard_staged(&mut self) {
        self.pending = None;
    }

    fn staged_is_live(&self) -> bool {
        match (&self.pending, &self.family) {
            (Some(held), Some(pass)) => pass.matches(held),
            _ => false,
        }
    }

    fn inputs(&mut self, request: &FrameRequest<'_>) -> Result<SceneSignature, String> {
        self.family
            .as_ref()
            .map(|pass| pass.inputs(request))
            .ok_or_else(|| "retired encounter".into())
    }

    fn needs_animation_frame(&self) -> bool {
        self.scene.as_ref().is_some_and(Scene::hybrid_needs_frame)
            || self.family.as_ref().is_some_and(Leaf::animating)
    }

    fn frame(&mut self, request: &FrameRequest<'_>) -> Result<Option<wgpu::TextureView>, String> {
        if self.family.is_none() {
            return Err("retired encounter".into());
        }
        let view = self.drawn(request);
        self.camera = self.scene.as_ref().and_then(Scene::presented_camera);
        if let Some(pass) = &self.family {
            pass.accepted(None);
        }
        Ok(Some(view))
    }

    fn presented_camera(&self) -> Option<SlabCamera> {
        self.camera
    }

    fn cached_bodies(&self) -> usize {
        self.scene.as_ref().map_or(0, Scene::cached_bodies)
    }

    fn suspend(&mut self) {}

    fn retire(&mut self) {
        *self = Self::default();
    }
}
