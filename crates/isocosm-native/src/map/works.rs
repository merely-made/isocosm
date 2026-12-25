use super::shelf::{LARGEST_STRUCTURE, Shelf};
use crate::native::{self, EditInput, TableEdit};
use cosmograph::{Session, schema::{Id, Key}, spatial::embodiment::site_window};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::table_map::{
    Block, Cell, LAND_REACH, Piece, STRUCTURE_SIDE, Structure, WATER_DEPTH, anchor, corner, swelled,
    turned,
};
use isometer_core::hunk::{CubeRotation, HunkContent, HunkId};
use isometer_space::{Edit, Op, Shape, table::Receipt, table::TableAct, volume::Volume};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub site: Id,
    pub at: Cell,
    #[serde(default)]
    pub turns: u8,
    #[serde(default)]
    pub loose: bool,
    pub what: Placing,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Placing {
    Piece(Piece),
    Structure(String),
    Item(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareCopy {
    pub name: String,
    pub shared: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keep {
    pub site: Id,
    pub min: Cell,
    pub max: Cell,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectEdit {
    pub site: Id,
    pub object: u64,
    pub change: ObjectChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectChange {
    Move(Cell),
    Turn(u8),
    Set,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sculpt {
    Raise,
    Lower,
    Smooth,
    Level,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Land {
    pub site: Id,
    pub at: Cell,
    pub radius: u8,
    pub how: Sculpt,
    pub step: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Water {
    pub site: Id,
    pub at: Cell,
    pub radius: u8,
    pub depth: u8,
    #[serde(default)]
    pub remove: bool,
}

#[path = "works/shaping.rs"]
mod shaping;
pub(super) use shaping::{land, water};

pub(super) struct Hands {
    pub access: OrdinaryAccess,
    pub game: Vec<u8>,
    pub fight: bool,
}

impl Hands {
    pub fn run(
        &mut self,
        session: &mut Session,
        site: Id,
        edits: Vec<TableEdit>,
    ) -> Result<(Vec<Key>, Vec<String>), String> {
        let mut candidate = session.clone();
        let mut game = self.game.clone();
        let (mut made, mut outcomes) = (Vec::new(), Vec::new());
        for edit in edits {
            let input = EditInput::new(site, edit, None);
            let before = candidate.entries.len();
            let (outcome, next) =
                native::submit_edit(&mut candidate, game, self.access, &input, self.fight)?;
            game = next;
            made.extend(candidate.entries.get(before).map(|entry| entry.id.clone()));
            outcomes.push(outcome);
        }
        *session = candidate;
        self.game = game;
        Ok((made, outcomes))
    }
}

fn material_id(session: &Session, key: &str) -> u8 {
    let materials = &session.sim.genesis().world.materials;
    let found = materials.iter().position(|held| held.key == key);
    found.and_then(|id| u8::try_from(id).ok()).unwrap_or(0)
}

fn water_of(session: &Session) -> Result<u8, String> {
    match material_id(session, "world:water") {
        0 => Err("this world has no water".into()),
        id => Ok(id),
    }
}

fn side_of(session: &Session) -> Result<i64, String> {
    Ok(session.sim.atlas()?.footprint.side as i64)
}

fn window_over(
    session: &Session,
    site: Id,
    min: [i64; 2],
    max: [i64; 2],
) -> Result<Volume, String> {
    let template = session.sim.genesis().rules.spatial_templates.as_ref();
    let template = template.ok_or("this world has no ground")?;
    let side = side_of(session)?;
    let min = min.map(|v| v.clamp(0, side));
    let max = max.map(|v| v.clamp(0, side));
    let depth = site_window(template, [min[0], 0, min[1]]).depth;
    session.sim.volume(site, min, max, depth)
}

fn content_of(cells: &BTreeMap<Cell, u8>) -> Option<(HunkContent, Cell)> {
    let first = *cells.keys().next()?;
    let (low, high) = cells.keys().fold((first, first), |(low, high), at| {
        (
            [0, 1, 2].map(|k| low[k].min(at[k])),
            [0, 1, 2].map(|k| high[k].max(at[k])),
        )
    });
    let size = [0, 1, 2].map(|k| (high[k] - low[k] + 1) as u32);
    let content = HunkContent::from_fn(size, |v| {
        let at = [0, 1, 2].map(|k| low[k] + i64::from(v[k]));
        cells.get(&at).copied().unwrap_or(0)
    });
    Some((content, low))
}

pub(super) fn brush(op: Op, cells: &BTreeMap<Cell, u8>) -> Option<TableEdit> {
    let (content, at) = content_of(cells)?;
    Some(TableEdit::Act(TableAct::Brush {
        edit: Edit {
            op,
            shape: Shape::Content {
                content: content.volume_ref(),
                at,
                rotation: CubeRotation::IDENTITY,
                flipped: false,
            },
        },
        content: Some(content),
        to: Default::default(),
    }))
}

fn item_blocks(session: &Session, name: &str) -> Vec<Block> {
    let lower = name.to_lowercase();
    let weapon = ["sword", "spear", "staff", "bow", "axe", "mace", "club", "lance", "pike"];
    let (material, size) = if weapon.iter().any(|word| lower.contains(word)) {
        ("build:iron", [1, 1, 3])
    } else if lower.contains("book") || lower.contains("tome") || lower.contains("scroll") {
        ("build:cloth", [2, 1, 2])
    } else {
        ("build:plank", [2, 2, 2])
    };
    let material = material_id(session, material).max(1);
    let mut out = Vec::new();
    for x in 0..size[0] {
        for y in 0..size[1] {
            out.extend((0..size[2]).map(|z| ([x, y, z], material)));
        }
    }
    out
}

fn blocks_of(
    session: &Session,
    shelf: &Shelf,
    access: OrdinaryAccess,
    what: &Placing,
) -> Result<Vec<Block>, String> {
    let materials = session.sim.genesis().world.materials.len();
    Ok(match what {
        Placing::Piece(piece) => {
            if [piece.main, piece.trim].iter().any(|m| *m == 0 || usize::from(*m) >= materials) {
                return Err("choose a material for it".into());
            }
            swelled(piece.blocks(&|key| material_id(session, key)).0, native::cells_per_foot(session))
        },
        Placing::Structure(name) => shelf.usable(name, access)?.blocks(),
        Placing::Item(name) => {
            if name.trim().is_empty() || name.chars().count() > 60 {
                return Err("an item needs a short name".into());
            }
            swelled(item_blocks(session, name), native::cells_per_foot(session))
        },
    })
}

pub(super) fn place(
    session: &mut Session,
    shelf: &mut Shelf,
    hands: &mut Hands,
    input: &Place,
) -> Result<(), String> {
    native::in_region(session, input.at)?;
    let what = blocks_of(session, shelf, hands.access, &input.what)?;
    let (blocks, size) = turned(&what, input.turns);
    if blocks.is_empty() {
        return Err("there is nothing in that to place".into());
    }
    let origin = corner(input.at, size);
    let side = side_of(session)?;
    let far = [0, 1, 2].map(|k| origin[k] + i64::from(size[k]));
    if [0, 2].into_iter().any(|k| origin[k] < 0 || far[k] > side) {
        return Err("that does not fit inside the region".into());
    }
    let held: BTreeMap<[u32; 3], u8> = blocks
        .iter()
        .map(|(at, material)| (at.map(|v| v as u32), *material))
        .collect();
    let content = HunkContent::from_fn(size, |v| held.get(&v).copied().unwrap_or(0));
    let item = matches!(input.what, Placing::Item(_));
    if item || input.loose {
        let spawn = TableEdit::Act(TableAct::Spawn {
            content,
            rotation: CubeRotation::IDENTITY,
            at: origin,
        });
        let (_, outcomes) = hands
            .run(session, input.site, vec![spawn])
            .map_err(|why| roomless(&why))?;
        if let Placing::Item(name) = &input.what
            && let Some(object) = outcomes.first().and_then(|outcome| spawned(outcome, input.site))
        {
            shelf.name(input.site, object, name.trim().to_owned());
        }
        return Ok(());
    }
    let mut edits = Vec::new();
    let clears = matches!(&input.what, Placing::Piece(piece) if piece.kind.clears());
    if clears {
        edits.extend(dug(session, input.site, origin, far)?);
    }
    edits.push(TableEdit::Act(TableAct::Brush {
        edit: Edit {
            op: Op::Stamp,
            shape: Shape::Content {
                content: content.volume_ref(),
                at: origin,
                rotation: CubeRotation::IDENTITY,
                flipped: false,
            },
        },
        content: Some(content),
        to: Default::default(),
    }));
    let (made, _) = hands.run(session, input.site, edits)?;
    shelf.together(made);
    Ok(())
}

fn roomless(why: &str) -> String {
    if why.contains("right") || why.contains("seat") {
        why.to_owned()
    } else {
        "there is no room for it there".into()
    }
}

fn spawned(outcome: &str, site: Id) -> Option<u64> {
    let receipt: Receipt = serde_json::from_str(outcome).ok()?;
    let changes = receipt.hunks.get(&site)?;
    let made = changes
        .iter()
        .find(|(_, change)| change.before.is_none() && change.after.is_some());
    made.map(|(id, _)| id.0)
}

fn dug(
    session: &Session,
    site: Id,
    min: Cell,
    max: Cell,
) -> Result<Option<TableEdit>, String> {
    let volume = window_over(session, site, [min[0], min[2]], [max[0], max[2]])?;
    let (air, ceiling) = (volume.materials.air, volume.ceiling());
    let mut cells = BTreeMap::new();
    for x in min[0]..max[0] {
        for y in min[1]..max[1].min(ceiling) {
            for z in min[2]..max[2] {
                if volume.material([x, y, z]).is_some_and(|m| m != air) {
                    cells.insert([x, y, z], 1);
                }
            }
        }
    }
    Ok(brush(Op::Carve, &cells))
}

pub(super) fn keep(
    session: &Session,
    shelf: &mut Shelf,
    access: OrdinaryAccess,
    input: &Keep,
    seen: impl Fn(&Volume, Cell) -> bool,
) -> Result<(), String> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("give the copy a short name".into());
    }
    let wide = [0, 1, 2].map(|k| input.max[k].saturating_sub(input.min[k]));
    let widest = STRUCTURE_SIDE * native::cells_per_foot(session);
    if wide.iter().any(|v| !(1..=widest).contains(v)) {
        return Err(format!("a copy is at most {STRUCTURE_SIDE} feet on each side"));
    }
    let me = access.participant.0;
    let gm = access.seat == Seat::Dm;
    if shelf.structures.get(name).is_some_and(|held| held.by != me) && !gm {
        return Err("someone else saved a copy under that name".into());
    }
    let (min, max) = (input.min, input.max);
    if [min[1], max[1]].iter().any(|y| y.saturating_abs() > 2 * native::HIGHEST) {
        return Err("that box is outside the region".into());
    }
    let volume = window_over(session, input.site, [min[0], min[2]], [max[0], max[2]])?;
    let (air, water) = (volume.materials.air, volume.materials.water);
    let mut blocks = Vec::new();
    for x in min[0]..max[0] {
        for y in min[1].max(volume.datum)..max[1].min(volume.ceiling()) {
            for z in min[2]..max[2] {
                let at = [x, y, z];
                let Some(material) = volume.material(at).filter(|m| *m != air && *m != water)
                else {
                    continue;
                };
                if seen(&volume, at) {
                    blocks.push(([0, 1, 2].map(|k| (at[k] - min[k]) as i32), material));
                }
            }
        }
    }
    if blocks.is_empty() {
        return Err("there is nothing in that box to copy".into());
    }
    if blocks.len() > LARGEST_STRUCTURE {
        return Err("that is too much to keep as one copy".into());
    }
    let shared = shelf.structures.get(name).is_some_and(|held| held.shared);
    shelf.keep(Structure { shared, ..Structure::pack(name.to_owned(), me, &blocks) })
}

pub(super) fn forget(
    shelf: &mut Shelf,
    access: OrdinaryAccess,
    name: &str,
) -> Result<(), String> {
    let held = shelf.usable(name, access)?;
    if access.seat != Seat::Dm && held.by != access.participant.0 {
        return Err("only a GM or whoever saved it may forget it".into());
    }
    shelf.structures.remove(name);
    Ok(())
}

pub(super) fn object(
    session: &mut Session,
    hands: &mut Hands,
    input: &ObjectEdit,
) -> Result<(), String> {
    let hunk = HunkId(input.object);
    if let ObjectChange::Move(to) = input.change {
        native::in_region(session, to)?;
    }
    let act = match input.change {
        ObjectChange::Set => TableAct::Weld { hunk },
        ObjectChange::Remove => TableAct::Remove { hunk },
        ObjectChange::Move(to) => arranged(session, input.site, hunk, 0, Some(to))?,
        ObjectChange::Turn(quarters) => arranged(session, input.site, hunk, quarters, None)?,
    };
    let moved = matches!(act, TableAct::Arrange { .. });
    let result = hands.run(session, input.site, vec![TableEdit::Act(act)]);
    result
        .map(|_| ())
        .map_err(|why| if moved { roomless(&why) } else { why })
}

fn arranged(
    session: &Session,
    site: Id,
    id: HunkId,
    quarters: u8,
    to: Option<Cell>,
) -> Result<TableAct, String> {
    let gone = "that object is no longer there";
    let atlas = session.sim.atlas()?;
    let table = session.sim.state().hunks.get(&site).ok_or(gone)?;
    let held = table.get(&atlas, site, id)?.ok_or(gone)?;
    let content = table.content(&atlas, held.content).ok_or(gone)?;
    let (was, origin) = held.placement.on_grid(held.pivot).ok_or("that object is still falling")?;
    let spin = CubeRotation::from_matrix([[0, 0, -1], [0, 1, 0], [1, 0, 0]])
        .ok_or("that object cannot turn")?;
    let rotation = (0..quarters % 4).fold(was, |held, _| spin.compose(held));
    let offsets = |rotation: CubeRotation| {
        content
            .solid()
            .map(|(voxel, _)| rotation.cell(voxel.map(i64::from)))
            .collect::<Vec<_>>()
    };
    let now = offsets(was).into_iter().map(|at| [0, 1, 2].map(|k| origin[k] + at[k]));
    let target = match to {
        Some(to) => to,
        None => anchor(now).ok_or(gone)?,
    };
    let next = offsets(rotation);
    let first = *next.first().ok_or(gone)?;
    let (low, high) = next.iter().fold((first, first), |(low, high), at| {
        (
            [0, 1, 2].map(|k| low[k].min(at[k])),
            [0, 1, 2].map(|k| high[k].max(at[k])),
        )
    });
    let size = [0, 1, 2].map(|k| (high[k] - low[k] + 1) as u32);
    let least = corner(target, size);
    let at = [0, 1, 2].map(|k| least[k] - low[k]);
    Ok(TableAct::Arrange { hunk: id, rotation, at })
}

fn object_cells(session: &Session, site: Id) -> Result<BTreeSet<Cell>, String> {
    let atlas = session.sim.atlas()?;
    let Some(table) = session.sim.state().hunks.get(&site) else {
        return Ok(BTreeSet::new());
    };
    let mut out = BTreeSet::new();
    for hunk in table.all(&atlas, site)?.into_values() {
        if let Some(content) = table.content(&atlas, hunk.content) {
            out.extend(hunk.footprint(content).into_iter().flatten().map(|(at, _)| at));
        }
    }
    Ok(out)
}
