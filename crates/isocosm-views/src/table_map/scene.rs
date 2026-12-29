use super::{Shown, build::Tool, palette};
use crate::{
    UiState,
    scene::LookBodies,
};
use isocosm_core::{TokenId, table_map::Cell};
use isometer::{
    BodyGeometry, FrameRequest, GroundBacking, HorizonResidency, HorizonStats, PagedTerrain, Pose,
    Residency, ResidencySettings, Scene, SceneBody, SceneFrame, SceneHost, SceneSignature,
    SceneVolumes, SlabCamera, SubjectKey, TerrainSource,
    hybrid::{BodyDetail, HybridPolicy, HybridSettings, HybridStats},
};
use isometer_core::BodyDocument;
use isometer_lens::{Ambient, Grade, LightBlock, Sun, TerrainAppearance};
use isometer_mesh::Volume;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    hash::{DefaultHasher, Hash, Hasher},
    num::NonZeroU64,
    rc::Rc,
    sync::Arc,
};

pub(super) const PERSON_HEIGHT: f32 = 6.;
const GHOST: u64 = 1 << 40;
const GHOST_SWELL: f32 = 1.004;
const GHOST_BRICK: i32 = 32;
const SKY: [f32; 3] = [0.60, 0.74, 0.88];
const TABLE_LIGHT_STEP: f32 = 1.0 / 32.0;
const TOKEN_WALK_SECS: f32 = 0.36;

struct Ghost {
    document: BodyDocument,
    at: [f32; 3],
}

#[derive(Clone, Copy)]
struct TokenWalk {
    site: u64,
    from_world: [f32; 3],
    from_yaw: f32,
    started: std::time::Instant,
}

pub(crate) struct Pass {
    shown: Rc<Shown>,
    camera: SlabCamera,
    tokens: LookBodies,
    people: Vec<(SubjectKey, TokenId, Pose, f32, [f32; 3], bool)>,
    walks: BTreeMap<SubjectKey, TokenWalk>,
    examined: BTreeSet<u64>,
    ghosts: Vec<Ghost>,
    ghost_cells: Option<(Vec<Cell>, Tool, u16)>,
    ghost_colour: [u8; 3],
    drawn: Option<u64>,
    haze: Option<f32>,
    eyes: Option<u64>,
    revision: u64,
    horizon: HorizonResidency<GroundBacking>,
    near_residency: RefCell<Residency>,
    outer_residency: RefCell<Residency>,
    last_horizon: HorizonStats,
    hybrid_enabled: bool,
    hybrid_stats: HybridStats,
}

fn daylight() -> LightBlock {
    LightBlock {
        sun: Some(Sun {
            direction: [-0.68, -0.86, 0.34],
            color: [1.0, 0.88, 0.68],
            intensity: 1.05,
            casts_shadows: true,
        }),
        ambient: Ambient { color: [0.62, 0.78, 1.0], intensity: 0.46 },
        points: Vec::new(),
    }
}

fn table_hybrid_settings() -> HybridSettings {
    let policy = HybridPolicy::new(
        [[10.0, 14.0], [18.0, 22.0], [30.0, 42.0]],
        [12, 4, 2].map(|frames| NonZeroU64::new(frames).expect("nonzero refresh period")),
    )
    .expect("table hybrid bands are ordered");
    HybridSettings::new(policy, 24, 8 * 1024 * 1024, 8).with_light_step(TABLE_LIGHT_STEP)
}

struct Host<'a> {
    previews: std::ops::Range<u64>,
    examined: &'a BTreeSet<u64>,
    hybrid_enabled: bool,
}

impl SceneHost for Host<'_> {
    fn body_light(&self) -> Option<LightBlock> {
        Some(daylight())
    }

    fn body_casts_shadow(&self, subject: SubjectKey) -> bool {
        !self.previews.contains(&subject.0)
    }

    fn hybrid_settings(&self) -> Option<HybridSettings> {
        self.hybrid_enabled.then(table_hybrid_settings)
    }

    fn hybrid_examined(&self, subject: SubjectKey) -> bool {
        self.previews.contains(&subject.0) || self.examined.contains(&subject.0)
    }

    fn hybrid_held(&self, _subject: SubjectKey) -> BodyDetail {
        BodyDetail::Live
    }
}

fn yaw(quarter: u8) -> f32 {
    f32::from(quarter % 4) * std::f32::consts::FRAC_PI_2
}

impl Pass {
    pub fn new(ui: &UiState) -> Option<Self> {
        let shown = ui.table_map.shown.clone()?;
        let limits = isometer_lens::AtlasLimits::DEFAULT;
        let mut pass = Self {
            horizon: HorizonResidency::for_ground(Arc::new((*shown.ground).clone())),
            near_residency: RefCell::new(Residency::new(ResidencySettings::default(), limits)),
            outer_residency: RefCell::new(Residency::new(ResidencySettings::default(), limits)),
            last_horizon: HorizonStats::default(),
            hybrid_enabled: true,
            hybrid_stats: HybridStats::default(),
            shown,
            camera: ui.map_view()?,
            tokens: LookBodies::new(),
            people: Vec::new(),
            walks: BTreeMap::new(),
            examined: BTreeSet::new(),
            ghosts: Vec::new(),
            ghost_cells: None,
            ghost_colour: [255; 3],
            drawn: None,
            haze: ui.map_haze(),
            eyes: ui.map_through_eyes(),
            revision: 0,
        };
        pass.stand(ui);
        pass.sync(ui);
        Some(pass)
    }

    pub fn hybrid_stats(&self) -> HybridStats {
        self.hybrid_stats
    }

    pub(crate) fn animating(&self) -> bool {
        self.walks
            .values()
            .any(|w| w.started.elapsed().as_secs_f32() < TOKEN_WALK_SECS)
    }

    pub fn sync(&mut self, ui: &UiState) {
        let (Some(shown), Some(camera)) = (&ui.table_map.shown, ui.map_view()) else {
            return;
        };
        self.camera = camera;
        self.haze = ui.map_haze();
        self.eyes = ui.map_through_eyes();
        let shifted = self.shown.origin != shown.origin;
        let prev_examined = self.examined.clone();
        self.examined.clear();
        if let Some(selected) = ui.table_map.selected {
            self.examined.insert(selected);
        }
        if let Some(turn) = shown.map.turn {
            self.examined.insert(turn);
        }
        if !Rc::ptr_eq(&self.shown, shown) {
            self.shown = shown.clone();
            self.stand(ui);
        } else if self.examined != prev_examined {
            for person in &shown.map.people {
                if !person.players.is_empty() {
                    self.examined.insert(person.body);
                }
            }
            self.revision = self.revision.wrapping_add(1);
        }
        let tool = ui.table_map.tool.tool;
        let material = ui.map_material(shown);
        let cells = ui.map_stroke().and_then(|stroke| stroke.cells(shown));
        let next = cells.map(|cells| (cells, tool, material));
        if shifted || next != self.ghost_cells {
            self.ghost_cells = next;
            self.haunt();
        }
    }

    fn stand(&mut self, ui: &UiState) {
        let prev_origin = self.shown.origin.map(|v| v as f32);
        let site = self.shown.map.site;
        let previous: BTreeMap<SubjectKey, ([f32; 3], f32)> = self
            .people
            .iter()
            .map(|(subj, _, p, ..)| {
                (
                    *subj,
                    (
                        [0, 1, 2].map(|k| p.position[k] + prev_origin[k]),
                        p.yaw_radians,
                    ),
                )
            })
            .collect();

        self.tokens.set_library(&ui.appearance);
        let now = std::time::Instant::now();
        let cur_origin = self.shown.origin.map(|v| v as f32);
        let mut people = Vec::new();
        for person in &self.shown.map.people {
            if !person.players.is_empty() {
                self.examined.insert(person.body);
            }
            let Some(at) = person.at.filter(|at| self.shown.seen(*at)) else { continue };
            let id = TokenId(person.body as u32);
            self.tokens.wear_person(id, person);
            let body = self.tokens.body(id).0;
            let aabb = body.document.aabb();
            let tall = (aabb.max[1] - aabb.min[1]).max(1) as f32;
            let scale = PERSON_HEIGHT * self.shown.feet() as f32 / tall;
            let feet = self.shown.local(at).map(|v| v as f32);
            let centred =
                |k: usize| feet[k] + 0.5 - (aabb.min[k] + aabb.max[k]) as f32 * 0.5 * scale;
            let pose = Pose {
                position: [centred(0), feet[1], centred(2)],
                yaw_radians: yaw(person.quarter),
            };
            let subject = SubjectKey(person.body);
            let cur_world = [0, 1, 2].map(|k| pose.position[k] + cur_origin[k]);
            if let Some(&(prev_world, prev_yaw)) = previous.get(&subject) {
                let dist = ((cur_world[0] - prev_world[0]).powi(2)
                    + (cur_world[2] - prev_world[2]).powi(2))
                .sqrt();
                let max_walk = 24.0 * self.shown.feet().max(1) as f32;
                if dist > 0.05 && dist <= max_walk {
                    self.walks.insert(
                        subject,
                        TokenWalk {
                            site,
                            from_world: prev_world,
                            from_yaw: prev_yaw,
                            started: now,
                        },
                    );
                }
            }
            let tint = crate::scene::owner_tint(
                person.players.first().map(u64::to_string).as_deref(),
            );
            let always_visible = self.examined.contains(&person.body);
            people.push((subject, id, pose, scale, tint, always_visible));
        }
        self.walks.retain(|subj, w| {
            w.site == site
                && people.iter().any(|(s, ..)| s == subj)
                && now.duration_since(w.started).as_secs_f32() < TOKEN_WALK_SECS
        });
        self.people = people;
    }

    fn haunt(&mut self) {
        self.ghosts.clear();
        self.revision = self.revision.wrapping_add(1);
        let Some((cells, tool, material)) = &self.ghost_cells else { return };
        let key = self.shown.map.materials.get(usize::from(*material));
        self.ghost_colour = match tool {
            Tool::Remove => [214, 72, 58],
            Tool::Loosen => [240, 176, 64],
            Tool::Select => [120, 190, 255],
            Tool::Make => [150, 224, 196],
            Tool::Copy => [238, 214, 110],
            Tool::Land => [150, 206, 120],
            Tool::Water => [86, 150, 232],
            Tool::Place | Tool::Paint => {
                palette::colour(key.map_or("", String::as_str)).map(|v| v.saturating_add(28))
            },
        };
        let mut bricks: BTreeMap<[i32; 3], Vec<[i32; 3]>> = BTreeMap::new();
        for at in cells {
            let local = self.shown.local(*at);
            bricks.entry(local.map(|v| v.div_euclid(GHOST_BRICK))).or_default().push(local);
        }
        for cells in bricks.into_values() {
            let low = [0, 1, 2].map(|k| cells.iter().map(|at| at[k]).min().unwrap_or(0));
            let high = [0, 1, 2].map(|k| cells.iter().map(|at| at[k]).max().unwrap_or(0));
            let size = [0, 1, 2].map(|k| (high[k] - low[k] + 1) as u32);
            let mut volume = Volume::empty(size);
            for at in cells {
                let [x, y, z] = [0, 1, 2].map(|k| (at[k] - low[k]) as u32);
                volume.set(x, y, z, 1);
            }
            let reference = volume.content_ref();
            self.tokens.volumes.insert(reference, volume);
            let pivot = size.map(|n| n.div_ceil(2) as i32);
            self.ghosts.push(Ghost {
                document: BodyDocument::new(reference, pivot),
                at: [0, 1, 2].map(|k| (low[k] + pivot[k]) as f32),
            });
        }
    }

    fn revision(&self) -> u64 {
        let mut hash = DefaultHasher::new();
        (self.shown.serial, self.revision, self.ghosts.len(), self.eyes).hash(&mut hash);
        let now = std::time::Instant::now();
        for (subject, id, pose, scale, _, always) in &self.people {
            (subject.0, self.tokens.key(*id), *always).hash(&mut hash);
            let [x, y, z] = pose.position;
            for value in [x, y, z, pose.yaw_radians, *scale] {
                value.to_bits().hash(&mut hash);
            }
            if let Some(walk) = self.walks.get(subject) {
                let elapsed = now.duration_since(walk.started).as_secs_f32();
                if elapsed < TOKEN_WALK_SECS {
                    let tick_60hz = (elapsed * 60.0) as u32;
                    (1u8, tick_60hz).hash(&mut hash);
                }
            }
        }
        hash.finish()
    }

    pub fn inputs(&self, r: &FrameRequest<'_>) -> SceneSignature {
        SceneSignature {
            size: r.size,
            render_scale: r.render_scale,
            camera: Some(self.camera),
            terrain_revision: Some(self.revision()),
            ..Default::default()
        }
    }

    pub fn matches(&self, sig: &SceneSignature) -> bool {
        sig.terrain_revision == Some(self.revision()) && sig.camera == Some(self.camera)
    }

    pub fn draw(
        &mut self,
        r: &FrameRequest<'_>,
        scene: &mut Scene,
    ) -> Result<wgpu::TextureView, String> {
        let limits = scene.atlas_limits();
        if self.drawn != Some(self.shown.serial) {
            scene.bodies_mut().set_geometry(BodyGeometry::March);
            self.horizon.update_ground(Arc::new((*self.shown.ground).clone()));
            self.near_residency.borrow_mut().rebuild();
            self.outer_residency.borrow_mut().rebuild();
            scene.set_terrain_palette(Some(palette::drawn(&self.shown.map.materials, self.shown.origin)));
            scene.set_light(daylight()).map_err(|error| format!("table lighting: {error}"))?;
            scene.set_ambient_occlusion(0.68);
            self.drawn = Some(self.shown.serial);
        }
        let (bands, frames, stats) = self.horizon.frame(self.camera, 1, limits)?;
        for (pool, max_atlas_bytes) in [&self.near_residency, &self.outer_residency]
            .into_iter()
            .zip(stats.atlas_bytes)
        {
            if max_atlas_bytes > 0 {
                pool.borrow_mut().set_limits(isometer_lens::AtlasLimits { max_atlas_bytes, ..limits });
            }
        }
        if stats.cell != self.last_horizon.cell || stats.anchor != self.last_horizon.anchor {
            self.near_residency.borrow_mut().rebuild();
            self.outer_residency.borrow_mut().rebuild();
        } else if (stats.examined_radius, stats.examined_centre)
            != (self.last_horizon.examined_radius, self.last_horizon.examined_centre)
        {
            self.outer_residency.borrow_mut().rebuild();
        }
        self.last_horizon = stats;
        let near = PagedTerrain::new(&self.near_residency, &bands[0], &frames[0], self.shown.serial);
        let outer = (!frames[1].keys.is_empty())
            .then(|| PagedTerrain::new(&self.outer_residency, &bands[1], &frames[1], self.shown.serial));
        let camera = bands[0].rebased_camera(self.camera);

        let now = std::time::Instant::now();
        let cur_origin = self.shown.origin.map(|v| v as f32);
        self.walks.retain(|_, w| {
            w.site == self.shown.map.site
                && now.duration_since(w.started).as_secs_f32() < TOKEN_WALK_SECS
        });
        for (subject, id, ..) in &self.people {
            scene.bodies_mut().set_palette(*subject, Some(self.tokens.colours(*id)));
            let seed = isometer::derive_pattern_seed(subject.0, 0);
            scene.bodies_mut().set_pattern_seed(*subject, (seed != 0).then_some(seed));
            let motion_seed = subject.0.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            scene.bodies_mut().set_motion_seed(*subject, Some(motion_seed));
            let motion = match self.walks.get(subject) {
                Some(w) => {
                    let elapsed = now.duration_since(w.started).as_secs_f32();
                    let u = (elapsed / TOKEN_WALK_SECS).clamp(0.0, 1.0);
                    isometer::BodyMotion {
                        motion_seed,
                        time_seconds: elapsed,
                        walk_phase: Some(u.fract()),
                        walk_amplitude: (1.0 - (u - 0.85).max(0.0) / 0.15).clamp(0.0, 1.0),
                    }
                }
                None => isometer::BodyMotion {
                    motion_seed,
                    time_seconds: 0.0,
                    walk_phase: None,
                    walk_amplitude: 0.0,
                },
            };
            scene.bodies_mut().set_body_motion(*subject, Some(motion));
        }
        for index in 0..self.ghosts.len() {
            let subject = SubjectKey(GHOST + index as u64);
            scene.bodies_mut().set_palette(subject, Some(vec![[0; 3], self.ghost_colour]));
        }
        let drawn = self.people.iter().filter(|(subject, ..)| Some(subject.0) != self.eyes);
        let people = drawn.map(|(subject, id, pose, scale, tint, always_visible)| {
            let interp_pose = match self.walks.get(subject) {
                Some(w) => {
                    let u = (now.duration_since(w.started).as_secs_f32() / TOKEN_WALK_SECS)
                        .clamp(0.0, 1.0);
                    let smooth = u * u * (3.0 - 2.0 * u);
                    let from_local = [0, 1, 2].map(|k| w.from_world[k] - cur_origin[k]);
                    let dy = (pose.yaw_radians - w.from_yaw + std::f32::consts::PI)
                        .rem_euclid(std::f32::consts::TAU)
                        - std::f32::consts::PI;
                    Pose {
                        position: [0, 1, 2]
                            .map(|k| from_local[k] + (pose.position[k] - from_local[k]) * smooth),
                        yaw_radians: w.from_yaw + dy * smooth,
                    }
                }
                None => *pose,
            };
            SceneBody {
                subject: *subject,
                document: &self.tokens.body(*id).0.document,
                pose: interp_pose,
                scale: *scale,
                grounded: true,
                tint: *tint,
                materials: &[],
                always_visible: *always_visible,
                damage: &[],
            }
        });
        let ghosts = self.ghosts.iter().enumerate().map(|(index, ghost)| SceneBody {
            subject: SubjectKey(GHOST + index as u64),
            document: &ghost.document,
            pose: Pose { position: ghost.at, yaw_radians: 0. },
            scale: GHOST_SWELL,
            grounded: false,
            tint: [1.; 3],
            materials: &[],
            always_visible: true,
            damage: &[],
        });
        let bodies: Vec<_> = people.chain(ghosts).collect();
        let mut encoder = r
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Table map") });
        let bg = if self.haze.is_some() { SKY } else { [0.055, 0.085, 0.116] };
        let mut host = Host {
            previews: GHOST..GHOST + self.ghosts.len() as u64,
            examined: &self.examined,
            hybrid_enabled: self.hybrid_enabled,
        };
        scene.render_with_outer(
            &mut encoder,
            SceneFrame {
                camera,
                bodies: &bodies,
                volumes: SceneVolumes::Voxels(&self.tokens.volumes),
                terrain: Some(&near as &dyn TerrainSource),
                dirty: &[],
                grade: Grade { fog: SKY, fog_start: self.haze.unwrap_or(1.), ..Grade::clay() },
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
            &mut host,
            outer.as_ref().map(|s| s as &dyn TerrainSource),
        )?;
        self.hybrid_stats = scene.hybrid_stats();
        let source = scene.display_texture();
        let image = r.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Table map"),
            size: source.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: source.format().remove_srgb_suffix(),
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let size = source.size();
        encoder.copy_texture_to_texture(source.as_image_copy(), image.as_image_copy(), size);
        r.queue.submit(Some(encoder.finish()));
        Ok(image.create_view(&Default::default()))
    }
}
