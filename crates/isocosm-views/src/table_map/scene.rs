use super::{Shown, build::Tool, palette};
use crate::{
    UiState,
    scene::LookBodies,
};
use isocosm_core::{TokenId, table_map::Cell};
use isometer::{
    BodyGeometry, FrameRequest, GroundTerrain, Pose, Scene, SceneBody, SceneFrame, SceneHost,
    SceneSignature, SceneVolumes, SlabCamera, SubjectKey, TerrainSource,
};
use isometer_core::BodyDocument;
use isometer_core::ground::Ground;
use isometer_lens::{
    Ambient, AtlasLimits, BrickMap, BrickProjectionRevision, Grade, LightBlock, Sun, TerrainAppearance,
};
use isometer_mesh::Volume;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
};

pub(super) const PERSON_HEIGHT: f32 = 6.;
const GHOST: u64 = 1 << 40;
const GHOST_SWELL: f32 = 1.004;
const GHOST_BRICK: i32 = 32;
const SKY: [f32; 3] = [0.60, 0.74, 0.88];

struct Ghost {
    document: BodyDocument,
    at: [f32; 3],
}

pub(crate) struct Pass {
    shown: Rc<Shown>,
    camera: SlabCamera,
    tokens: LookBodies,
    people: Vec<(SubjectKey, TokenId, Pose, f32, [f32; 3])>,
    ghosts: Vec<Ghost>,
    ghost_cells: Option<(Vec<Cell>, Tool, u16)>,
    ghost_colour: [u8; 3],
    drawn: Option<u64>,
    haze: Option<f32>,
    eyes: Option<u64>,
    revision: u64,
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

struct Host {
    previews: std::ops::Range<u64>,
}
impl SceneHost for Host {
    fn body_light(&self) -> Option<LightBlock> {
        Some(daylight())
    }

    fn body_casts_shadow(&self, subject: SubjectKey) -> bool {
        !self.previews.contains(&subject.0)
    }
}

fn yaw(quarter: u8) -> f32 {
    f32::from(quarter % 4) * std::f32::consts::FRAC_PI_2
}

impl Pass {
    pub fn new(ui: &UiState) -> Option<Self> {
        let mut pass = Self {
            shown: ui.table_map.shown.clone()?,
            camera: ui.map_view()?,
            tokens: LookBodies::new(),
            people: Vec::new(),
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

    pub fn sync(&mut self, ui: &UiState) {
        let (Some(shown), Some(camera)) = (&ui.table_map.shown, ui.map_view()) else {
            return;
        };
        self.camera = camera;
        self.haze = ui.map_haze();
        self.eyes = ui.map_through_eyes();
        let shifted = self.shown.origin != shown.origin;
        if !Rc::ptr_eq(&self.shown, shown) {
            self.shown = shown.clone();
            self.stand(ui);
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
        self.tokens.set_library(&ui.appearance);
        let mut people = Vec::new();
        for person in &self.shown.map.people {
            let Some(at) = person.at.filter(|at| self.shown.seen(*at)) else { continue };
            let id = TokenId(person.body as u32);
            self.tokens.wear(id, &person.tags, person.appearance.as_ref());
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
            let tint = crate::scene::owner_tint(
                person.players.first().map(u64::to_string).as_deref(),
            );
            people.push((SubjectKey(person.body), id, pose, scale, tint));
        }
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
        for (subject, id, pose, scale, _) in &self.people {
            (subject.0, self.tokens.key(*id)).hash(&mut hash);
            let [x, y, z] = pose.position;
            for value in [x, y, z, pose.yaw_radians, *scale] {
                value.to_bits().hash(&mut hash);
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
        let terrain = GroundTerrain(&self.shown.ground);
        if self.drawn != Some(self.shown.serial) {
            scene.bodies_mut().set_geometry(BodyGeometry::March);
            scene.set_terrain_map(bricks(&self.shown, scene.atlas_limits())?);
            scene.set_terrain_palette(Some(palette::drawn(&self.shown.map.materials, self.shown.origin)));
            scene.set_light(daylight()).map_err(|error| format!("table lighting: {error}"))?;
            scene.set_ambient_occlusion(0.68);
            self.drawn = Some(self.shown.serial);
        }
        for (subject, id, ..) in &self.people {
            scene.bodies_mut().set_palette(*subject, Some(self.tokens.colours(*id)));
        }
        for index in 0..self.ghosts.len() {
            let subject = SubjectKey(GHOST + index as u64);
            scene.bodies_mut().set_palette(subject, Some(vec![[0; 3], self.ghost_colour]));
        }
        let drawn = self.people.iter().filter(|(subject, ..)| Some(subject.0) != self.eyes);
        let people = drawn.map(|(subject, id, pose, scale, tint)| SceneBody {
            subject: *subject,
            document: &self.tokens.body(*id).0.document,
            pose: *pose,
            scale: *scale,
            grounded: true,
            tint: *tint,
            materials: &[],
            always_visible: false,
            damage: &[],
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
        scene.render(
            &mut encoder,
            SceneFrame {
                camera: self.camera,
                bodies: &bodies,
                volumes: SceneVolumes::Voxels(&self.tokens.volumes),
                terrain: Some(&terrain as &dyn TerrainSource),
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
            &mut Host { previews: GHOST..GHOST + self.ghosts.len() as u64 },
        )?;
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

fn bricks(shown: &Shown, limits: AtlasLimits) -> Result<BrickMap, String> {
    // A new projection writes its whole Ground once, so Ground::revision()
    // alone cannot distinguish two edits that fit the same GPU allocation.
    let ground: &Ground = &shown.ground;
    let revision = BrickProjectionRevision(shown.serial);
    let keys: Vec<[i16; 3]> = ground.keys().collect();
    let Some(first) = keys.first().copied() else {
        return BrickMap::from_ground_keys(ground, revision, keys).map_err(|error| error.to_string());
    };
    let [low, high] = keys.iter().fold([first, first], |mut bounds, key| {
        for axis in 0..3 {
            bounds[0][axis] = bounds[0][axis].min(key[axis]);
            bounds[1][axis] = bounds[1][axis].max(key[axis]);
        }
        bounds
    });
    let extent = [0, 1, 2].map(|axis| (i32::from(high[axis]) - i32::from(low[axis]) + 1) as u32);
    let mut map = BrickMap::with_limits(BrickProjectionRevision(0), keys.len(), extent, limits)
        .map_err(|error| error.to_string())?;
    map.retarget(ground, revision, keys).map_err(|error| error.to_string())?;
    Ok(map)
}
