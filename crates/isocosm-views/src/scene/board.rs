//! The scene board: the map, its overlays and its tokens as one `isometer`
//! frame.
//!
//! [`BoardView`](super::view::BoardView) is the snapshot the host pushes each
//! frame ([`super::view`])
//! and [`BoardSource`] is the [`SceneSource`] over it: B1's terrain adapter
//! grown into a `Ground` and bound as a `BrickMap`, its tile kinds and B4's
//! state tints bound through `set_terrain_palette`, one live body per token
//! from the DOM board's own recipes, and the dimetric camera [`super::world`]
//! derives from the board's own pan.
//!
//! **The background.** The tracer paints a pale sky where no brick is hit, and
//! the DOM board shows the pane's own near-black ground there. A
//! `TerrainAppearance` whose sky and underground are that same ground is all
//! it takes to agree — the palette I1 bound outranks the appearance's three
//! material colours, so nothing else about the frame changes. Transparency
//! would be the honest answer and is not available: the tracer writes alpha 1
//! on a no-hit pixel (§6).
//!
//! **What the source does not own.** The skip, the render scale and the leaf's
//! output contract are `SceneProducer`'s; markers and the context menu stay
//! DOM, as §3 rules.

use std::collections::BTreeMap;

use isometer::lens::{BrickDiagnostics, Grade, TerrainAppearance};
use isometer::{
    BodySignature, FrameRequest, Pick, Pose, ResidencySettings, Scene, SceneBody, SceneFrame,
    SceneProducer, SceneSignature, SceneSource, SceneVolumes, SlabCamera, SubjectKey,
    TerrainSource,
};
use isocosm_core::{MapDocument, TileCoord, Token, TokenId};

use super::ground::{BoardGround, GroundCost};
use super::overlay::terrain_palette;
use super::tokens::{TokenBodies, owner_tint, yaw_of};
use super::view::BoardHandle;
use super::world::BoardWorld;
use crate::theme::{PANE_GROUND, hex_rgb};
mod hybrid;
mod family;
mod tokens;
use tokens::{pose_of, token_class, token_subject};
pub use hybrid::BoardBodyQuality;
use hybrid::BoardHost;
pub(super) mod native;

/// The producer key the board pane's scene leaf is registered under. Shared so
/// the view's `custom_leaf` and the host's `register` name one leaf, exactly as
/// `OVERMAP_LEAF_KEY` is shared. Distinct from the overmap's: producer keys and
/// painted-leaf keys are one namespace.
pub const BOARD_SCENE_LEAF_KEY: u64 = 8002;

/// Bodies one frame may project. A board is tokens, not a settlement; the cap
/// exists so a pathological map degrades by omission rather than by cost.
const BODY_BUDGET: usize = 256;

/// The board draws flat colour: no palette starving, no dither, and the fog
/// pushed past the far wall so a tile's kind colour is its own.
pub(super) fn board_grade() -> Grade {
    Grade {
        fog_start: 1.0,
        ..Grade::clay()
    }
}

/// The pane's own ground, painted where no brick is hit.
///
/// The three material colours are never read: I1's palette outranks them in
/// `material_colour`, and every voxel the board lays is a palette material. So
/// this entry is about the *background* alone, and both of its branches — the
/// sky above the classifying plane and the underground below it — are the one
/// colour the `.pane` rule carries.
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

/// What one pixel of the scene board shows.
///
/// A tile hit carries more than the DOM board's inverse can: which voxel of
/// the column the ray met, and whether it met the top face or an exposed side.
/// B3 wants both — a click on a cliff face is a click on the tile above it,
/// not on the one the face belongs to — and the parity gate turns on the
/// distinction, because the side faces are geometry the DOM board only draws
/// where an elevation step exposes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardPick {
    Token(TokenId),
    Tile {
        at: TileCoord,
        /// The height unit the voxel the ray entered belongs to.
        elevation: i32,
        /// The hit was on the column's top face rather than on a side.
        top: bool,
    },
}

/// One board snapshot as an [`isometer::SceneSource`].
pub struct BoardSource {
    pub(crate) family: Option<crate::encounter::Pass>,
    publication: Option<family::Publication>,
    native: native::Cache,
    view: BoardHandle,
    tokens: TokenBodies,
    scene: Option<Scene>,
    scene_size: [u32; 2],
    /// The grown ground and everything about keeping it current.
    ground: Option<BoardGround>,
    /// How the ground's pointer volume is sized; the host's to choose. The
    /// atlas is the scene's card.
    residency: ResidencySettings,
    atlas_budget: u64,
    /// The palette the bound table was built for, so a kind added to the map
    /// rebinds it and an ordinary frame does not.
    palette_revision: Option<usize>,
    world: Option<BoardWorld>,
    /// Subjects whose look's colour table is registered on the body layer,
    /// and the look it was registered for. A table is per subject and
    /// survives frames, so it is set again only when the look changes.
    palettes: BTreeMap<SubjectKey, Option<u64>>,
    /// Tokens the last frame drew as the placeholder body.
    placeholders: usize,
    body_quality: BoardBodyQuality,
}

/// The producer the host registers: the skip and the pixel grid over the
/// board's own source.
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
            palette_revision: None,
            world: None,
            palettes: BTreeMap::new(),
            placeholders: 0,
            body_quality: BoardBodyQuality::default(),
            residency: ResidencySettings::default(),
            atlas_budget: isometer::lens::ATLAS_BUDGET_BYTES,
        }
    }

    /// The same source with its brick map sized by `settings`.
    pub fn with_residency(mut self, settings: ResidencySettings) -> Self {
        self.set_residency(settings);
        self
    }

    /// Sizes the brick map by `settings` from the next frame on.
    pub fn set_residency(&mut self, settings: ResidencySettings) {
        self.residency = settings;
        if let Some(ground) = &mut self.ground {
            ground.set_residency(settings);
        }
    }

    pub fn residency(&self) -> ResidencySettings {
        self.residency
    }

    /// The host's atlas-only budget. Device bounds still apply; pointer
    /// storage remains separate. A changed value rebuilds on the next frame.
    pub fn set_atlas_budget(&mut self, bytes: u64) {
        self.atlas_budget = bytes.max(128 * 1024);
    }

    /// Maximum atlas payload on the scene's actual device, once acquired.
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

    /// Applies local token image quality on the next frame.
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

    /// Tokens the last frame drew without a recipe.
    pub fn placeholders(&self) -> usize {
        self.placeholders
    }

    /// The board's placement, once a frame has established it.
    pub fn world(&self) -> Option<BoardWorld> {
        if self.view.borrow().native.is_some() {return None;}
        self.world
    }

    /// What the last ground change cost.
    pub fn ground_cost(&self) -> Option<GroundCost> {
        if self.view.borrow().native.is_some() {return None;}
        self.ground.as_ref().map(BoardGround::cost)
    }

    /// The board's ground, once a frame has read it.
    pub fn ground(&self) -> Option<&BoardGround> {
        if self.view.borrow().native.is_some() {return None;}
        self.ground.as_ref()
    }

    /// The tracer's own receipt for the last drawn frame: what the terrain
    /// change actually cost the GPU, rather than what this crate believes it
    /// asked for.
    pub fn terrain_diagnostics(&self) -> Option<BrickDiagnostics> {
        self.scene.as_ref()?.terrain_diagnostics()
    }

    /// What the last drawn frame shows at normalized clip coordinates.
    ///
    /// A body pick is the token whose [`SubjectKey`] it carries; a terrain hit
    /// is the tile its entered voxel belongs to, through B1's convention, and
    /// `None` off the map. This is the scene half of the parity gate, and the
    /// seam B3 routes the pointer through.
    pub fn pick(&self, ndc: [f32; 2]) -> Option<BoardPick> {
        if self.view.borrow().native.is_some() {return self.native_pick(ndc);}
        let scene = self.scene.as_ref()?;
        let world = self.world?;
        let view = self.view.borrow();
        match scene.pick(ndc).ok().flatten()? {
            Pick::Body(body) => Some(BoardPick::Token(TokenId(body.address.subject.0 as u32))),
            Pick::Terrain(hit) => {
                let (col, row) = world.tile_of_voxel(hit.voxel);
                view.map
                    .ground
                    .in_bounds(col, row)
                    .then_some(BoardPick::Tile {
                        at: (col, row),
                        elevation: world.elevation_of_voxel(hit.voxel),
                        top: hit.normal[1] > 0.5,
                    })
            },
        }
    }

    /// The camera a request would draw with, and the world it is drawn in.
    ///
    /// The texture is not an input: the pane is the only box the world-to-pixel
    /// scale can be read off, whatever internal resolution the scene draws at.
    fn framing(&mut self, request: &FrameRequest<'_>) -> Option<(SlabCamera, BoardWorld)> {
        let view = self.view.borrow();
        // The snapshot keeps the tallest tile current, so a signature check
        // does not scan the grid for it.
        let world = BoardWorld::with_tallest(&view.map, view.tallest());
        // Until the host reports a pane, the texture's own size is the pane:
        // the first frame then frames the board rather than nothing.
        let pane = if view.pane.0 > 0.0 && view.pane.1 > 0.0 {
            view.pane
        } else {
            (request.size[0] as f32, request.size[1] as f32)
        };
        let camera = world.camera(&view.geo, view.camera, pane, view.overlays.focus)?;
        Some((camera, world))
    }

    /// Builds the scene on the first frame and resizes it afterwards.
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
                self.palette_revision = None;
                self.palettes.clear();
            },
            Some(scene) if self.scene_size != size => scene.resize(size[0], size[1]),
            Some(_) => {},
        }
        self.scene_size = size;
        Ok(())
    }

    /// Brings the ground and the material palette up to the snapshot. A new
    /// ground's atlas is as large as the scene's card allows.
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
                ground.sync(&view.map, &view.overlays, revision);
            },
            None => {
                self.ground = Some(BoardGround::new(
                    &view.map,
                    &view.overlays,
                    revision,
                    self.residency,
                    limits,
                ))
            },
        }
        // The table is a function of the map's kinds alone: the tints and the
        // shrouded half are fixed blocks past them.
        if self.palette_revision != Some(view.map.tile_kinds.len()) {
            self.palette_revision = Some(view.map.tile_kinds.len());
            let palette = terrain_palette(&view.map);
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
            .map
            .tokens
            .iter()
            .filter(|token| !view.overlays.cuts(&view.map, token))
            .map(|token| {
                let (pose, scale) = pose_of(&self.tokens, &view.map, &world, token);
                BodySignature {
                    subject: SubjectKey(u64::from(token.id.0)),
                    // A token's geometry changes exactly when its resolved
                    // look does, so the look's key is the revision.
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
            .styled(&view.library, view.map.tokens.iter().map(token_class))
            .append_inputs(&mut host);
        Ok(SceneSignature {
            size: request.size,
            render_scale: request.render_scale,
            camera: Some(camera),
            // The board's own revision, which moves for a paint, an elevation
            // edit and every overlay. The ground's would not: growth is not an
            // edit, so `Ground::revision` stays zero for the board's lifetime.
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

        // A token's recipe colour table is per subject and survives frames, so
        // it is registered once — before the bodies below borrow the table the
        // documents come from.
        self.sync_looks();
        let drawn: Vec<Token> = self.view.borrow().map.tokens.clone();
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

        // The bodies point into the token table for as long as the scene is
        // held mutably, which one `&mut self` chain cannot express: the scene
        // comes out of the source for the encode and goes straight back.
        let mut scene = self.scene.take().ok_or("the scene was not built")?;
        let held = self.view.borrow();
        let mut host = BoardHost::new(self.body_quality, token_subject(held.selected_token))
            .styled(&held.library, drawn.iter().map(token_class));
        let mut missing = 0;
        let mut bodies = Vec::with_capacity(drawn.len());
        for token in &drawn {
            // Unexplored ground draws nothing, and neither does a piece
            // standing on it or above a focus elevation: there is no ground
            // to stand it on.
            if held.overlays.cuts(&held.map, token) {
                continue;
            }
            let (body, placeholder) = self.tokens.body(token.id);
            missing += usize::from(placeholder);
            let (pose, scale) = pose_of(&self.tokens, &held.map, &world, token);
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
        // The bricks this frame shows, made from the columns as the scene
        // asks for them: the residency retargets to them, and remakes the
        // held ones an edit touched.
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
        // The encoded twin: the leaf declares `SCENE_ENCODING`, so the
        // compositor samples these bytes directly.
        let view = scene.encoded_view().clone();
        self.scene = Some(scene);
        // A failed encode still puts the scene back: the source owns it, and a
        // retirement is the only thing that releases it.
        result?;
        request.queue.submit(Some(encoder.finish()));
        // The frame carried the change, so the next one carries nothing.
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

    /// Suspension keeps the scene and its projected geometry; the producer's
    /// own banked signature is what makes the next request redraw.
    fn suspend(&mut self) {}

    /// Retirement is this source's whole GPU release.
    fn retire(&mut self) {
        self.family = None;
        if let Some(state) = &mut self.publication { *state = Default::default(); }
        self.native=Default::default();
        self.scene = None;
        self.scene_size = [0; 2];
        self.ground = None;
        self.palette_revision = None;
        self.palettes.clear();
    }
}
