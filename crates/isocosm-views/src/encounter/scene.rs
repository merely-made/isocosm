// SPDX-License-Identifier: MIT OR Apache-2.0
//! One registered leaf per displayed site. Only a fresh disclosed picture
//! builds geometry. During the ease the producer changes placement alone.
use super::*;
use crate::{BoardProducer, BoardSource, BoardView};
use isometer::{
    BodyGeometry, FrameRequest, GroundTerrain, Pose, Scene, SceneBody, SceneFrame, SceneHost,
    SceneSignature, SceneVolumes, SubjectKey, TerrainSource,
};
use isometer_core::{BodyDocument, ground::Ground};
use isometer_lens::{Grade, TerrainAppearance, TerrainPalette};
use isometer_mesh::{Volume, VolumeMap};
use std::cell::RefCell;

type Producer = Rc<RefCell<BoardProducer>>;

#[derive(Default)]
pub struct FamilyScenes {
    slots: BTreeMap<u64, Producer>,
    serial: u64,
    profile: bool,
}

impl FamilyScenes {
    pub fn set_profile(&mut self, enabled: bool) {
        self.profile = enabled;
    }

    pub fn producer(&mut self, key: u64, ui: &UiState) -> Option<Producer> {
        ui.visible_pictures().find(|p| p.key == key)?;
        Some(
            self.slots
                .entry(key)
                .or_insert_with(|| {
                    // The shared producer's inactive map slot is always empty. It
                    // receives no legacy campaign snapshot, including for a guest.
                    let view = BoardView::new(isocosm_core::MapDocument::new("Table", 1, 1));
                    Rc::new(RefCell::new(BoardProducer::new(BoardSource::encounter(
                        view.into_handle(),
                    ))))
                })
                .clone(),
        )
    }

    /// Return true until the frame showing the exact admitted placements.
    /// No endpoint traffic, action or UI mutation runs on this clock.
    pub fn sync(&mut self, ui: &UiState) -> bool {
        self.sync_at(ui, Instant::now())
    }

    pub(super) fn sync_at(&mut self, ui: &UiState, now: Instant) -> bool {
        let mut moving = false;
        for (key, slot) in &self.slots {
            let mut producer = slot.borrow_mut();
            let source = producer.source_mut();
            let Some(picture) = ui.visible_pictures().find(|p| p.key == *key) else {
                if source.family.is_some() {
                    isometer::SceneSource::retire(source);
                }
                continue;
            };
            if source
                .family
                .as_ref()
                .is_none_or(|held| !Rc::ptr_eq(&held.picture, picture))
            {
                self.serial = self.serial.wrapping_add(1);
                source.family = Some(Pass::new(picture.clone(), self.serial));
            }
            if let Some(pass) = &mut source.family {
                pass.profile = self.profile;
                pass.progress = picture.progress(now);
                moving |= pass.progress < 1.;
            }
        }
        moving
    }

    pub fn moving(&self) -> bool {
        self.slots.values().any(|p| {
            p.borrow()
                .source()
                .family
                .as_ref()
                .is_some_and(|p| p.progress < 1.)
        })
    }
}

struct Part {
    document: BodyDocument,
    at: [f32; 3],
    offset: [f32; 3],
}

pub(crate) struct Pass {
    picture: Rc<Picture>,
    serial: u64,
    progress: f32,
    ground: Ground,
    map: VolumeMap,
    parts: Vec<Part>,
    ready: bool,
    profile: bool,
}

struct Host;
impl SceneHost for Host {}

impl Pass {
    fn new(picture: Rc<Picture>, serial: u64) -> Self {
        let point = |at| local(picture.origin, at).expect("bounded encounter");
        let mut ground = Ground::empty(32, 0);
        ground
            .write(
                picture
                    .layer
                    .terrain
                    .iter()
                    .map(|c| (point(c.at), (1 + c.material % 6) as u8)),
            )
            .expect("the lowest disclosed cell sets the datum");

        // The occupancy projection has already applied the admitted rotation.
        // Keep equal displacements together; a partial disclosure must never
        // cause another cell to borrow a hidden start.
        let mut batches = BTreeMap::<_, Vec<_>>::new();
        for c in &picture.layer.hunks {
            let at = point(c.at);
            let from = point(c.from.unwrap_or(c.at));
            let delta = [0, 1, 2].map(|i| from[i] - at[i]);
            let brick = at.map(|v| v.div_euclid(8));
            batches
                .entry((c.id, delta, brick))
                .or_default()
                .push((at, c.material));
        }
        let mut map = VolumeMap::new();
        let mut parts = Vec::new();
        for ((_, offset, _), cells) in batches {
            let min = [0, 1, 2].map(|i| cells.iter().map(|(p, _)| p[i]).min().unwrap());
            let size = [0, 1, 2]
                .map(|i| (cells.iter().map(|(p, _)| p[i]).max().unwrap() - min[i] + 1) as u32);
            let mut volume = Volume::empty(size);
            for (at, m) in cells {
                let [x, y, z] = [0, 1, 2].map(|i| (at[i] - min[i]) as u32);
                volume.set(x, y, z, (1 + m % 4) as u8);
            }
            let reference = volume.content_ref();
            map.insert(reference, volume);
            let pivot = size.map(|n| n.div_ceil(2) as i32);
            parts.push(Part {
                document: BodyDocument::new(reference, pivot),
                at: [0, 1, 2].map(|i| (min[i] + pivot[i]) as f32),
                offset: offset.map(|v| v as f32),
            });
        }
        Self {
            picture,
            serial,
            progress: 1.,
            ground,
            map,
            parts,
            ready: false,
            profile: false,
        }
    }

    pub(crate) fn inputs(&self, r: &FrameRequest<'_>) -> SceneSignature {
        SceneSignature {
            size: r.size,
            render_scale: r.render_scale,
            camera: Some(self.picture.camera),
            terrain_revision: Some(self.serial),
            host: vec![u64::from(self.progress.to_bits())],
            ..Default::default()
        }
    }

    pub(crate) fn matches(&self, sig: &SceneSignature) -> bool {
        // A later clock sample does not revoke an in-flight image. A change
        // of disclosure does, even at the same point in the animation.
        sig.terrain_revision == Some(self.serial)
    }

    pub(crate) fn accepted(&self, signature: Option<&SceneSignature>) {
        if let Some(clock) = &self.picture.started {
            let now = Instant::now();
            let start = *clock.get_or_init(|| now);
            if self.profile {
                // Async publication may lag the latest sample. Report the
                // position frozen with this frame, not the next request.
                let progress = signature
                    .and_then(|s| s.host.first())
                    .map_or(self.progress, |bits| f32::from_bits(*bits as u32));
                eprintln!(
                    "[isocosm] Family motion accepted leaf={} cut={} elapsed_us={} progress={progress:.4}",
                    self.picture.key,
                    self.serial,
                    now.saturating_duration_since(start).as_micros(),
                );
            }
        }
    }

    pub(crate) fn draw(
        &mut self,
        r: &FrameRequest<'_>,
        scene: &mut Scene,
    ) -> Result<wgpu::TextureView, String> {
        let terrain = GroundTerrain(&self.ground);
        let ground =
            (!self.picture.layer.terrain.is_empty()).then_some(&terrain as &dyn TerrainSource);
        if !self.ready {
            scene.bodies_mut().set_geometry(BodyGeometry::March);
            scene.bodies_mut().clear_palettes();
            if let Some(t) = ground {
                scene.set_terrain_map(t.brick_map()?);
                scene.set_terrain_palette(Some(TerrainPalette::new([
                    [0.; 3],
                    [0.18, 0.24, 0.26],
                    [0.12, 0.22, 0.20],
                    [0.24, 0.20, 0.13],
                    [0.22, 0.25, 0.31],
                    [0.19, 0.18, 0.24],
                    [0.12, 0.17, 0.22],
                ])));
            }
            for i in 0..self.parts.len() {
                scene.bodies_mut().set_palette(
                    SubjectKey(i as u64),
                    Some(vec![
                        [0; 3],
                        [236, 156, 94],
                        [238, 186, 95],
                        [205, 129, 87],
                        [232, 199, 141],
                    ]),
                );
            }
            self.ready = true;
        }
        let bodies: Vec<_> = self
            .parts
            .iter()
            .enumerate()
            .map(|(i, p)| SceneBody {
                subject: SubjectKey(i as u64),
                document: &p.document,
                pose: Pose {
                    position: [0, 1, 2].map(|k| p.at[k] + p.offset[k] * (1. - self.progress)),
                    yaw_radians: 0.,
                },
                scale: 1.,
                grounded: false,
                tint: [1.; 3],
                materials: &[],
                always_visible: false,
                damage: &[],
            })
            .collect();
        let mut encoder = r
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Family encounter"),
            });
        let bg = [0.055, 0.085, 0.116];
        scene.render(
            &mut encoder,
            SceneFrame {
                camera: self.picture.camera,
                bodies: &bodies,
                volumes: SceneVolumes::Voxels(&self.map),
                terrain: ground,
                dirty: &[],
                grade: Grade {
                    fog_start: 1.,
                    ..Grade::clay()
                },
                terrain_appearance: Some(TerrainAppearance {
                    soil: bg,
                    rock: bg,
                    unknown: bg,
                    sky: bg,
                    underground: bg,
                    section_centre: [0.; 3],
                    clearing_y: 0.,
                }),
                body_budget: bodies.len().max(1),
                capsules: None,
            },
            &mut Host,
        )?;
        // The scene's two targets are scratch. A deferred host may discard
        // this frame and continue sampling a previous candidate, so freeze a
        // distinct view of these encoded bytes before reusing either target.
        let src = scene.display_texture();
        let image = r.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Family encounter candidate"),
            size: src.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: src.format().remove_srgb_suffix(),
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        encoder.copy_texture_to_texture(src.as_image_copy(), image.as_image_copy(), src.size());
        r.queue.submit(Some(encoder.finish()));
        Ok(image.create_view(&Default::default()))
    }
}
