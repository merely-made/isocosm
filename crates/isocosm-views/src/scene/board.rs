use std::collections::BTreeMap;

use isometer::lens::{BrickDiagnostics, Grade, TerrainAppearance};
use isometer::{
    BodySignature, FrameRequest, Pick, Pose, ResidencySettings, Scene, SceneBody, SceneFrame,
    SceneProducer, SceneSignature, SceneSource, SceneVolumes, SlabCamera, SubjectKey,
    TerrainSource,
};
use isocosm_core::{TileCoord, Token, TokenId};

use super::ground::{BoardGround, GroundCost};
use super::overlay::terrain_palette;
use super::tokens::{TokenBodies, owner_tint, yaw_of};
use super::view::BoardHandle;
use super::world::BoardWorld;
use crate::theme::{PANE_GROUND, hex_rgb};
mod hybrid;
mod family;
mod tokens;
pub(crate) use family::Leaf;
use tokens::{pose_of, token_class, token_subject};
pub use hybrid::BoardBodyQuality;
use hybrid::BoardHost;
pub(super) mod native;

pub const BOARD_SCENE_LEAF_KEY: u64 = 8002;

const BODY_BUDGET: usize = 256;

pub(super) fn board_grade() -> Grade {
    Grade {
        fog_start: 1.0,
        ..Grade::clay()
    }
}

pub(super) fn board_appearance() -> TerrainAppearance {
    let ground = hex_rgb(PANE_GROUND);
    TerrainAppearance {
        soil: ground,
        rock: ground,
        unknown: ground,
        sky: ground,
        underground: ground,
        section_centre: [0.0; 3],
        clearing_y: 0.0,
    }
}

#[cfg(test)]
pub(super) struct PlainHost;
#[cfg(test)]
impl isometer::SceneHost for PlainHost {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardPick {
    Token(TokenId),
    Tile {
        at: TileCoord,
        elevation: i32,
        top: bool,
    },
}

pub struct BoardSource {
    pub(crate) family: Option<Leaf>,
    publication: Option<family::Publication>,
    native: native::Cache,
    view: BoardHandle,
    tokens: TokenBodies,
    scene: Option<Scene>,
    scene_size: [u32; 2],
    ground: Option<BoardGround>,
    residency: ResidencySettings,
    atlas_budget: u64,
    palette_of: Option<(Vec<String>, Option<std::rc::Rc<super::site::SiteCells>>)>,
    world: Option<BoardWorld>,
    palettes: BTreeMap<SubjectKey, Option<u64>>,
    placeholders: usize,
    body_quality: BoardBodyQuality,
}

pub type BoardProducer = SceneProducer<BoardSource>;

impl BoardSource {
    pub fn new(view: BoardHandle) -> Self {
        Self {
            native: Default::default(),
            family: None,
            publication: None,
            view,
            tokens: TokenBodies::new(),
            scene: None,
            scene_size: [0; 2],
            ground: None,
            palette_of: None,
            world: None,
            palettes: BTreeMap::new(),
            placeholders: 0,
            body_quality: BoardBodyQuality::default(),
            residency: ResidencySettings::default(),
            atlas_budget: isometer::lens::ATLAS_BUDGET_BYTES,
        }
    }

    pub fn with_residency(mut self, settings: ResidencySettings) -> Self {
        self.set_residency(settings);
        self
    }

    pub fn set_residency(&mut self, settings: ResidencySettings) {
        self.residency = settings;
        if let Some(ground) = &mut self.ground {
            ground.set_residency(settings);
        }
    }

    pub fn residency(&self) -> ResidencySettings {
        self.residency
    }

    pub fn set_atlas_budget(&mut self, bytes: u64) {
        self.atlas_budget = bytes.max(128 * 1024);
    }

    pub fn atlas_device_budget(&self) -> Option<u64> {
        let mut limits = self.scene.as_ref()?.atlas_limits();
        limits.max_atlas_bytes = u64::MAX;
        let bricks = limits.max_bricks();
        Some(if bricks == 0 {
            0
        } else {
            (bricks as u64 + 1) * 512
        })
    }

    pub fn view(&self) -> &BoardHandle {
        &self.view
    }

    pub fn set_body_quality(&mut self, quality: BoardBodyQuality) {
        self.body_quality = quality;
    }

    pub fn hybrid_stats(&self) -> Option<super::BoardHybridStats> {
        if self.view.borrow().native.is_some() && self.native.presented.is_none() {
            return None;
        }
        self.scene.as_ref().map(Scene::hybrid_stats)
    }

    pub fn hybrid_needs_frame(&self) -> bool {
        if self.view.borrow().native.is_some() && self.native.presented.is_none() {
            return false;
        }
        self.scene.as_ref().is_some_and(Scene::hybrid_needs_frame)
    }

    pub fn placeholders(&self) -> usize {
        self.placeholders
    }

    pub fn world(&self) -> Option<BoardWorld> {
        if self.view.borrow().native.is_some() {return None;}
        self.world
    }

    pub fn ground_cost(&self) -> Option<GroundCost> {
        if self.view.borrow().native.is_some() {return None;}
        self.ground.as_ref().map(BoardGround::cost)
    }

    pub fn ground(&self) -> Option<&BoardGround> {
        if self.view.borrow().native.is_some() {return None;}
        self.ground.as_ref()
    }

    pub fn terrain_diagnostics(&self) -> Option<BrickDiagnostics> {
        self.scene.as_ref()?.terrain_diagnostics()
    }

    pub fn pick(&self, ndc: [f32; 2]) -> Option<BoardPick> {
        if self.view.borrow().native.is_some() {return self.native_pick(ndc);}
        let scene = self.scene.as_ref()?;
        let world = self.world?;
        let view = self.view.borrow();
        let through = |id: TokenId| view.props.iter().any(|prop| prop.id == id);
        let hit = match scene.pick(ndc).ok().flatten()? {
            Pick::Body(body) if through(TokenId(body.address.subject.0 as u32)) => scene.pick_ground(ndc).ok().flatten()?,
            hit => hit,
        };
        match hit {
            Pick::Body(body) => Some(BoardPick::Token(TokenId(body.address.subject.0 as u32))),
            Pick::Terrain(hit) => {
                let voxel = match self.ground.as_ref().and_then(BoardGround::site) {
                    Some(site) => {
                        let (_, along) = scene.presented_camera()?.trace()?.ray_at(ndc)?;
                        site.ground_under(hit.point, along, hit.voxel)?
                    },
                    None => hit.voxel,
                };
                let (col, row) = world.tile_of_voxel(voxel);
                view.map
                    .ground
                    .in_bounds(col, row)
                    .then_some(BoardPick::Tile {
                        at: (col, row),
                        elevation: world.elevation_of_voxel(voxel),
                        top: voxel != hit.voxel || hit.normal[1] > 0.5,
                    })
            },
        }
    }

    fn framing(&mut self, request: &FrameRequest<'_>) -> Option<(SlabCamera, BoardWorld)> {
        let view = self.view.borrow();
        let world = view.world();
        let pane = if view.pane.0 > 0.0 && view.pane.1 > 0.0 {
            view.pane
        } else {
            (request.size[0] as f32, request.size[1] as f32)
        };
        let camera = world.camera(&view.geo, view.camera, pane, view.overlays.focus)?;
        Some((camera, world))
    }

    fn ensure_scene(&mut self, request: &FrameRequest<'_>) -> Result<(), String> {
        let size = [request.size[0].max(1), request.size[1].max(1)];
        match &mut self.scene {
            None => {
                self.native.terrain = None;
                self.scene = Some(Scene::new(
                    request.device.clone(),
                    request.queue.clone(),
                    size[0],
                    size[1],
                )?);
                self.ground = None;
                self.palette_of = None;
                self.palettes.clear();
            },
            Some(scene) if self.scene_size != size => scene.resize(size[0], size[1]),
            Some(_) => {},
        }
        self.scene_size = size;
        Ok(())
    }

    fn ensure_terrain(&mut self, revision: u64) -> Result<(), String> {
        let mut limits = self
            .scene
            .as_ref()
            .ok_or("the scene was not built")?
            .atlas_limits();
        limits.max_atlas_bytes = self
            .atlas_budget
            .min(self.atlas_device_budget().unwrap_or(0));
        let view = self.view.borrow();
        match &mut self.ground {
            Some(ground) => {
                ground.set_limits(limits);
                ground.sync(&view.map, &view.overlays, view.site.as_ref(), revision);
            },
            None => {
                self.ground = Some(BoardGround::on(
                    &view.map,
                    &view.overlays,
                    view.site.as_ref(),
                    revision,
                    self.residency,
                    limits,
                ))
            },
        }
        let held = self.palette_of.as_ref().is_some_and(|(kinds, site)| {
            *kinds == view.map.tile_kinds
                && match (site, &view.site) {
                    (Some(held), Some(now)) => std::rc::Rc::ptr_eq(held, now),
                    (None, None) => true,
                    _ => false,
                }
        });
        if !held {
            self.palette_of = Some((view.map.tile_kinds.clone(), view.site.clone()));
            let site = self.ground.as_ref().and_then(BoardGround::site);
            let palette = site.map_or_else(|| terrain_palette(&view.map), |site| site.palette().terrain());
            self.scene
                .as_mut()
                .ok_or("the scene was not built")?
                .set_terrain_palette(Some(palette));
        }
        Ok(())
    }
}

impl SceneSource for BoardSource {
    fn supports_native_staging(&self) -> bool {
        self.publication.is_some()
    }

    fn stage_frame(&mut self, request: &FrameRequest<'_>) -> Result<Option<wgpu::TextureView>, String> {
        self.stage_retained(request)?;
        Ok(Some(self.family_frame(request)))
    }

    fn stage_retained(&mut self, request: &FrameRequest<'_>) -> Result<(), String> {
        let pass = self.family.as_ref().ok_or("retired encounter")?;
        self.publication.as_mut().ok_or("not a Family source")?.pending = Some(pass.inputs(request));
        Ok(())
    }

    fn publish_staged(&mut self) {
        if let (Some(state), Some(pass)) = (&mut self.publication, &self.family) {
            if let Some(sig) = state.pending.take().filter(|p| pass.matches(p)) {
                state.camera = sig.camera;
                pass.accepted(Some(&sig));
            }
        }
    }

    fn discard_staged(&mut self) {
        if let Some(state) = &mut self.publication {
            state.pending = None;
        }
    }

    fn staged_is_live(&self) -> bool {
        self.publication.as_ref().is_none_or(|state| {
            state.pending.as_ref().is_some_and(|p| self.family.as_ref().is_some_and(|f| f.matches(p)))
        })
    }

    fn inputs(&mut self, request: &FrameRequest<'_>) -> Result<SceneSignature, String> {
        if let Some(family) = &self.family { return Ok(family.inputs(request)); }
        if self.publication.is_some() { return Err("retired encounter".into()); }
        if self.view.borrow().native.is_some() {return self.native_inputs(request);}
        self.sync_looks();
        let (camera, world) = self
            .framing(request)
            .ok_or("the board cannot frame this pane")?;
        let view = self.view.borrow();
        let bodies = view
            .drawn()
            .filter(|token| !view.overlays.cuts(&view.map, token))
            .map(|token| {
                let (pose, scale) = pose_of(&self.tokens, &view, &world, token);
                BodySignature {
                    subject: SubjectKey(u64::from(token.id.0)),
                    revision: self.tokens.key(token.id).unwrap_or(0),
                    pose,
                    scale,
                    grounded: true,
                    tint: owner_tint(token.owner.as_deref()),
                    always_visible: false,
                }
            })
            .collect();
        let mut host = vec![u64::from(self.residency.headroom), self.atlas_budget];
        BoardHost::new(self.body_quality, token_subject(view.selected_token))
            .styled(&view.library, view.drawn().map(token_class))
            .append_inputs(&mut host);
        Ok(SceneSignature {
            size: request.size,
            render_scale: request.render_scale,
            camera: Some(camera),
            terrain_revision: Some(view.terrain_revision()),
            bodies,
            host,
        })
    }

    fn needs_animation_frame(&self) -> bool {
        self.hybrid_needs_frame()
    }

    fn frame(&mut self, request: &FrameRequest<'_>) -> Result<Option<wgpu::TextureView>, String> {
        if self.family.is_some() {
            let view = self.family_frame(request);
            self.publication.as_mut().unwrap().camera = self.scene.as_ref().and_then(Scene::presented_camera);
            self.family.as_ref().unwrap().accepted(None);
            return Ok(Some(view));
        }
        if self.view.borrow().native.is_some() {return self.native_frame(request);}
        self.native.terrain=None;self.native.presented=None;self.native.error=None;
        let (camera, world) = self
            .framing(request)
            .ok_or("the board cannot frame this pane")?;
        self.world = Some(world);
        self.ensure_scene(request)?;
        let revision = self.view.borrow().terrain_revision();
        self.ensure_terrain(revision)?;

        self.sync_looks();
        let drawn: Vec<Token> = self.view.borrow().drawn().cloned().collect();
        for token in &drawn {
            let subject = SubjectKey(u64::from(token.id.0));
            let key = self.tokens.key(token.id);
            if self.palettes.insert(subject, key) != Some(key) {
                let colours = self.tokens.colours(token.id);
                self.scene
                    .as_mut()
                    .expect("the scene was built")
                    .bodies_mut()
                    .set_palette(subject, Some(colours));
            }
        }

        let mut scene = self.scene.take().ok_or("the scene was not built")?;
        let held = self.view.borrow();
        let mut host = BoardHost::new(self.body_quality, token_subject(held.selected_token))
            .styled(&held.library, drawn.iter().map(token_class));
        let mut missing = 0;
        let mut bodies = Vec::with_capacity(drawn.len());
        for token in &drawn {
            if held.overlays.cuts(&held.map, token) {
                continue;
            }
            let (body, placeholder) = self.tokens.body(token.id);
            missing += usize::from(placeholder);
            let (pose, scale) = pose_of(&self.tokens, &held, &world, token);
            bodies.push(SceneBody {
                subject: SubjectKey(u64::from(token.id.0)),
                document: &body.document,
                pose,
                scale,
                grounded: true,
                tint: owner_tint(token.owner.as_deref()),
                materials: &[],
                always_visible: false,
                damage: &[],
            });
        }
        self.placeholders = missing;
        let Some(ground) = &self.ground else {
            self.scene = Some(scene);
            return Err("the board read no ground".into());
        };
        let bricks = ground.bricks();
        let framed = ground.framed(camera, &bricks);
        let terrain = ground.terrain(&bricks, &framed);
        let dirty = ground.dirty();
        let mut encoder = request
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("isocosm scene board"),
            });
        let result = scene.render(
            &mut encoder,
            SceneFrame {
                camera,
                bodies: &bodies,
                volumes: SceneVolumes::Voxels(&self.tokens.volumes),
                terrain: Some(&terrain as &dyn TerrainSource),
                dirty,
                grade: board_grade(),
                terrain_appearance: Some(board_appearance()),
                body_budget: BODY_BUDGET,
                capsules: None,
            },
            &mut host,
        );
        drop(bodies);
        drop(held);
        let fill = bricks.fill_time();
        let view = scene.encoded_view().clone();
        self.scene = Some(scene);
        result?;
        request.queue.submit(Some(encoder.finish()));
        if let Some(ground) = &mut self.ground {
            ground.uploaded(fill);
        }
        Ok(Some(view))
    }

    fn presented_camera(&self) -> Option<SlabCamera> {
        if let Some(state) = &self.publication { return state.camera; }
        if self.view.borrow().native.is_some() {return self.native_camera();}
        self.scene.as_ref()?.presented_camera()
    }

    fn cached_bodies(&self) -> usize {
        self.scene.as_ref().map_or(0, Scene::cached_bodies)
    }

    fn suspend(&mut self) {}

    fn retire(&mut self) {
        self.family = None;
        if let Some(state) = &mut self.publication { *state = Default::default(); }
        self.native=Default::default();
        self.scene = None;
        self.scene_size = [0; 2];
        self.ground = None;
        self.palette_of = None;
        self.palettes.clear();
    }
}
