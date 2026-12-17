// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! Addressed voxel bodies in the same camera and depth target as the terrain.
//!
//! The inputs are product-neutral by construction: a [`SceneBody`] carries a
//! body document, where it stands, how big it is and what colour it takes, and
//! nothing that could name a world. A host keeps its own organisms, subjects or
//! tokens behind a [`SubjectKey`] and hands this layer one slice per frame.

use std::collections::BTreeMap;

use isometer_core::{BodyDocument, PartId};
use isometer_mesh::{BodyDependencyRevision, BodyMesh, LiveBodyProjector, MeshError, VolumeMap};
use isometer_render::live_body::{LiveBody, LiveBodyRenderer};
pub use isometer_render::live_body::{BodyGeometry, MarchSettings, PartDamage};

/// The renderer's colour table and its entries, reached through the facade so
/// a host names one crate.
pub use isometer_render::light::{Ambient, LightBlock, LightError, PointLight, Sun};
pub use isometer_render::live_body::{BodyDisplay, MaterialPalette, PaletteColour};

use crate::camera::{SlabCamera, SlabWindow};
use crate::volumes::DeclaredExtentVolumes;

mod eye;
mod hybrid;
pub(crate) use hybrid::HybridBody;
pub use eye::{below_the_eye, eye_of};
pub(crate) mod placement;
mod snapshot;
mod surfaces;
pub use placement::BodyFrameStats;
pub(crate) use placement::{body_origin, depth_target, distance, intersects};
pub(crate) use snapshot::BodyQueries;

/// A host's identity for one drawn body.
///
/// 64 bits, so Eponym's `SubjectId(u64)` fits without narrowing and
/// Mesocosm's `OrganismId(u32)` widens losslessly. The scene never interprets
/// it; it only carries it back out of a pick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubjectKey(pub u64);

/// A drawn part, plus the revision that expires the address.
///
/// The revision makes an address stale when attachment geometry changes. It is
/// presentation state, never a world address or a trace input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartAddress {
    pub subject: SubjectKey,
    pub part: PartId,
    pub revision: BodyDependencyRevision,
}

/// Where a body stands and which way it faces.
///
/// `yaw_radians` is the continuous parent yaw: a host's own presentation
/// rotation, not the document's quarter-turn attachment yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub position: [f32; 3],
    pub yaw_radians: f32,
}

/// One body for one frame. No product world appears here.
#[derive(Clone, Copy, Debug)]
pub struct SceneBody<'a> {
    pub subject: SubjectKey,
    pub document: &'a BodyDocument,
    pub pose: Pose,
    pub scale: f32,
    /// Stand the document's own floor on `pose.position[1]`.
    pub grounded: bool,
    pub tint: [f32; 3],
    /// Product-projected per-part expression; empty is legal.
    pub materials: &'a [isometer_render::PartMaterial],
    /// In shot regardless of the window, and first in draw order. Mesocosm's
    /// controlled critter; a host with no such body leaves this false.
    pub always_visible: bool,
    /// Each part's damage mask for the march; empty hides nothing.
    pub damage: &'a [PartDamage],
}

impl SceneBody<'_> {
    /// Where this body's mesh origin lands in the world: its pose, with the
    /// document's own floor stood on `pose.position[1]` when grounded.
    pub fn origin(&self) -> [f32; 3] {
        body_origin(self)
    }
}

/// Where a frame's part geometry is resolved from.
///
/// An enum rather than a `&dyn VolumeSource`, because `mesh_body` and
/// `project_body` take `&impl VolumeSource`; see the extraction plan, risk 2.
#[derive(Clone, Copy, Debug)]
pub enum SceneVolumes<'a> {
    /// Authored voxel data, addressed by [`crate::VolumeRef`].
    Voxels(&'a VolumeMap),
    /// Declared-extent forms, solid or generated, for anatomies with no voxel data.
    DeclaredSolid(&'a DeclaredExtentVolumes),
}

/// One projected body held for the next draw and the next query.
#[derive(Clone)]
struct PlacedBody {
    subject: SubjectKey,
    revision: BodyDependencyRevision,
    mesh: BodyMesh,
    materials: Vec<isometer_render::PartMaterial>,
    origin: [f32; 3],
    scale: f32,
    yaw_radians: f32,
    tint: [f32; 3],
    bounds: ([f32; 3], [f32; 3]),
    always_visible: bool,
    /// The colour table this body was prepared under, copied so a host may
    /// change its registry between prepare and draw without the frame
    /// changing colour half-way through.
    palette: Vec<PaletteColour>,
    damage: Vec<PartDamage>,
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
        }
    }
}

/// The scene's body pass: projection, instance draw, and the part queries that
/// read the same poses the draw used.
pub struct BodyLayer {
    projector: LiveBodyProjector,
    renderer: LiveBodyRenderer,
    placed: Vec<PlacedBody>,
    palettes: BTreeMap<SubjectKey, Vec<PaletteColour>>,
    surfaces: BTreeMap<SubjectKey, isometer_render::implicit::Surface>,
    pub stats: BodyFrameStats,
    pub budget: usize,
    /// Draw only the always-visible body, with no terrain behind it.
    pub isolated: bool,
    pub preview_depth: f32,
    focus_subject: Option<SubjectKey>,
    selected: Option<PartAddress>,
    depth: wgpu::Texture,
    pub depth_view: wgpu::TextureView,
    /// Each drawn subject's presentation style, from the host (1178).
    styles: BTreeMap<SubjectKey, BodyDisplay>,
    /// Subjects the last live draw had a content of with no level resident.
    starved: std::collections::BTreeSet<SubjectKey>,
    /// The frame's shadow volume in world units.
    shadows: Option<wgpu::BindGroup>,
}

impl BodyLayer {
    /// Prepared geometry, with the same poses and inspection as the queries.
    /// A host tenant consumes this after the scene's terrain depth pre-pass.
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

    /// `preview_depth` is the host's ordinary slab depth: the isolated preview
    /// starts at the depth the shipped camera already uses.
    pub fn new(device: &wgpu::Device, width: u32, height: u32, preview_depth: f32) -> Self {
        let (depth, depth_view) = depth_target(device, width, height);
        Self {
            projector: LiveBodyProjector::default(),
            renderer: LiveBodyRenderer::new(device, isometer_lens::FRAME_FORMAT, 256),
            placed: Vec::new(),
            palettes: BTreeMap::new(),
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

    /// The depth texture itself, for a host that binds it as a read target.
    pub fn depth_texture(&self) -> &wgpu::Texture {
        &self.depth
    }

    /// Distinct part geometries the projector is retaining. One per addressed
    /// [`crate::VolumeRef`] rather than one per body, because that is the
    /// cache a body's parts are actually resolved out of; it is what survives
    /// a producer's suspension.
    pub fn cached_bodies(&self) -> usize {
        self.projector.cached_mesh_count()
    }

    /// Gives one subject a per-material colour table, or takes its table
    /// away with `None`.
    ///
    /// Registered against the subject rather than carried on [`SceneBody`]
    /// because a body's palette belongs to its *recipe*, which outlives the
    /// frame: a host builds the table once from
    /// [`material_colours`](crate::material_colours) and every later frame of
    /// that token draws through it, with no per-frame slice to keep alive. A
    /// subject with no table draws exactly as it did before there were
    /// tables: the renderer keeps its hashed material colour.
    ///
    /// Entry `i` is material `i`; entry `0` is the empty material and is never
    /// drawn. A table shorter than the highest material id in the body is not
    /// an error — the materials it does not name keep the hashed colour.
    pub fn set_palette(&mut self, subject: SubjectKey, colours: Option<Vec<PaletteColour>>) {
        match colours {
            Some(colours) => self.palettes.insert(subject, colours),
            None => self.palettes.remove(&subject),
        };
    }

    /// The table a subject draws through, if it has one.
    pub fn palette(&self, subject: SubjectKey) -> Option<&[PaletteColour]> {
        self.palettes.get(&subject).map(Vec::as_slice)
    }

    /// Forgets every registered table. A host whose subject keys are reused
    /// across worlds calls this when it swaps one.
    pub fn clear_palettes(&mut self) {
        self.palettes.clear();
    }

    pub fn clear_inspection(&mut self) {
        self.placed.clear();
        self.surfaces.clear();
        self.selected = None;
    }

    /// Subjects the last prepare actually projected, in draw order.
    pub fn drawn(&self) -> impl Iterator<Item = SubjectKey> + '_ {
        self.placed.iter().map(|body| body.subject)
    }

    /// The material slice each projected body kept, in the same draw order as
    /// [`BodyLayer::drawn`]. A host reads this back for the counters whose
    /// meaning is its own vocabulary and not the scene's.
    pub fn drawn_materials(&self) -> impl Iterator<Item = &[isometer_render::PartMaterial]> + '_ {
        self.placed.iter().map(|body| body.materials.as_slice())
    }

    /// Drops every projected body, returning the subjects that had been drawn
    /// so a host can replace them with its own fallback presentation.
    ///
    /// The voxel counters clear with them; the host's own fallback counters do
    /// not, because the host is what writes those.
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

    /// Exact transformed quad bounds, before viewport and cutaway clipping.
    /// Uses the same pose the next body draw would.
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

    /// World bounds of one drawn part, under the same part matrix the draw
    /// used — parent rotation, pivot and continuous yaw included.
    ///
    /// Voxel bounds follow actual faces. Implicit bounds conservatively include
    /// the posed primitives and their blend allowance.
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

    /// Walks the parts of the last successful draw for `subject`.
    pub fn select_part(
        &self,
        subject: SubjectKey,
        current: Option<PartAddress>,
        backwards: bool,
    ) -> Option<PartAddress> {
        self.query_view().select_part(subject, current, backwards)
    }

    /// Confirms a part address is still both drawn and geometrically current.
    /// The caller already holds the body, so nothing is looked up here.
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

    /// Projects and culls one frame's bodies, nearest first with the
    /// always-visible body ahead of the rest.
    ///
    /// `fallback` is called for each body whose projection or bounds failed,
    /// with the frame's counters, so a host can substitute its own cheaper
    /// presentation and still spend the frame's budget on it.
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

    /// Draws the prepared bodies into `colour` and the layer's own depth.
    /// Returns the `clip_from_world` the terrain join must reuse.
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        colour: &wgpu::TextureView,
        camera: SlabCamera,
    ) -> Result<[[f32; 4]; 4], String> {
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
                styles.push(self.style(body.subject));
                let mut live = body.live();
                live.focused = self.focus_subject == Some(body.subject);
                live.selected_part = self.selected.and_then(|address| {
                    (address.subject == body.subject && address.revision == body.revision)
                        .then_some(address.part)
                });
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

/// The body as the next draw would pose it.
pub(crate) fn posed<'a>(body: &SceneBody<'_>, mesh: &'a BodyMesh) -> LiveBody<'a> {
    let mut live = LiveBody::new(mesh, body_origin(body));
    live.scale = body.scale;
    live.yaw_radians = body.pose.yaw_radians;
    live
}

/// Whether a part has any meshed face to draw, select or attach to.
pub(crate) fn drawable(mesh: &BodyMesh, part: PartId) -> bool {
    mesh.placements
        .iter()
        .find(|placement| placement.part == part)
        .and_then(|placement| mesh.mesh_for(placement.volume))
        .is_some_and(|mesh| !mesh.quads.is_empty())
}
