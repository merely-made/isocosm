use isometer_mesh::vox::{self, VoxScene};
use super::*;
use crate::endpoint::map::{self, AREA_SIDE, Cells};
use isocosm_core::table_map::material_colour;

const MOST_CELLS: usize = 4_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Shape {
    pub size: [i64; 3],
    pub cells: Cells,
}

impl Shape {
    fn of(cells: &Cells) -> Result<Self, String> {
        let first = *cells.keys().next().ok_or("there is nothing in that")?;
        let (low, high) = cells.keys().fold((first, first), |(low, high), at| {
            (
                [0, 1, 2].map(|k| low[k].min(at[k])),
                [0, 1, 2].map(|k| high[k].max(at[k])),
            )
        });
        let size = [0, 1, 2].map(|k| high[k].saturating_sub(low[k]).saturating_add(1));
        let cells = cells
            .iter()
            .map(|(at, material)| ([0, 1, 2].map(|k| at[k] - low[k]), *material))
            .collect();
        Ok(Self { size, cells })
    }
}

fn keys(session: &Session) -> Vec<String> {
    let materials = &session.sim.genesis().world.materials;
    materials
        .iter()
        .map(|material| material.key.clone())
        .collect()
}

pub(super) fn gather(
    cx: &Ctx,
    session: &Session,
    sections: &BTreeMap<String, Vec<u8>>,
    area: Area,
) -> Result<Shape, String> {
    let game = GameBindings::decode(sections.get(MODE).map_or(&[][..], Vec::as_slice))?;
    Shape::of(&map::solid(session, &game, cx.access, area)?)
}

pub(super) fn region(
    cx: &Ctx,
    session: &Session,
    sections: &BTreeMap<String, Vec<u8>>,
    site: Id,
) -> Result<Shape, String> {
    gather(cx, session, sections, map::region(session, site)?)
}

pub(super) fn to_vox(session: &Session, shape: &Shape) -> Result<Vec<u8>, String> {
    let mut palette = vec![[0; 4]; 256];
    for (index, key) in keys(session).iter().enumerate().take(256).skip(1) {
        let [r, g, b] = material_colour(key);
        palette[index] = [r, g, b, 255];
    }
    vox::write(&VoxScene {
        palette,
        cells: shape.cells.clone(),
    })
}

pub(super) fn to_file(session: &Session, shape: &Shape) -> Result<MapFile, String> {
    let all = keys(session);
    let used: BTreeSet<u8> = shape.cells.values().copied().collect();
    let materials = used
        .iter()
        .map(|id| {
            all.get(usize::from(*id))
                .cloned()
                .ok_or("that ground is of an unknown kind")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let number: BTreeMap<u8, u16> = used.iter().copied().zip(1..).collect();
    let [wide, high, deep] = shape.size;
    let mut held: Vec<(i64, u16)> = shape
        .cells
        .iter()
        .map(|(&[x, y, z], id)| ((y * deep + z) * wide + x, number[id]))
        .collect();
    held.sort_unstable();
    let mut runs: Vec<(u32, u16)> = Vec::new();
    let mut run = |count: i64, material: u16| {
        let Ok(count) = u32::try_from(count) else {
            return;
        };
        match runs.last_mut() {
            _ if count == 0 => {},
            Some((before, last)) if *last == material => *before += count,
            _ => runs.push((count, material)),
        }
    };
    let mut next = 0;
    for (at, material) in held {
        run(at - next, 0);
        run(1, material);
        next = at + 1;
    }
    run(wide * high * deep - next, 0);
    Ok(MapFile {
        size: shape.size,
        materials,
        runs,
    })
}

fn nearest(all: &[String], colour: [u8; 3]) -> Result<u8, String> {
    let away = |key: &String| {
        let held = material_colour(key);
        (0..3)
            .map(|k| u32::from(held[k].abs_diff(colour[k])).pow(2))
            .sum::<u32>()
    };
    let index = all
        .iter()
        .enumerate()
        .skip(1)
        .min_by_key(|(_, key)| (away(key), key.ends_with(":water")))
        .map(|(index, _)| index)
        .ok_or("this world has nothing to build with")?;
    u8::try_from(index).map_err(|_| "this world has too many materials".into())
}

fn named(all: &[String], name: &str) -> Result<u8, String> {
    match all
        .iter()
        .position(|key| key == name)
        .filter(|index| *index > 0)
    {
        Some(index) => u8::try_from(index).map_err(|_| "this world has too many materials".into()),
        None => nearest(all, material_colour(name)),
    }
}

pub(super) fn from_file(session: &Session, file: &MapFile) -> Result<Shape, String> {
    let damaged = "that map file is damaged";
    if file.size.iter().any(|v| !(1..=AREA_SIDE).contains(v)) || file.materials.len() > 256 {
        return Err("that is too large to bring in".into());
    }
    let [wide, high, deep] = file.size;
    let volume = wide * high * deep;
    let all = keys(session);
    let materials = file
        .materials
        .iter()
        .map(|name| named(&all, name))
        .collect::<Result<Vec<_>, _>>()?;
    let mut cells = Cells::new();
    let mut next = 0_i64;
    for &(count, held) in &file.runs {
        let end = next + i64::from(count);
        if end > volume {
            return Err(damaged.into());
        }
        if held > 0 {
            let material = *materials.get(usize::from(held) - 1).ok_or(damaged)?;
            if cells.len() + count as usize > MOST_CELLS {
                return Err("that is too large to bring in".into());
            }
            for n in next..end {
                cells.insert([n % wide, n / (wide * deep), n / wide % deep], material);
            }
        }
        next = end;
    }
    if next != volume || cells.is_empty() {
        return Err(damaged.into());
    }
    Ok(Shape {
        size: file.size,
        cells,
    })
}

pub(super) fn from_vox(session: &Session, scene: &VoxScene) -> Result<Shape, String> {
    let all = keys(session);
    let mut chosen: BTreeMap<u8, u8> = BTreeMap::new();
    let mut cells = Cells::new();
    for (at, index) in &scene.cells {
        let material = match chosen.get(index) {
            Some(material) => *material,
            None => {
                let [r, g, b, _] = *scene.palette.get(usize::from(*index)).ok_or("bad colour")?;
                let material = nearest(&all, [r, g, b])?;
                chosen.insert(*index, material);
                material
            },
        };
        cells.insert(*at, material);
    }
    let shape = Shape::of(&cells)?;
    if shape.size.iter().any(|v| *v > AREA_SIDE) {
        return Err("that is too large to bring in".into());
    }
    Ok(shape)
}

pub(super) fn place(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    bring: &Bring,
    shape: &Shape,
) -> Result<String, String> {
    let (Some(site), Some(at)) = (bring.site, bring.at) else {
        return Err("choose where it goes on the map first".into());
    };
    map::stamp(
        session,
        sections,
        cx.access,
        site,
        at,
        shape.size,
        &shape.cells,
    )?;
    Ok("Placed. One Undo takes it back.".into())
}
