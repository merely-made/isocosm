use super::{Pack, id};
use crate::{
    Command, Result,
    asserted::{Assertion, Place},
    datasheet::{native, sheets},
    rules::{Development, Policy},
    schema::{EditBy, Footprint, Id, Key, Material, Site},
    simulation::Genesis,
    site_authoring::Attachment,
};
use isometer_space::{Edit, Op, Shape, hunks::MatterTo};
use serde::Deserialize;
use std::collections::BTreeMap;

const AIR: &str = "world:air";
const FOOTING: i64 = 8;
const WATER_TABLE: i64 = 64;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackGround {
    pub base_unit_micrometres: u64,
    pub side: u64,
    #[serde(default)]
    pub materials: Vec<Key>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteGround {
    pub elevation: i64,
    pub relief: i64,
    pub water: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundEdit {
    pub site: Key,
    pub material: Key,
    pub shape: Shape,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trees {
    #[serde(default)]
    pub weeping: bool,
    pub site: Key,
    pub trunk: Key,
    pub leaf: Key,
    pub height: u32,
    pub crown: u32,
    pub at: Vec<[i64; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Door {
    North,
    East,
    South,
    West,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plot {
    pub site: Key,
    pub min: [i64; 2],
    pub max: [i64; 2],
    pub floor: i64,
    pub wall: i64,
    pub height: i64,
    pub door: Door,
    pub material: Key,
    #[serde(default)]
    pub roof: Option<Roof>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roof {
    pub material: Key,
    #[serde(default)]
    pub chimney: Option<Key>,
}

impl Plot {
    /// Lay the roof as ordinary edits, so opening a cutaway, walking under
    /// the eaves and removing a section all query the same occupied cells.
    fn gable(&self, timber: Op, cover: Op, chimney: Option<Op>) -> Result<Vec<Edit>> {
        use isometer_core::hunk::{ONE, Quat};

        let [x, z] = self.min;
        let [end, back] = self.max;
        let (width, depth) = (end - x, back - z);
        let floor = self.floor;
        let top = floor + self.height;
        if width < 16 || depth < 16 || self.height < 12 || self.wall < 2
            || matches!(timber, Op::Carve) || matches!(cover, Op::Carve)
            || matches!(chimney, Some(Op::Carve))
        {
            return Err("a gabled dwelling needs solid roofing, walls and headroom".into());
        }
        // The long axis carries the ridge. On square plots turn the gable
        // towards the door. Local coordinates are along, up, across.
        let turn = depth > width || (depth == width && matches!(self.door, Door::North | Door::South));
        let (long, span) = if turn { (depth, width) } else { (width, depth) };
        let swap = |a, h, b| if turn { [b, h, a] } else { [a, h, b] };
        let point = |a, h, b| {
            let [dx, y, dz] = swap(a, h, b);
            [x + dx, y, z + dz]
        };
        let mut edits = Vec::new();
        let mut block = |op, a, h, b, u, v, w| edits.push(Edit {
            op, shape: Shape::Box { min: point(a, h, b), max: point(u, v, w) },
        });
        let lip = (self.wall / 4).clamp(1, 4);
        let run = span / 2 + lip;
        let rise = (8 * run + 7) / 15;
        let peak = top + rise;
        // Lintel and loft deck, leaving the floor and door clear underneath.
        block(timber, 0, top - 2, 0, long, top, span);
        // Cut paired lights through opposite walls, inset from the corners.
        let sill = floor + self.height / 3;
        for centre in [long / 4, long - long / 4] {
            let radius = (long / 16).min(5);
            block(Op::Carve, centre - radius, sill, 0, centre + radius, sill + self.height / 3, span);
        }
        let middle = span / 2;
        for a in [0, long - 3] {
            block(timber, a, top, middle - 2, a + 3, peak, middle + 2);
        }
        // A raised ridge cap covers the shared seam on odd and even spans.
        block(cover, -lip, peak, middle - 2, long + lip, peak + 3, middle + 2);
        if let Some(stone) = chimney {
            let a = long - self.wall / 2;
            let b = span / 3;
            block(stone, a - 3, floor, b - 3, a + 3, peak + 6, b + 3);
            block(stone, a - 4, peak + 6, b - 4, a + 4, peak + 8, b + 4);
        }
        // OrientedBox uses doubled cell coordinates. Half-angle 1:4
        // gives 8 rise for 15 run and a 17-unit slope, without float trig.
        for sign in [-1, 1] {
            // Normalize at the hunk's Q30 precision. Rounding the integer
            // length of a smaller vector can exceed the edit's unit tolerance.
            let q = sign * (ONE / 4);
            let rotation = if turn { [ONE, 0, 0, -q] } else { [ONE, q, 0, 0] };
            let offset = swap(long, 2 * top + rise, span + sign * run);
            let half = swap(long + 2 * lip, 4, (17 * run + 14) / 15 + 2);
            edits.push(Edit {
                op: cover,
                shape: Shape::OrientedBox {
                    centre: [2 * x + offset[0], offset[1], 2 * z + offset[2]],
                    half: half.map(|v| v as u64),
                    orientation: Quat::normalized(rotation).ok_or("invalid roof slope")?,
                },
            });
        }
        Ok(edits)
    }

    fn shapes(&self, highest: i64) -> Result<Vec<(bool, Shape)>> {
        let ([x0, z0], [x1, z1], w) = (self.min, self.max, self.wall);
        let (inner_x, inner_z) = ([x0 + w, x1 - w], [z0 + w, z1 - w]);
        if w <= 0 || self.height <= 0 || inner_x[0] + w > inner_x[1] || inner_z[0] + w > inner_z[1] {
            return Err("a dwelling plot too small for its walls and door".into());
        }
        let block = |x: [i64; 2], y: [i64; 2], z: [i64; 2]| Shape::Box {
            min: [x[0], y[0], z[0]],
            max: [x[1], y[1], z[1]],
        };
        let half = |[lo, hi]: [i64; 2]| lo + (hi - lo) / w / 2 * w;
        let (dx, dz) = (half(inner_x), half(inner_z));
        let (door_x, door_z) = match self.door {
            Door::North => ([dx, dx + w], [z0, z0 + w]),
            Door::South => ([dx, dx + w], [z1 - w, z1]),
            Door::West => ([x0, x0 + w], [dz, dz + w]),
            Door::East => ([x1 - w, x1], [dz, dz + w]),
        };
        let top = self.floor + self.height;
        let mut shapes = vec![
            (true, block([x0, x1], [self.floor - FOOTING, top], [z0, z1])),
            (false, block(inner_x, [self.floor, top], inner_z)),
            (false, block(door_x, [self.floor, top], door_z)),
        ];
        if highest > top { shapes.insert(0, (false, block([x0, x1], [top, highest], [z0, z1]))); }
        Ok(shapes)
    }
}

fn conditions(genesis: &Genesis, ground: SiteGround) -> Result<BTreeMap<Key, i64>> {
    let skeleton = genesis.rules.skeleton.as_ref().ok_or("a grounded pack with no skeleton")?;
    Ok(BTreeMap::from([
        ("world:habitable".into(), 1),
        ("world:weather".into(), 0),
        (skeleton.elevation.clone(), ground.elevation),
        (skeleton.relief.clone(), ground.relief),
        (skeleton.water.clone(), ground.water),
    ]))
}

impl Pack {
    pub(super) fn lay_ground(&self, genesis: &mut Genesis) -> Result<()> {
        let Some(ground) = &self.ground else {
            genesis.world.footprint = None;
            let physical = self.sites.iter().any(|s| s.ground.is_some())
                || self.dwellings.iter().any(|d| d.plot.is_some());
            return if physical || !self.edits.is_empty() || !self.trees.is_empty() {
                Err(format!("quick-start pack {} shapes ground it does not declare", self.key))
            } else {
                Ok(())
            };
        };
        if ground.base_unit_micrometres == 0 {
            return Err(format!("quick-start pack {}: a zero base unit", self.key));
        }
        genesis.world.base_unit_micrometres = ground.base_unit_micrometres;
        genesis.world.footprint = Some(Footprint { sides: 4, side: ground.side });
        genesis.world.shape = "shape:plane".into();
        genesis.world.materials = crate::map::default_materials();
        genesis.world.materials.extend(ground.materials.iter().map(|key| Material {
            key: key.clone(), lineage: "world:ground".into(),
            density: None, account: None, flow: None, burn: None,
        }));
        let skeleton = crate::map::default_skeleton();
        genesis.rules.conditions.extend([
            skeleton.elevation.clone(), skeleton.relief.clone(), skeleton.water.clone(),
        ]);
        genesis.rules.skeleton = Some(skeleton);
        for (index, site) in self.sites.iter().enumerate() {
            let shape = site.ground
                .ok_or_else(|| format!("quick-start site {} declares no ground", site.key))?;
            let laid = conditions(genesis, shape)?;
            genesis.sites.get_mut(&(index as Id)).ok_or("a pack site left out of its world")?.conditions = laid;
        }
        Ok(())
    }

    pub(super) fn body(&self, genesis: &mut Genesis) -> Result<Option<Development>> {
        let Some(body) = &self.lineage.body else { return Ok(None) };
        let sheets = sheets();
        let recipe = native::recipe(sheets, &body.recipe, &sheets.banks(&body.palette)?)?;
        let recipe = crate::rules::Recipe { absence: [0, 1], ..recipe };
        let r = &mut genesis.rules;
        for (key, kind) in native::kinds(&body.palette)? {
            if r.kinds.get(&key).is_some_and(|was| *was != kind) {
                return Err(format!("the pack's body replaces the world's part {key}"));
            }
            r.kinds.insert(key, kind);
        }
        if r.functions.is_empty() {
            r.functions = crate::rules::default_functions();
        }
        if r.shapes.is_empty() {
            r.shapes = crate::rules::default_shapes();
        }
        r.affinity.get_or_insert_with(Default::default);
        Ok(Some(Development {
            lexicon: recipe.kinds(), recipe, policy: Policy::default(), domain: 0, clutch: 1,
            anamorphic: false, tracts: vec![], systems: Default::default(), comfort: 0, grammar: None,
        }))
    }

    fn material(&self, key: &str) -> Result<Op> {
        if key == AIR {
            return Ok(Op::Carve);
        }
        let extra = self.ground.iter().flat_map(|g| &g.materials).cloned();
        let index = crate::map::default_materials().into_iter().map(|m| m.key).chain(extra)
            .position(|held| held == key).ok_or_else(|| format!("no ground material {key}"))?;
        u8::try_from(index).map(Op::Fill).map_err(|_| "more materials than a voxel can name".into())
    }

    fn ground_of(&self, site: &Key) -> Result<SiteGround> {
        self.sites.iter().find(|s| s.key == *site).and_then(|s| s.ground)
            .ok_or_else(|| format!("shapes on unknown ground {site}"))
    }

    fn shapes(&self) -> Result<Vec<(&Key, Edit)>> {
        let mut out = Vec::new();
        for e in &self.edits {
            out.push((&e.site, Edit { op: self.material(&e.material)?, shape: e.shape.clone() }));
        }
        for plot in self.dwellings.iter().filter_map(|d| d.plot.as_ref()) {
            let fill = self.material(&plot.material)?;
            let ground = self.ground_of(&plot.site)?;
            for (built, shape) in plot.shapes(ground.elevation + ground.relief + 1)? {
                out.push((&plot.site, Edit { op: if built { fill } else { Op::Carve }, shape }));
            }
            if let Some(roof) = &plot.roof {
                let cover = self.material(&roof.material)?;
                let chimney = roof.chimney.as_deref().map(|key| self.material(key)).transpose()?;
                for edit in plot.gable(fill, cover, chimney)? {
                    out.push((&plot.site, edit));
                }
            }
        }
        Ok(out)
    }

    pub(super) fn shape_ground(
        &self, run: &mut dyn FnMut(Command) -> Result<String>, sites: &BTreeMap<Key, Id>,
    ) -> Result<()> {
        for (key, edit) in self.shapes()? {
            let site = *sites.get(key).ok_or_else(|| format!("ground shaped on unknown site {key}"))?;
            run(Command::Edit { site, edit, by: EditBy::Dev, to: MatterTo::Carver })?;
        }
        self.plant(run, sites)
    }

    fn plant(&self, run: &mut dyn FnMut(Command) -> Result<String>, sites: &BTreeMap<Key, Id>) -> Result<()> {
        for stand in &self.trees {
            let ground = self.ground_of(&stand.site)?;
            let site = *sites.get(&stand.site).ok_or("unknown stand site")?;
            let (Op::Fill(wood), Op::Fill(leaf)) =
                (self.material(&stand.trunk)?, self.material(&stand.leaf)?)
            else { return Err("a tree needs solid materials".into()) };
            let height = u8::try_from(stand.height).map_err(|_| "tree too high")?;
            let reach = u8::try_from(stand.crown).map_err(|_| "tree too wide")?;
            let root = u8::try_from(ground.relief).map_err(|_| "tree root out of range")?;
            for &[x, z] in &stand.at {
                let tree = PlantTreeV1 {
                    base: [x, ground.elevation, z], height, reach, root, wood, leaf,
                    weeping: stand.weeping,
                };
                run(Command::PlantTreeV1 { site, tree })?;
            }
        }
        Ok(())
    }

    pub(super) fn place_dwelling(
        &self, run: &mut dyn FnMut(Command) -> Result<String>, place: Place, plot: Option<&Plot>, next: Id,
    ) -> Result<Id> {
        if self.ground.is_none() {
            return id(&run(Command::Assert(Assertion::Place(place)))?, "site");
        }
        let floor = plot.map(|p| p.floor)
            .or_else(|| self.sites.iter().find(|s| s.key == self.settle.site)
                .and_then(|s| s.ground).map(|g| g.elevation))
            .ok_or("a dwelling with no floor")?;
        let skeleton = crate::map::default_skeleton();
        let geometry = Site { terrain_seed: 0, accounts: BTreeMap::new(), routes: vec![], authored: None,
            conditions: BTreeMap::from([(skeleton.elevation, floor), (skeleton.relief, 0),
                (skeleton.water, floor - WATER_TABLE)]) };
        id(&run(Command::AttachSite { place, attachment: Attachment::New { site: next, geometry } })?, "site")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct PlantTreeV1 {
    base: [i64; 3],
    height: u8,
    reach: u8,
    root: u8,
    wood: u8,
    leaf: u8,
    weeping: bool,
}

impl PlantTreeV1 {
    pub(crate) fn brush(&self, site: Id, materials: usize) -> Result<isometer_space::table::TableAct> {
        use isometer_core::{hunk::{CubeRotation, HunkContent}, tree::{self, Crown, Tissue}};
        use isometer_space::table::TableAct;

        if self.height < 6 || !(3..=40).contains(&self.reach) {
            return Err("tree height or crown outside planting bounds".into());
        }
        if [self.wood, self.leaf].iter().any(|&m| m == isometer_core::AIR || usize::from(m) >= materials) {
            return Err("unknown tree material or air".into());
        }
        let [x, _, z] = self.base;
        let seed = (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).rotate_left(16) ^ site as u32;
        let kind = if self.weeping { Crown::Weeping } else { Crown::Broad };
        let cells = tree::grow(kind, seed, self.height, self.reach, self.root);
        let low = [0, 1, 2].map(|k| cells.keys().map(|p| p[k]).min().unwrap());
        let size = [0, 1, 2].map(|k| (cells.keys().map(|p| p[k]).max().unwrap() - low[k] + 1) as u32);
        let mut at = self.base;
        for k in 0..3 {
            at[k] = at[k].checked_add(i64::from(low[k])).ok_or("tree position overflow")?;
        }
        let content = HunkContent::from_fn(size, |p| {
            match cells.get(&[0, 1, 2].map(|k| low[k] + p[k] as i32)) {
                Some(Tissue::Wood) => self.wood,
                Some(Tissue::Leaf) => self.leaf,
                None => isometer_core::AIR,
            }
        });
        let shape = Shape::Content { content: content.volume_ref(), at,
            rotation: CubeRotation::IDENTITY, flipped: false };
        Ok(TableAct::Brush { edit: Edit { op: Op::Stamp, shape },
            content: Some(content), to: MatterTo::Carver })
    }
}
