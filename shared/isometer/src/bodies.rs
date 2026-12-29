use std::collections::BTreeMap;

use isometer_core::{BodyDocument, PartId};
use isometer_mesh::{BodyDependencyRevision, BodyMesh, LiveBodyProjector, MeshError, VolumeMap};
use isometer_render::live_body::{LiveBody, LiveBodyRenderer};
pub use isometer_render::live_body::{BodyGeometry, MarchSettings, PartDamage};

pub use isometer_render::light::{Ambient, LightBlock, LightError, PointLight, Sun};
pub use isometer_render::live_body::{BodyDisplay, MaterialPalette, PaletteColour};

use crate::camera::{SlabCamera, SlabWindow};
use crate::volumes::DeclaredExtentVolumes;

mod eye;
mod hybrid;
pub mod motor;
mod skin;
pub(crate) use hybrid::HybridBody;
pub use motor::{FootContact, GaitRow, MotorCircuit, MotorInput, MotorState, sample_terrain_height};
pub use skin::BodyMotion;
pub use eye::{below_the_eye, eye_of};
pub(crate) mod placement;
mod snapshot;
mod surfaces;
pub use placement::BodyFrameStats;
pub(crate) use placement::{body_origin, depth_target, distance, intersects};
pub(crate) use snapshot::BodyQueries;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubjectKey(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartAddress {
    pub subject: SubjectKey,
    pub part: PartId,
    pub revision: BodyDependencyRevision,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub position: [f32; 3],
    pub yaw_radians: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SceneBody<'a> {
    pub subject: SubjectKey,
    pub document: &'a BodyDocument,
    pub pose: Pose,
    pub scale: f32,
    pub grounded: bool,
    pub tint: [f32; 3],
    pub materials: &'a [isometer_render::PartMaterial],
    pub always_visible: bool,
    pub damage: &'a [PartDamage],
}

impl SceneBody<'_> {
    pub fn origin(&self) -> [f32; 3] {
        body_origin(self)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum SceneVolumes<'a> {
    Voxels(&'a VolumeMap),
    DeclaredSolid(&'a DeclaredExtentVolumes),
}

#[derive(Clone)]
struct PlacedBody {
    subject: SubjectKey,
    revision: BodyDependencyRevision,
    document: BodyDocument,
    mesh: BodyMesh,
    materials: Vec<isometer_render::PartMaterial>,
    origin: [f32; 3],
    scale: f32,
    yaw_radians: f32,
    tint: [f32; 3],
    bounds: ([f32; 3], [f32; 3]),
    always_visible: bool,
    palette: Vec<PaletteColour>,
    damage: Vec<PartDamage>,
    pattern_seed: u32,
    motion_seed: u64,
}

impl PlacedBody {
    fn live(&self) -> LiveBody<'_> {
        LiveBody {
            mesh: &self.mesh,
            materials: &self.materials,
            palette: (!self.palette.is_empty()).then(|| MaterialPalette::new(&self.palette)),
            origin: self.origin,
            scale: self.scale,
            yaw_radians: self.yaw_radians,
            tint: self.tint,
            focused: false,
            selected_part: None,
            damage: &self.damage,
            skin: None,
            pattern_seed: self.pattern_seed,
        }
    }
}

pub struct BodyLayer {
    projector: LiveBodyProjector,
    renderer: LiveBodyRenderer,
    placed: Vec<PlacedBody>,
    palettes: BTreeMap<SubjectKey, Vec<PaletteColour>>,
    pattern_seeds: BTreeMap<SubjectKey, u32>,
    motion_seeds: BTreeMap<SubjectKey, u64>,
    motion_states: BTreeMap<SubjectKey, BodyMotion>,
    skin_cache: skin::SkinCache,
    surfaces: BTreeMap<SubjectKey, isometer_render::implicit::Surface>,
    pub stats: BodyFrameStats,
    pub budget: usize,
    pub isolated: bool,
    pub preview_depth: f32,
    focus_subject: Option<SubjectKey>,
    selected: Option<PartAddress>,
    depth: wgpu::Texture,
    pub depth_view: wgpu::TextureView,
    styles: BTreeMap<SubjectKey, BodyDisplay>,
    starved: std::collections::BTreeSet<SubjectKey>,
    shadows: Option<wgpu::BindGroup>,
}

impl BodyLayer {
    pub fn render_bodies(&self) -> impl Iterator<Item = (SubjectKey, LiveBody<'_>)> {
        self.placed.iter().map(|body| {
            let mut live = body.live();
            live.focused = self.focus_subject == Some(body.subject);
            live.selected_part = self.selected.and_then(|address| {
                (address.subject == body.subject && address.revision == body.revision)
                    .then_some(address.part)
            });
            (body.subject, live)
        })
    }

    pub fn new(device: &wgpu::Device, width: u32, height: u32, preview_depth: f32) -> Self {
        let (depth, depth_view) = depth_target(device, width, height);
        Self {
            projector: LiveBodyProjector::default(),
            renderer: LiveBodyRenderer::new(device, isometer_lens::FRAME_FORMAT, 256),
            placed: Vec::new(),
            palettes: BTreeMap::new(),
            pattern_seeds: BTreeMap::new(),
            motion_seeds: BTreeMap::new(),
            motion_states: BTreeMap::new(),
            skin_cache: skin::SkinCache::new(),
            surfaces: BTreeMap::new(),
            stats: BodyFrameStats::default(),
            budget: 1,
            isolated: false,
            preview_depth,
            focus_subject: None,
            selected: None,
            depth,
            depth_view,
            styles: BTreeMap::new(),
            starved: Default::default(),
            shadows: None,
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        (self.depth, self.depth_view) = depth_target(device, width, height);
    }

    pub fn depth_texture(&self) -> &wgpu::Texture {
        &self.depth
    }

    pub fn cached_bodies(&self) -> usize {
        self.projector.cached_mesh_count()
    }

    pub fn set_palette(&mut self, subject: SubjectKey, colours: Option<Vec<PaletteColour>>) {
        match colours {
            Some(colours) => self.palettes.insert(subject, colours),
            None => self.palettes.remove(&subject),
        };
    }

    pub fn palette(&self, subject: SubjectKey) -> Option<&[PaletteColour]> {
        self.palettes.get(&subject).map(Vec::as_slice)
    }

    pub fn clear_palettes(&mut self) {
        self.palettes.clear();
        self.pattern_seeds.clear();
        self.motion_seeds.clear();
        self.motion_states.clear();
        self.skin_cache.clear();
    }

    pub fn set_motion_seed(&mut self, subject: SubjectKey, seed: Option<u64>) {
        match seed.filter(|&s| s != 0) {
            Some(seed) => self.motion_seeds.insert(subject, seed),
            None => self.motion_seeds.remove(&subject),
        };
    }

    pub fn motion_seed(&self, subject: SubjectKey) -> Option<u64> {
        self.motion_seeds.get(&subject).copied()
    }

    pub fn set_body_motion(&mut self, subject: SubjectKey, motion: Option<BodyMotion>) {
        match motion {
            Some(m) => self.motion_states.insert(subject, m),
            None => self.motion_states.remove(&subject),
        };
    }

    pub fn set_skinning_enabled(&mut self, enabled: bool) {
        self.skin_cache.enabled = enabled;
    }

    pub fn set_pattern_seed(&mut self, subject: SubjectKey, seed: Option<u32>) {
        match seed.filter(|&s| s != 0) {
            Some(seed) => self.pattern_seeds.insert(subject, seed),
            None => self.pattern_seeds.remove(&subject),
        };
    }

    pub fn pattern_seed(&self, subject: SubjectKey) -> Option<u32> {
        self.pattern_seeds.get(&subject).copied()
    }

    pub fn clear_inspection(&mut self) {
        self.placed.clear();
        self.surfaces.clear();
        self.selected = None;
    }

    pub fn drawn(&self) -> impl Iterator<Item = SubjectKey> + '_ {
        self.placed.iter().map(|body| body.subject)
    }

    pub fn drawn_materials(&self) -> impl Iterator<Item = &[isometer_render::PartMaterial]> + '_ {
        self.placed.iter().map(|body| body.materials.as_slice())
    }

    pub fn take_drawn(&mut self) -> Vec<SubjectKey> {
        let subjects: Vec<_> = self.drawn().collect();
        self.stats.voxel_bodies = 0;
        self.stats.voxel_parts = 0;
        self.stats.material_parts = 0;
        self.stats.secretory_parts = 0;
        self.stats.projection_failures += 1;
        self.placed.clear();
        self.surfaces.clear();
        subjects
    }

    pub fn presentation_bounds(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
    ) -> Result<Option<([f32; 3], [f32; 3])>, String> {
        let (mesh, _) = self
            .project(body, volumes)
            .map_err(|error| format!("body projection: {error:?}"))?;
        isometer_render::live_body::body_bounds(posed(body, &mesh))
            .map_err(|error| format!("body bounds: {error:?}"))
    }

    pub fn part_bounds(&self, subject: SubjectKey, part: PartId) -> Option<([f32; 3], [f32; 3])> {
        if let Some(surface) = self.surfaces.get(&subject) {
            return surface.part_bounds(part);
        }
        let placed = self.placed.iter().find(|body| body.subject == subject)?;
        eye::part_box(placed.live(), &placed.mesh, part)
    }

    pub fn pick(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        far: f32,
        clip: isometer_render::ClipSlab,
    ) -> Result<
        Option<(PartAddress, isometer_render::live_body::BodyHit)>,
        isometer_render::live_body::BodyQueryError,
    > {
        self.query_view().pick(origin, direction, far, clip)
    }

    pub fn select_part(
        &self,
        subject: SubjectKey,
        current: Option<PartAddress>,
        backwards: bool,
    ) -> Option<PartAddress> {
        self.query_view().select_part(subject, current, backwards)
    }

    pub fn validate_address(
        &mut self,
        address: PartAddress,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
    ) -> bool {
        if body.subject != address.subject {
            return false;
        }
        let Some(revision) =
            self.placed
                .iter()
                .find(|placed| {
                    placed.subject == address.subject
                        && placed.revision == address.revision
                        && placed.mesh.placements.iter().any(|part| {
                            part.part == address.part && drawable(&placed.mesh, part.part)
                        })
                })
                .map(|placed| placed.revision)
        else {
            return false;
        };
        self.project(body, volumes).is_ok_and(|(mesh, current)| {
            current == revision
                && mesh
                    .placements
                    .iter()
                    .any(|part| part.part == address.part && drawable(&mesh, part.part))
        })
    }

    pub fn set_focus(
        &mut self,
        subject: Option<SubjectKey>,
        selected: Option<PartAddress>,
    ) -> bool {
        let changed = self.focus_subject != subject || self.selected != selected;
        self.focus_subject = subject;
        self.selected = selected;
        changed
    }

    pub(crate) fn project(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
    ) -> Result<(BodyMesh, BodyDependencyRevision), MeshError> {
        match volumes {
            SceneVolumes::Voxels(map) => self.projector.project_body(body.document, map),
            SceneVolumes::DeclaredSolid(solid) => self.projector.project_body(body.document, solid),
        }
    }

    pub fn prepare(
        &mut self,
        bodies: &[SceneBody<'_>],
        volumes: SceneVolumes<'_>,
        window: SlabWindow,
        mut fallback: impl FnMut(&SceneBody<'_>, &mut BodyFrameStats),
    ) {
        self.placed.clear();
        self.surfaces.clear();
        self.stats = BodyFrameStats::default();
        let mut candidates: Vec<_> = bodies
            .iter()
            .filter(|body| !self.isolated || body.always_visible)
            .filter(|body| body.document.living().next().is_some())
            .collect();
        candidates.sort_by(|a, b| {
            (!a.always_visible)
                .cmp(&!b.always_visible)
                .then_with(|| {
                    distance(a.pose.position, window.centre)
                        .total_cmp(&distance(b.pose.position, window.centre))
                })
                .then(a.subject.cmp(&b.subject))
        });
        self.stats.candidates = candidates.len();
        let candidate_count = candidates.len();
        for (index, body) in candidates.into_iter().enumerate() {
            if self.placed.len() + self.stats.fallback_bodies >= self.budget {
                self.stats.omitted_bodies += candidate_count - index;
                break;
            }
            match self.project(body, volumes) {
                Ok((mesh, revision)) => {
                    let mut placed = PlacedBody {
                        subject: body.subject,
                        revision,
                        document: body.document.clone(),
                        mesh,
                        materials: Vec::new(),
                        origin: body_origin(body),
                        scale: body.scale,
                        yaw_radians: body.pose.yaw_radians,
                        tint: body.tint,
                        bounds: Default::default(),
                        always_visible: body.always_visible,
                        palette: self
                            .palettes
                            .get(&body.subject)
                            .cloned()
                            .unwrap_or_default(),
                        damage: body.damage.to_vec(),
                        pattern_seed: self
                            .pattern_seeds
                            .get(&body.subject)
                            .copied()
                            .unwrap_or(0),
                        motion_seed: self
                            .motion_seeds
                            .get(&body.subject)
                            .copied()
                            .unwrap_or(0),
                    };
                    match isometer_render::live_body::body_bounds(placed.live()) {
                        Ok(Some(bounds)) if body.always_visible || intersects(bounds, window) => {
                            placed.bounds = bounds;
                        },
                        Ok(_) => {
                            self.stats.candidates -= 1;
                            continue;
                        },
                        Err(error) => {
                            self.stats.last_error = Some(format!("body bounds: {error:?}"));
                            self.stats.projection_failures += 1;
                            fallback(body, &mut self.stats);
                            continue;
                        },
                    }
                    self.stats.material_parts += body
                        .materials
                        .iter()
                        .map(|m| m.part)
                        .collect::<std::collections::BTreeSet<_>>()
                        .len();
                    self.stats.controlled_drawn |= body.always_visible;
                    self.stats.voxel_parts += placed.mesh.placement_count();
                    self.stats.voxel_bodies += 1;
                    placed.materials = body.materials.to_vec();
                    self.placed.push(placed);
                },
                Err(error) => {
                    self.stats.last_error = Some(format!("critter {}: {error:?}", body.subject.0));
                    self.stats.projection_failures += 1;
                    self.stats.missing_volumes +=
                        usize::from(matches!(error, MeshError::MissingVolume { .. }));
                    fallback(body, &mut self.stats);
                },
            }
        }
    }

    pub fn motor_state(&self, subject: SubjectKey) -> Option<&MotorState> {
        self.skin_cache.motors.get(&subject)
    }

    pub(crate) fn prepare_motors(&mut self, terrain: Option<(&isometer_lens::BrickMap, f32)>) {
        self.skin_cache.clear_frame();
        self.stats.posed_joints = 0;
        self.stats.foot_contacts = 0;
        self.stats.planted_contacts = 0;
        self.stats.swinging_contacts = 0;
        for body in &self.placed {
            let mut motion = self
                .motion_states
                .get(&body.subject)
                .copied()
                .unwrap_or(BodyMotion {
                    motion_seed: body.motion_seed,
                    time_seconds: 0.0,
                    walk_phase: None,
                    walk_amplitude: 0.0,
                });
            if motion.motion_seed == 0 {
                motion.motion_seed = body.motion_seed;
            }
            let counts = self.skin_cache.step_body(
                body.subject,
                body.revision,
                &body.document,
                &body.mesh,
                body.origin,
                body.scale,
                body.yaw_radians,
                motion,
                terrain,
            );
            self.stats.posed_joints += counts.posed_joints;
            self.stats.foot_contacts += counts.foot_contacts;
            self.stats.planted_contacts += counts.planted_contacts;
            self.stats.swinging_contacts += counts.swinging_contacts;
        }
    }

    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        camera: SlabCamera,
    ) -> Result<[[f32; 4]; 4], String> {
        self.prepare_motors(None);
        self.draw_hybrid(device, queue, encoder, colour, camera, &BTreeMap::new())
    }

    pub(crate) fn draw_hybrid(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        camera: SlabCamera,
        coverage: &BTreeMap<SubjectKey, u32>,
    ) -> Result<[[f32; 4]; 4], String> {
        let matrix = camera.clip_from_world();
        let hybrid = !coverage.is_empty();
        let mut sprite_coverage = Vec::new();
        let mut styles = Vec::new();
        let bodies: Vec<_> = self
            .placed
            .iter()
            .filter_map(|body| {
                let weight = coverage.get(&body.subject).copied().unwrap_or(0);
                if weight == 16 {
                    return None;
                }
                if hybrid {
                    sprite_coverage.push(weight);
                }
                styles.push(self.styles.get(&body.subject).copied().unwrap_or_default());
                let mut live = body.live();
                live.focused = self.focus_subject == Some(body.subject);
                live.selected_part = self.selected.and_then(|address| {
                    (address.subject == body.subject && address.revision == body.revision)
                        .then_some(address.part)
                });
                live.skin = self.skin_cache.skin_pose(body.subject);
                Some(live)
            })
            .collect();
        let stats = self
            .renderer
            .draw_styled(
                device,
                queue,
                encoder,
                colour,
                &self.depth_view,
                matrix,
                Some(camera.clip()),
                &bodies,
                &styles,
                &sprite_coverage,
            )
            .map_err(|error| format!("voxel bodies: {error:?}"))?;
        self.stats.mesh_builds = stats.mesh_builds;
        self.stats.mesh_upload_bytes = stats.mesh_upload_bytes as u64;
        self.stats.march_upload_bytes = stats.march_upload_bytes as u64;
        (self.stats.march_loads, self.stats.marched, self.stats.unresident) = (stats.march_loads, stats.marched, stats.unresident);
        self.stats.instance_upload_bytes = stats.instance_upload_bytes as u64;
        self.stats.frame_upload_bytes = stats.frame_upload_bytes as u64;
        self.stats.draw_parts = stats.draw_parts;
        self.note_starved();
        Ok(matrix)
    }
}

pub(crate) fn posed<'a>(body: &SceneBody<'_>, mesh: &'a BodyMesh) -> LiveBody<'a> {
    let mut live = LiveBody::new(mesh, body_origin(body));
    live.scale = body.scale;
    live.yaw_radians = body.pose.yaw_radians;
    live
}

pub(crate) fn drawable(mesh: &BodyMesh, part: PartId) -> bool {
    mesh.placements
        .iter()
        .find(|placement| placement.part == part)
        .and_then(|placement| mesh.mesh_for(placement.volume))
        .is_some_and(|mesh| !mesh.quads.is_empty())
}
