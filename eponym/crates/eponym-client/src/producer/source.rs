use eponym_play::identity::SubjectId;
use eponym_play::{AnatomyRecord, GameState, MOTION_SCALE, MotionPose};
#[cfg(not(feature = "r1-proof"))]
use isometer::GroundTerrain;
use isometer::core::{BodyDocument, PartId};
use isometer::lens::Grade;
use isometer::{
    BodyFrameStats, BodySignature, DeclaredExtentVolumes, FrameRequest, Pose, Scene, SceneBody,
    SceneFrame, SceneSignature, SceneSource, SceneVolumes, SlabCamera, SubjectKey,
    TerrainSource,
};

use super::handle::{SceneHandle, SceneModel};
#[cfg(feature = "r1-proof")]
use crate::residency::StableResidency;

pub(crate) const PALETTE: u32 = 3;
pub(crate) const BODY_BUDGET: usize = 256;

pub struct SceneModelSource {
    handle: SceneHandle,
}

impl SceneModelSource {
    pub fn new(handle: SceneHandle) -> Self {
        Self { handle }
    }

    pub fn handle(&self) -> &SceneHandle {
        &self.handle
    }

    pub fn body_stats(&self) -> BodyFrameStats {
        self.handle
            .borrow()
            .scene
            .as_ref()
            .map(|scene| scene.bodies().stats.clone())
            .unwrap_or_default()
    }

    pub fn hybrid_stats(&self) -> isometer::hybrid::HybridStats {
        self.handle
            .borrow()
            .scene
            .as_ref()
            .map_or_else(Default::default, Scene::hybrid_stats)
    }

    pub fn drawn_parts(&self, subject: SubjectId) -> Vec<PartId> {
        let model = self.handle.borrow();
        anatomy(model.game(), subject)
            .map(|record| record.document.living().map(|part| part.id).collect())
            .unwrap_or_default()
    }

    pub fn part_bounds(&self, subject: SubjectId, part: PartId) -> Option<([f32; 3], [f32; 3])> {
        self.handle
            .borrow()
            .scene
            .as_ref()?
            .part_bounds(SubjectKey(subject.0), part)
    }

    pub fn body_bounds(&self, subject: SubjectId) -> Option<([f32; 3], [f32; 3])> {
        let mut bounds: Option<([f32; 3], [f32; 3])> = None;
        for part in self.drawn_parts(subject) {
            let Some((min, max)) = self.part_bounds(subject, part) else {
                continue;
            };
            bounds = Some(match bounds {
                None => (min, max),
                Some((low, high)) => (
                    [0, 1, 2].map(|i| low[i].min(min[i])),
                    [0, 1, 2].map(|i| high[i].max(max[i])),
                ),
            });
        }
        bounds
    }

    pub fn pick_body(&self, ndc: [f32; 2]) -> Option<(SubjectId, PartId)> {
        let model = self.handle.borrow();
        let pick = model.scene.as_ref()?.pick_ndc(ndc).ok().flatten()?;
        Some((SubjectId(pick.address.subject.0), pick.address.part))
    }

    pub fn capture(&self) -> Option<(u32, u32, Vec<u8>)> {
        self.handle.borrow().scene.as_ref()?.capture(|_, _, _| {})
    }
}

impl SceneSource for SceneModelSource {
    fn inputs(&mut self, request: &FrameRequest<'_>) -> Result<SceneSignature, String> {
        self.handle.borrow().inputs(request)
    }

    fn needs_animation_frame(&self) -> bool {
        self.handle.borrow().hybrid_needs_frame()
    }

    fn frame(&mut self, request: &FrameRequest<'_>) -> Result<Option<wgpu::TextureView>, String> {
        self.handle.borrow_mut().frame(request)
    }

    fn presented_camera(&self) -> Option<SlabCamera> {
        self.handle.borrow().scene.as_ref()?.presented_camera()
    }

    fn cached_bodies(&self) -> usize {
        self.handle
            .borrow()
            .scene
            .as_ref()
            .map_or(0, Scene::cached_bodies)
    }

    fn suspend(&mut self) {}

    fn retire(&mut self) {
        let mut model = self.handle.borrow_mut();
        model.scene = None;
        model.scene_size = [0; 2];
        #[cfg(feature = "r1-proof")]
        {
            model.terrain_residency = None;
        }
    }
}

pub(super) fn anatomy(game: &GameState, subject: SubjectId) -> Option<&AnatomyRecord> {
    game.current_anatomy(subject)
        .ok()
        .or_else(|| game.anatomies().get(subject))
}

fn drawable<'a>(game: &'a GameState, round: Option<&crate::round::Round>)
    -> Vec<(SubjectId, &'a AnatomyRecord, MotionPose)> {
    let subjects: Vec<_> = game
        .bodies()
        .all()
        .filter(|body| body.alive())
        .map(|body| body.subject)
        .collect();
    let mut out = Vec::with_capacity(subjects.len());
    for subject in subjects {
        let Some(record) = anatomy(game, subject) else {
            continue;
        };
        let drawn = round.and_then(|r| r.drawn()).filter(|(s, _)| *s == subject).map(|(_, p)| p);
        let Some(pose) = drawn
            .or_else(|| game.pose(subject))
            .or_else(|| game.movement().position(subject).map(MotionPose::at_cell))
        else {
            continue;
        };
        out.push((subject, record, pose));
    }
    out
}

pub(crate) fn scene_pose(document: &BodyDocument, pose: MotionPose, scale: f32) -> Pose {
    let feet = [0, 1, 2].map(|i| pose.position[i] as f32 / MOTION_SCALE as f32);
    let aabb = document.aabb();
    let centred = |axis: usize| feet[axis] - (aabb.min[axis] + aabb.max[axis]) as f32 * 0.5 * scale;
    Pose {
        position: [centred(0), feet[1], centred(2)],
        yaw_radians: 0.0,
    }
}

impl SceneModel {
    fn tint(&self, subject: SubjectId) -> [f32; 3] {
        if subject == self.played() {
            self.appearance.played
        } else {
            self.appearance.other
        }
    }

    pub(super) fn inputs(&self, request: &FrameRequest<'_>) -> Result<SceneSignature, String> {
        let camera = self.view_camera(request.aspect)?;
        let game = self.game();
        let scale = self.appearance.scale;
        let bodies = drawable(game, self.round.as_ref())
            .into_iter()
            .map(|(subject, record, pose)| BodySignature {
                subject: SubjectKey(subject.0),
                revision: record.revision.0,
                pose: scene_pose(&record.document, pose, scale),
                scale,
                grounded: true,
                tint: self.tint(subject),
                always_visible: subject == self.played(),
            })
            .collect();
        let terrain_revision = self.terrain.then(|| game.world().ground().revision());
        let mut host = vec![self.played().0, u64::from(self.appearance.material)];
        host.push(self.terrain_generation);
        self.body_presentation.sign(&mut host);
        Ok(SceneSignature {
            size: request.size,
            render_scale: request.render_scale,
            camera: Some(camera),
            terrain_revision,
            bodies,
            host,
        })
    }

    pub(super) fn frame(
        &mut self,
        request: &FrameRequest<'_>,
    ) -> Result<Option<wgpu::TextureView>, String> {
        let camera = self.view_camera(request.aspect)?;
        let terrain_on = self.terrain;
        let material = self.appearance.material;
        let scale = self.appearance.scale;
        let played = self.played();
        let mut body_presentation = self.body_presentation;
        let tints = (self.appearance.played, self.appearance.other);
        let first_person = anatomy(self.game(), played)
            .and_then(|record| self.first_person_document(record.document.doc()));
        self.ensure_scene(request)?;

        let SceneModel {
            held,
            scene,
            round,
            #[cfg(feature = "r1-proof")]
            terrain_residency,
            ..
        } = self;
        let scene = scene.as_mut().ok_or("the scene was not built")?;
        let game = held.session().game();
        let ground = game.world().ground();
        #[cfg(feature = "r1-proof")]
        let terrain = if terrain_on {
            if terrain_residency.is_none() {
                *terrain_residency = Some(
                    StableResidency::with_ground_limits(ground, scene.atlas_limits())
                        .map_err(|error| format!("terrain residency: {error}"))?,
                );
            }
            let residency = terrain_residency.as_mut().expect("cache initialized");
            Some(residency.prepare_framed(ground, camera)
                .map_err(|error| format!("terrain residency: {error}"))?)
        } else {
            None
        };
        #[cfg(not(feature = "r1-proof"))]
        let terrain = terrain_on.then(|| GroundTerrain(ground));

        let drawn = drawable(game, round.as_ref());
        let volumes = DeclaredExtentVolumes::from_documents(
            drawn.iter().map(|(_, record, _)| record.document.doc()),
            material,
        );
        let bodies: Vec<SceneBody<'_>> = drawn
            .iter()
            .map(|(subject, record, pose)| SceneBody {
                subject: SubjectKey(subject.0),
                document: match &first_person {
                    Some(drawn) if *subject == played => drawn,
                    _ => &record.document,
                },
                pose: scene_pose(&record.document, *pose, scale),
                scale,
                grounded: true,
                tint: if *subject == played { tints.0 } else { tints.1 },
                materials: &[],
                always_visible: *subject == played,
                damage: &[],
            })
            .collect();
        let mut encoder = request
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("paredros scene"),
            });
        scene.render(
            &mut encoder,
            SceneFrame {
                camera,
                bodies: &bodies,
                volumes: SceneVolumes::DeclaredSolid(&volumes),
                terrain: terrain.as_ref().map(|source| source as &dyn TerrainSource),
                dirty: &[],
                grade: Grade::retro(PALETTE),
                terrain_appearance: None,
                body_budget: BODY_BUDGET,
                capsules: None,
            },
            &mut body_presentation,
        )?;
        #[cfg(feature = "r1-proof")]
        if std::env::var_os("EPONYM_PROFILE").is_some()
            && let Some(terrain) = &terrain
            && let Some(gpu) = scene.terrain_diagnostics()
        {
            let cache = terrain.residency;
            let metrics = terrain.changed.as_ref().map(|change| change.metrics);
            eprintln!(
                "[terrain] half={} size={}x{} revision={} resident={} capacity={} loaded={} evicted={} slots={} bytes={} atlas_writes={} pointer_writes={} full={} recreated={}",
                camera.half_height, request.size[0], request.size[1],
                cache.projection_revision().0, cache.resident_count(), cache.capacity(),
                metrics.map_or(0, |m| m.loaded_bricks), metrics.map_or(0, |m| m.evicted_bricks),
                gpu.changed_slots_declared, gpu.brick_upload_bytes, gpu.atlas_write_calls,
                gpu.pointer_write_calls, gpu.full_map_upload, gpu.map_recreated,
            );
        }
        request.queue.submit(Some(encoder.finish()));
        Ok(Some(scene.encoded_view().clone()))
    }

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
                #[cfg(feature = "r1-proof")]
                {
                    self.terrain_residency = None;
                }
            },
            Some(scene) if self.scene_size != size => scene.resize(size[0], size[1]),
            Some(_) => {},
        }
        self.scene_size = size;
        Ok(())
    }
}
