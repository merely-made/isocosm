use isometer_lens::{
    AtlasLimits, BrickChange, BrickDiagnostics, BrickFrameInput, BrickMap, BrickRevision,
    BrickTracer, CritterPose, FRAME_FORMAT, Grade, PageTracer, TerrainAppearance, TerrainPalette,
};
use isometer_render::light::{LightBlock, LightError};

use crate::bodies::{BodyLayer, SceneBody, SceneVolumes};
use crate::camera::SlabCamera;
use crate::glyphs::GlyphLayer;
use crate::query::PresentedFrame;

#[cfg(test)]
mod palette_tests;
mod horizon;
mod columns;
mod outer;
mod body_pass;
mod query_terrain;
mod residency;
mod shadows;
mod terrain;
pub use horizon::{
    GroundBacking, HorizonBacking, HorizonBand, HorizonKey, HorizonResidency, HorizonShortfall,
    HorizonStats, VolumeBacking,
};
mod coordinates;
mod host;
pub use host::SceneHost;
pub use columns::ColumnTerrain;
pub use residency::{
    BRICK_BYTES, BrickSource, FramedBricks, PagedTerrain, Rebuild, Residency, ResidencySettings,
    ResidencyStats, framed_bricks,
};
pub use terrain::{GroundTerrain, HostTerrain, TerrainRefresh, TerrainSource};

pub(crate) const CAPTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

#[derive(Clone, Copy)]
pub struct CapsuleFrame<'a> {
    pub roster: &'a [CritterPose],
    pub played: Option<&'a CritterPose>,
}

pub struct SceneFrame<'a> {
    pub camera: SlabCamera,
    pub bodies: &'a [SceneBody<'a>],
    pub volumes: SceneVolumes<'a>,
    pub terrain: Option<&'a dyn TerrainSource>,
    pub dirty: &'a [[i16; 3]],
    pub grade: Grade,
    pub terrain_appearance: Option<TerrainAppearance>,
    pub body_budget: usize,
    pub capsules: Option<CapsuleFrame<'a>>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SceneStats {
    pub terrain: Option<BrickDiagnostics>,
    pub terrain_drawn: bool,
}

pub struct Scene {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    tracer: BrickTracer,
    page_tracer: PageTracer,
    map: Option<BrickMap>,
    query_terrain: query_terrain::TerrainQueryCache,
    terrain_palette: Option<TerrainPalette>,
    light: LightBlock,
    shadows: shadows::Shadows,
    terrain_upload_pending: bool,
    terrain_diagnostics: Option<BrickDiagnostics>,
    terrain_cell: f32,
    outer: Option<outer::OuterTerrain>,
    outer_drawn: bool,
    bodies: BodyLayer,
    hybrid: body_pass::HybridFrame,
    pub(crate) glyphs: Option<GlyphLayer>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    traced: wgpu::Texture,
    traced_view: wgpu::TextureView,
    prepass_colour: wgpu::Texture,
    prepass_colour_view: wgpu::TextureView,
    prepass_depth: wgpu::Texture,
    prepass_depth_view: wgpu::TextureView,
    display: wgpu::Texture,
    display_view: wgpu::TextureView,
    pub(crate) presented: Option<PresentedFrame>,
}

impl Scene {
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let tracer =
            BrickTracer::with_format(device.clone(), queue.clone(), width, height, FRAME_FORMAT);
        let page_tracer = PageTracer::with_format(device.clone(), queue.clone(), FRAME_FORMAT);
        let bodies = BodyLayer::new(&device, width, height, 1.0);
        let (traced, traced_view) = target(&device, width, height, FRAME_FORMAT, "traced scene");
        let (prepass_colour, prepass_colour_view) =
            target(&device, width, height, FRAME_FORMAT, "scene prepass colour");
        let (prepass_depth, prepass_depth_view) =
            crate::bodies::depth_target(&device, width, height);
        let (display, display_view) =
            target(&device, width, height, CAPTURE_FORMAT, "traced scene srgb");
        Ok(Self {
            device,
            queue,
            tracer,
            page_tracer,
            map: None,
            query_terrain: Default::default(),
            terrain_palette: None,
            light: isometer_lens::fixed_light(),
            shadows: Default::default(),
            terrain_upload_pending: true,
            terrain_diagnostics: None,
            terrain_cell: 1.0,
            outer: None,
            outer_drawn: false,
            bodies,
            hybrid: Default::default(),
            glyphs: None,
            width,
            height,
            traced,
            traced_view,
            prepass_colour,
            prepass_colour_view,
            prepass_depth,
            prepass_depth_view,
            display,
            display_view,
            presented: None,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.invalidate_query();
        self.width = width.max(1);
        self.height = height.max(1);
        self.tracer.resize(self.width, self.height);
        self.page_tracer.invalidate_prepass();
        if let Some(outer) = &mut self.outer {
            outer.tracer.invalidate_prepass();
        }
        self.bodies.resize(&self.device, self.width, self.height);
        (self.traced, self.traced_view) = target(
            &self.device,
            self.width,
            self.height,
            FRAME_FORMAT,
            "traced scene",
        );
        (self.prepass_colour, self.prepass_colour_view) = target(
            &self.device,
            self.width,
            self.height,
            FRAME_FORMAT,
            "scene prepass colour",
        );
        (self.prepass_depth, self.prepass_depth_view) =
            crate::bodies::depth_target(&self.device, self.width, self.height);
        (self.display, self.display_view) = target(
            &self.device,
            self.width,
            self.height,
            CAPTURE_FORMAT,
            "traced scene srgb",
        );
    }

    pub fn bodies(&self) -> &BodyLayer {
        &self.bodies
    }

    pub fn bodies_mut(&mut self) -> &mut BodyLayer {
        &mut self.bodies
    }

    pub fn cached_bodies(&self) -> usize {
        self.bodies.cached_bodies()
    }

    pub fn encoded_view(&self) -> &wgpu::TextureView {
        &self.traced_view
    }

    pub fn display_texture(&self) -> &wgpu::Texture {
        &self.display
    }

    pub fn display_view(&self) -> &wgpu::TextureView {
        &self.display_view
    }

    pub fn terrain_diagnostics(&self) -> Option<BrickDiagnostics> {
        self.terrain_diagnostics
    }

    pub fn last_trace_diagnostics(&self) -> Option<BrickDiagnostics> {
        self.terrain_diagnostics
            .or_else(|| self.page_tracer.last_diagnostics())
            .or_else(|| self.tracer.last_diagnostics())
    }

    pub fn atlas_limits(&self) -> AtlasLimits {
        self.tracer.atlas_limits()
    }

    pub fn terrain_map(&self) -> Option<&BrickMap> {
        self.map.as_ref()
    }

    pub fn terrain_upload_pending(&self) -> bool {
        self.terrain_upload_pending
    }

    pub fn terrain_palette(&self) -> Option<&TerrainPalette> {
        self.terrain_palette.as_ref()
    }

    pub fn set_terrain_palette(&mut self, palette: Option<TerrainPalette>) {
        if self.terrain_palette != palette {
            self.invalidate_query();
        }
        self.terrain_palette = palette;
    }

    pub fn set_light(&mut self, light: LightBlock) -> Result<(), LightError> {
        if !light.is_valid() {
            return Err(LightError::Invalid);
        }
        self.light = light;
        Ok(())
    }

    pub fn set_ambient_occlusion(&mut self, weight: f32) {
        self.shadows.ambient = if weight.is_finite() { weight.clamp(0.0, 1.0) } else { 0.0 };
    }

    #[cfg(feature = "cubecl")]
    pub fn set_occlusion_kernel(&mut self, kernel: Option<crate::occlusion::kernel::Cache>) {
        self.shadows.kernel = kernel;
    }

    pub fn set_terrain_map(&mut self, map: BrickMap) {
        self.invalidate_query();
        self.map = Some(map);
        self.terrain_upload_pending = true;
    }

    pub fn terrain_ray(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        far: f32,
    ) -> Result<Option<isometer_lens::BrickRayHit>, isometer_lens::BrickRayError> {
        crate::query::snapshot::nearest_terrain(
            self.map
                .iter()
                .map(|m| (m, self.terrain_cell))
                .chain(self.outer_map()),
            origin,
            direction,
            far,
        )
    }

    pub fn render(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: SceneFrame<'_>,
        host: &mut dyn SceneHost,
    ) -> Result<SceneStats, String> {
        self.render_with_outer(encoder, frame, host, None)
    }

    pub fn render_with_outer(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: SceneFrame<'_>,
        host: &mut dyn SceneHost,
        outer: Option<&dyn TerrainSource>,
    ) -> Result<SceneStats, String> {
        let result = self.render_frame(encoder, frame, host, outer);
        if result.is_err() {
            self.abandon_frame();
        }
        result
    }

    pub fn abandon_frame(&mut self) {
        self.invalidate_query();
        self.terrain_diagnostics = None;
        self.terrain_upload_pending = true;
        self.hybrid.inactive(&self.queue);
        if let Some(outer) = &mut self.outer {
            outer.pending = true;
        }
    }

    fn render_frame(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: SceneFrame<'_>,
        host: &mut dyn SceneHost,
        outer: Option<&dyn TerrainSource>,
    ) -> Result<SceneStats, String> {
        self.outer_drawn = false;
        self.invalidate_query();
        self.terrain_diagnostics = None;
        let mut full = self.terrain_upload_pending;
        let mut slots = Vec::new();
        if let Some(source) = frame.terrain {
            if self.map.is_none() {
                self.map = Some(source.brick_map()?);
                full = true;
                self.terrain_upload_pending = true;
            } else {
                self.terrain_upload_pending = true;
                let map = self.map.as_mut().expect("map present");
                match source.refresh(map, frame.dirty)? {
                    TerrainRefresh::Current => self.terrain_upload_pending = full,
                    TerrainRefresh::Slots(moved) => slots = moved,
                    TerrainRefresh::Full => full = true,
                }
            }
        }
        let change = if full {
            BrickChange::Full
        } else {
            BrickChange::Slots(&slots)
        };
        let camera = frame.camera;
        let cell = frame.terrain.map_or(1.0, |s| s.cell_size());
        if !cell.is_finite() || cell < 1.0 { return Err("invalid terrain cell size".into()); }
        self.terrain_cell = cell;
        let scaled = coordinates::camera(camera,cell);
        let trace_camera = scaled.trace().ok_or("invalid scene camera")?;

        if frame.capsules.is_none() {
            let mut matrix = self.draw_bodies(encoder, &frame, host, if full { None } else { Some(&slots) })?;
            for column in matrix.iter_mut().take(3) { for v in column { *v *= cell; } }
            if frame.terrain.is_none()
                || (self.bodies.isolated && self.bodies.stats.fallback_bodies == 0)
            {
                host.encode_body_tenant(encoder, &mut self.bodies, camera)?;
                self.draw_glyphs(encoder, camera);
                self.copy_to_display(encoder);
                self.complete_query_frame(camera, false);
                return Ok(SceneStats::default());
            }
            let outer_prepass = if let Some(source) = outer {
                Some(self.draw_outer_prepass(encoder, source, &frame)?)
            } else {
                None
            };
            self.copy_to_prepass(encoder);
            let revision = frame.terrain.expect("terrain present").revision();
            let roster:Vec<_> = host.roster().iter().map(|p| coordinates::pose(p,cell)).collect();
            let played = host.played().map(|p| coordinates::pose(p,cell));
            let Self {
                page_tracer,
                map,
                bodies,
                traced_view,
                prepass_colour,
                prepass_colour_view,
                prepass_depth,
                prepass_depth_view,
                terrain_palette,
                light,
                ..
            } = &mut *self;
            let mut input = BrickFrameInput::for_camera(
                map.as_ref().expect("map present"),
                BrickRevision(revision),
                trace_camera,
                &frame.grade,
            )
            .changed(change)
            .with_clip_from_world(matrix)
            .with_sightline(scaled.sightline)
            .with_roster(&roster);
            input.terrain_appearance = coordinates::appearance(frame.terrain_appearance,cell);
            input.terrain_palette = terrain_palette.as_ref();
            let light = coordinates::light(light, camera.centre, cell);
            input.light = Some(&light);
            if let Some(pose) = &played {
                input = input.with_pose(pose);
            }
            let mut near_diag = page_tracer
                .encode_with_prepass(
                    encoder,
                    traced_view,
                    &bodies.depth_view,
                    Some((
                        prepass_colour,
                        prepass_colour_view,
                        prepass_depth,
                        prepass_depth_view,
                    )),
                    false,
                    input,
                )
                .map_err(|error| error.to_string())?;
            if let Some(outer::OuterPrepass::Drawn(outer_diag)) = outer_prepass {
                outer::merge_diagnostics(&mut near_diag, outer_diag);
            }
            self.terrain_diagnostics = Some(near_diag);
            if let (Some(source), Some(outer::OuterPrepass::Deferred { full: ofull, slots: oslots })) =
                (outer, outer_prepass)
            {
                self.draw_outer_deferred(encoder, source, &frame, ofull, &oslots)?;
            }
        } else {
            self.hybrid.inactive(&self.queue);
            self.prepare_shadows(host, None, if full { None } else { Some(&slots) }, Some(cell));
            let capsules = frame.capsules.expect("capsule frame");
            let roster:Vec<_> = capsules.roster.iter().map(|p| coordinates::pose(p,cell)).collect();
            let played = capsules.played.map(|p| coordinates::pose(p,cell));
            let revision = frame
                .terrain
                .ok_or("a capsule frame still needs terrain")?
                .revision();
            let Self {
                tracer,
                map,
                bodies,
                traced_view,
                terrain_palette,
                light,
                ..
            } = &mut *self;
            let mut input = BrickFrameInput::for_camera(
                map.as_ref().expect("map present"),
                BrickRevision(revision),
                trace_camera,
                &frame.grade,
            )
            .changed(change)
            .with_sightline(scaled.sightline)
            .with_roster(&roster);
            input.terrain_appearance = coordinates::appearance(frame.terrain_appearance,cell);
            input.terrain_palette = terrain_palette.as_ref();
            let light = coordinates::light(light, camera.centre, cell);
            input.light = Some(&light);
            if let Some(pose) = &played {
                input = input.with_pose(pose);
            }
            let diagnostics = if outer.is_some() {
                drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("clear capsule terrain depth"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &bodies.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                }));
                tracer.encode_with_depth(
                    encoder,
                    traced_view,
                    &bodies.depth_view,
                    input.with_clip_from_world(scaled.clip_from_world()),
                )
            } else {
                tracer.encode(encoder, traced_view, input)
            };
            self.terrain_diagnostics = Some(diagnostics.map_err(|e| e.to_string())?);
            if let Some(source) = outer {
                self.draw_outer_after_capsules(encoder, source, &frame)?;
            }
        }
        self.terrain_upload_pending = false;
        if frame.capsules.is_none() {
            host.encode_body_tenant(encoder, &mut self.bodies, camera)?;
            self.draw_glyphs(encoder, camera);
        }
        self.copy_to_display(encoder);
        if frame.capsules.is_none() {
            self.complete_query_frame(camera, true);
        }
        Ok(SceneStats {
            terrain: self.terrain_diagnostics,
            terrain_drawn: true,
        })
    }

    fn draw_glyphs(&self, encoder: &mut wgpu::CommandEncoder, camera: SlabCamera) {
        if let Some(glyphs) = &self.glyphs {
            glyphs.draw(
                &self.queue,
                encoder,
                &self.traced_view,
                &self.bodies.depth_view,
                camera,
            );
        }
    }

    fn copy_to_prepass(&self, encoder: &mut wgpu::CommandEncoder) {
        let extent = wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        encoder.copy_texture_to_texture(
            self.traced.as_image_copy(),
            self.prepass_colour.as_image_copy(),
            extent,
        );
        encoder.copy_texture_to_texture(
            self.bodies.depth_texture().as_image_copy(),
            self.prepass_depth.as_image_copy(),
            extent,
        );
    }

    fn copy_to_display(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.copy_texture_to_texture(
            self.traced.as_image_copy(),
            self.display.as_image_copy(),
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
    }
}

pub(crate) fn target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    label: &str,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    (texture, view)
}
