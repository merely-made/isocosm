pub(crate) mod bodies;
mod camera;
mod capture;
mod capsules;
mod host;
pub mod host_device;
use host::SectionHost;
pub mod light;
mod smooth;
mod tenant;
pub use capsules::{pose_of, roster_of};
pub use light::{SunSource, shadowed};
mod terrain;
pub use terrain::{TerrainStyle, terrain_cell};
mod inspection;
pub mod perspective;
mod view;

pub use bodies::{BodyMode, DEFAULT_BODY_BUDGET, DEFAULT_LIGHT_STEP};
pub use inspection::BodySelection;
pub use isometer::BodyFrameStats;

pub use camera::{CameraMode, Framing, OBLIQUE_DEGREES, SLAB_DEPTH, TERRARIUM_DEGREES};
pub use isometer::SlabWindow;

use isometer::core::BodyDocument;
use isometer::core::ground::Ground;
use isometer::lens::{CritterPose, Grade};
use isometer::render::composite::Composite;
use isometer::{
    CapsuleFrame, DeclaredExtentVolumes, GroundTerrain, PagedTerrain, Residency, ResidencySettings,
    Scene, SceneFrame, SceneVolumes, framed_bricks,
};

pub const SLAB_HALF_HEIGHT: f32 = 28.0;
const PALETTE: u32 = 3;

pub const PAN_STEP: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pan {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug)]
pub struct PlacedBody {
    pub id: u64,
    pub document: BodyDocument,
    pub at: [i32; 3],
    pub physical: Option<mesocosm_runtime::spatial::Pose>,
    pub walks: Vec<Walk>,
    pub tint: [f32; 3],
    pub parts: Vec<isometer::PartSkin>,
    pub materials: Vec<isometer::render::PartMaterial>,
    pub palette: Vec<isometer::PaletteColour>,
    pub alive: bool,
    pub display: Option<isometer::BodyDisplay>,
}

#[derive(Clone)]
pub struct SiteScene {
    pub site: u64,
    pub ground: Ground,
    pub window: isometer::space::volume::Volume,
    pub bodies: Vec<PlacedBody>,
    pub played: Option<u64>,
    pub volumes: DeclaredExtentVolumes,
    pub walking: Option<cosmograph::spatial::embodiment::Walking>,
}

#[derive(Clone, Debug)]
pub struct Walk {
    pub poses: [cosmograph::spatial::Pose; 2],
    pub stride: Option<isometer::core::legs::Stride>,
    pub fraction_milli: Option<u32>,
    pub step_seconds: Option<f32>,
}
impl From<[cosmograph::spatial::Pose; 2]> for Walk {
    fn from(poses: [cosmograph::spatial::Pose; 2]) -> Self {
        Self {
            poses,
            stride: None,
            fraction_milli: None,
            step_seconds: None,
        }
    }
}

pub(crate) use bodies::body_volumes;

impl SiteScene {
    pub fn at(&self, id: u64) -> Option<[i32; 3]> {
        self.body(id).map(|b| b.at)
    }

    pub fn body(&self, id: u64) -> Option<&PlacedBody> {
        self.bodies.iter().find(|b| b.id == id)
    }
}

#[derive(Clone, Copy)]
pub struct SectionFrame<'a> {
    pub scene: &'a SiteScene,
    pub dirty: &'a [[i16; 3]],
    pub centre: [f32; 3],
    pub pose: Option<&'a CritterPose>,
    pub roster: &'a [CritterPose],
}
pub const DEFAULT_AMBIENT_OCCLUSION: f32 = 0.5;

pub struct Section {
    device: wgpu::Device,
    queue: wgpu::Queue,
    scene: Scene,
    residency: std::cell::RefCell<Residency>,
    columns: Option<isometer::ColumnTerrain>,
    horizon: Option<isometer::HorizonResidency<isometer::VolumeBacking>>,
    outer_residency: std::cell::RefCell<Residency>,
    horizon_stats: isometer::HorizonStats,
    column_half: f32,
    body_tenant: tenant::BodyTenant,
    grade: Grade,
    terrain_appearance: Option<isometer::lens::TerrainAppearance>,
    width: u32,
    height: u32,
    half_height: f32,
    mode: CameraMode,
    view_depth: Option<f32>,
    perspective: Option<isometer::SlabCamera>,
    custom_forward: Option<[f32; 3]>,
    body_mode: BodyMode,
    body_budget: usize,
    host_bodies: bodies::HostBodies,
    composite: Composite,
}

impl Section {
    pub fn animating(&self) -> bool {
        (self.body_mode == BodyMode::Smooth && self.body_tenant.animating())
            || (self.body_mode == BodyMode::Hybrid && self.scene.hybrid_needs_frame())
    }
    pub fn new(
        host: &::tenant::HostDevice,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        _ground: &Ground,
        framing: Framing,
    ) -> Result<Self, String> {
        let (device, queue) = (host.device.clone(), host.queue.clone());
        let composite = Composite::new(&device, format);
        let mut scene = Scene::new(device.clone(), queue.clone(), width, height)?;
        let residency = std::cell::RefCell::new(Residency::new(
            ResidencySettings::default(),
            scene.atlas_limits(),
        ));
        let band_limits = scene.atlas_limits();
        let outer_residency =
            std::cell::RefCell::new(Residency::new(ResidencySettings::default(), band_limits));
        scene.bodies_mut().preview_depth = SLAB_DEPTH;
        Ok(Self {
            device,
            queue,
            scene,
            residency,
            columns: None,
            horizon: None,
            outer_residency,
            horizon_stats: Default::default(),
            column_half: 0.0,
            body_tenant: tenant::BodyTenant::new(host, [width, height]),
            grade: Grade::retro(PALETTE),
            terrain_appearance: None,
            width,
            height,
            half_height: half_height_or_default(framing.half_height),
            mode: framing.mode,
            view_depth: None,
            perspective: None,
            custom_forward: None,
            body_mode: BodyMode::default(),
            body_budget: DEFAULT_BODY_BUDGET,
            host_bodies: bodies::HostBodies::new(),
            composite,
        })
    }

    pub fn set_ground(&mut self, _ground: &Ground) -> Result<(), String> {
        self.columns = None;
        self.horizon = None;
        self.horizon_stats = Default::default();
        self.outer_residency.borrow_mut().rebuild();
        self.residency.borrow_mut().rebuild();
        self.invalidate_query();
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if self.width == width.max(1) && self.height == height.max(1) {
            return;
        }
        self.width = width.max(1);
        self.height = height.max(1);
        self.scene.resize(self.width, self.height);
        self.body_tenant
            .resize(&self.device, [self.width, self.height]);
    }

    fn aspect(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }

    pub fn mode(&self) -> CameraMode {
        self.mode
    }

    pub fn configure_bodies(&mut self, mode: BodyMode, budget: usize) {
        if self.body_mode != mode || self.body_budget != budget.max(1) {
            self.invalidate_query();
        }
        self.body_mode = mode;
        self.body_budget = budget.max(1);
        if mode == BodyMode::Capsules {
            self.scene.bodies_mut().clear_inspection();
        }
    }

    pub fn cached_bodies(&self) -> usize {
        self.scene.cached_bodies()
    }

    pub fn body_stats(&self) -> BodyFrameStats {
        self.scene.bodies().stats.clone()
    }

    pub fn hybrid_stats(&self) -> isometer::hybrid::HybridStats {
        self.scene.hybrid_stats()
    }

    pub fn terrain_stats(&self) -> isometer::ResidencyStats {
        let mut stats = self.residency.borrow().stats();
        if self.horizon.is_some() {
            let outer = self.outer_residency.borrow().stats();
            stats.resident += outer.resident;
            stats.capacity += outer.capacity;
            stats.loaded += outer.loaded;
            stats.evicted += outer.evicted;
            stats.refreshed += outer.refreshed;
            stats.overflow += outer.overflow;
            stats.rebuilt = stats.rebuilt.or(outer.rebuilt);
            stats.horizon = self.horizon_stats;
        }
        stats
    }

    pub(crate) fn terrain_diagnostics(&self) -> Option<isometer::lens::BrickDiagnostics> {
        self.scene.terrain_diagnostics()
    }
    pub(crate) fn terrain_changes(&self) -> u64 {
        self.residency.borrow().changes() + self.outer_residency.borrow().changes()
    }

    pub fn set_body_light(&mut self, intensity: f32) {
        self.body_tenant.set_light(intensity);
    }

    pub fn set_ambient_occlusion(&mut self, weight: f32) {
        self.scene.set_ambient_occlusion(weight);
    }

    pub fn set_sky(&mut self, block: isometer::LightBlock) -> Result<(), String> {
        self.scene
            .set_light(block.clone())
            .map_err(|error| format!("sky: {error}"))?;
        self.body_tenant.set_block(block);
        Ok(())
    }

    pub fn body_view(&self) -> Option<wgpu::TextureView> {
        (self.body_mode == BodyMode::Smooth).then(|| self.body_tenant.view())
    }

    pub fn half_height(&self) -> f32 {
        self.half_height
    }

    pub fn set_half_height(&mut self, half: f32) {
        let half = half_height_or_default(half);
        if self.half_height != half {
            self.invalidate_query();
            self.half_height = half;
        }
    }

    pub fn slab_window(&self, centre: [f32; 3]) -> SlabWindow {
        self.view(centre).window()
    }

    pub fn last_roster_members(&self) -> u32 {
        let stats = &self.scene.bodies().stats;
        if self.body_mode != BodyMode::Capsules {
            return (stats.voxel_bodies + stats.fallback_bodies)
                .saturating_sub(usize::from(stats.controlled_drawn)) as u32;
        }
        self.scene
            .last_trace_diagnostics()
            .map_or(0, |diagnostics| diagnostics.roster_members)
    }

    pub fn last_roster_capsules_dropped(&self) -> u32 {
        self.scene
            .last_trace_diagnostics()
            .map_or(0, |diagnostics| diagnostics.roster_capsules_dropped)
    }

    pub fn render(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: SectionFrame<'_>,
    ) -> Result<(), String> {
        let profile_start = std::time::Instant::now();
        self.bind_terrain_materials(frame.scene.window.materials);
        self.register_palettes(frame.scene);
        let camera = self.view(frame.centre);
        let ground_source = GroundTerrain(&frame.scene.ground);
        let paged = frame.scene.window.is_paged();
        if paged
            && frame.scene.window.chart.is_none()
            && (self.columns.is_none() || self.column_half != self.half_height)
        {
            self.columns = Some(isometer::ColumnTerrain::new(
                frame.scene.window.clone(),
                terrain_cell(self.half_height),
            ));
            self.column_half = self.half_height;
            self.residency.borrow_mut().rebuild();
        }
        let voxels = self.body_mode != BodyMode::Capsules;
        let scene_bodies = if voxels {
            self.scene_bodies(frame.scene)
        } else {
            Vec::new()
        };
        let charted = frame.scene.window.chart.is_some();
        let limits = self.scene.atlas_limits();
        if !charted {
            self.residency.borrow_mut().set_limits(limits);
        }
        let capacity = limits.max_bricks();
        let both;
        let single;
        let (source, framed): (&dyn isometer::BrickSource, &isometer::FramedBricks);
        let mut outer = None;
        let mut camera = camera;
        if charted {
            let horizon = self
                .horizon
                .get_or_insert_with(|| isometer::HorizonResidency::new(frame.scene.window.clone()));
            both = horizon.frame(
                camera,
                terrain_cell(self.half_height),
                limits,
            )?;
            for (pool, max_atlas_bytes) in [&self.residency, &self.outer_residency].into_iter().zip(both.2.atlas_bytes) {
                pool.borrow_mut().set_limits(isometer::lens::AtlasLimits { max_atlas_bytes, ..limits });
            }
            if both.2.cell != self.horizon_stats.cell || both.2.anchor != self.horizon_stats.anchor {
                self.residency.borrow_mut().rebuild();
                self.outer_residency.borrow_mut().rebuild();
            } else if (both.2.examined_radius, both.2.examined_centre)
                != (self.horizon_stats.examined_radius, self.horizon_stats.examined_centre) {
                self.outer_residency.borrow_mut().rebuild();
            }
            self.horizon_stats = both.2;
            camera = both.0[0].rebased_camera(camera);
            source = &both.0[0];
            framed = &both.1[0];
            if !both.1[1].keys.is_empty() {
                outer = Some(PagedTerrain::new(
                    &self.outer_residency,
                    &both.0[1],
                    &both.1[1],
                    frame.scene.ground.revision(),
                ));
            }
        } else if paged {
            let columns = self.columns.as_mut().expect("paged terrain");
            let previous = columns.cell;
            single = columns.frame(camera, 8., capacity);
            if previous != columns.cell {
                self.residency.borrow_mut().rebuild();
            }
            source = columns;
            framed = &single;
        } else {
            single = framed_bricks(camera, 8., &ground_source, capacity);
            source = &ground_source;
            framed = &single;
        }
        let cell = source.cell_size();
        let (grade, appearance, budget) = (self.grade, self.terrain_appearance, self.body_budget);
        let Self {
            scene,
            residency,
            host_bodies,
            body_tenant,
            ..
        } = self;
        let framing_us = profile_start.elapsed().as_micros();
        let terrain = PagedTerrain::new(residency, source, framed, frame.scene.ground.revision());
        let mut host = SectionHost {
            bodies: host_bodies,
            scene: frame.scene,
            tenant: body_tenant,
            mode: self.body_mode,
        };
        let boxes;
        let volumes = if self.body_mode == BodyMode::Boxes {
            boxes = DeclaredExtentVolumes::from_documents(
                frame.scene.bodies.iter().map(|body| &body.document),
                isometer::render::geometry::NEUTRAL_MATERIAL,
            );
            &boxes
        } else {
            &frame.scene.volumes
        };
        scene.render_with_outer(
            encoder,
            SceneFrame {
                camera,
                bodies: &scene_bodies,
                volumes: SceneVolumes::DeclaredSolid(volumes),
                terrain: Some(&terrain),
                dirty: frame.dirty,
                grade,
                terrain_appearance: appearance,
                body_budget: budget,
                capsules: (!voxels).then_some(CapsuleFrame {
                    roster: frame.roster,
                    played: frame.pose,
                }),
            },
            &mut host,
            outer.as_ref().map(|s| s as &dyn isometer::TerrainSource),
        )?;
        if std::env::var_os("MESOCOSM_PROFILE_ACTIVE").is_some_and(|v| v=="1") {
            eprintln!("[mesocosm-terrain] cell={cell} bricks={} overflow={} framing={}us encode={}us",
                framed.keys.len(),framed.overflow,framing_us,profile_start.elapsed().as_micros()-framing_us);
        }
        Ok(())
    }

    pub fn display_texture(&self) -> &wgpu::Texture {
        self.scene.display_texture()
    }
}

pub fn half_height_or_default(configured: f32) -> f32 {
    if configured > 0.0 {
        configured
    } else {
        SLAB_HALF_HEIGHT
    }
}

pub fn centre_on(at: [i32; 3], pan: Pan, half_height: f32, mode: CameraMode) -> [f32; 3] {
    if mode.is_surface() {
        let [right, up, _] = mode.basis();
        return [0, 1, 2].map(|i| at[i] as f32 + right[i] * pan.x + up[i] * pan.y);
    }
    let floor = mode.vertical_half(half_height_or_default(half_height));
    [
        at[0] as f32 + pan.x,
        (at[1] as f32 + pan.y).max(floor),
        at[2] as f32,
    ]
}
