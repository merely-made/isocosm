use super::*;
use isocosm_core::table_files::Area;
use isocosm_core::table_map::{Cell, VIEW_SIDE, corner};
use isometer_space::Op;

pub(crate) const TILE: i64 = 64;
pub(crate) use isocosm_core::table_files::AREA_SIDE;

pub(crate) type Cells = BTreeMap<Cell, u8>;

fn volume_over(
    session: &Session,
    site: Id,
    min: [i64; 2],
    max: [i64; 2],
) -> Result<Volume, String> {
    let template = session.sim.genesis().rules.spatial_templates.as_ref();
    let template = template.ok_or("this world has no ground")?;
    let depth = site_window(template, [min[0], 0, min[1]]).depth;
    session.sim.volume(site, min, max, depth)
}

pub(crate) fn region(session: &Session, site: Id) -> Result<Area, String> {
    if !session.sim.state().sites.contains_key(&site) {
        return Err("there is no such region".into());
    }
    let side = session.sim.atlas()?.footprint.side as i64;
    Ok(Area {
        site,
        min: [0, i64::MIN, 0],
        max: [side, i64::MAX, side],
    })
}

pub(crate) fn solid(
    session: &Session,
    game: &GameBindings,
    access: OrdinaryAccess,
    area: Area,
) -> Result<Cells, String> {
    let side = session.sim.atlas()?.footprint.side as i64;
    let whole = area.min[1] == i64::MIN;
    let mut min = [0, 2].map(|k| area.min[k].clamp(0, side));
    let mut max = [0, 2].map(|k| area.max[k].clamp(0, side));
    if (0..2).any(|k| max[k] <= min[k] || !whole && max[k] - min[k] > AREA_SIDE) {
        return Err("choose a box of ground to save".into());
    }
    let gm = access.seat == Seat::Dm;
    let eye = eye_of(session, game, access, area.site);
    if !gm {
        let nothing = "there is nothing there that you can see";
        let (at, range) = eye.ok_or(nothing)?;
        let reach = i64::try_from(range).unwrap_or(side).min(AREA_SIDE / 2 - 1);
        min = [0, 1].map(|k| min[k].max(at[2 * k] - reach));
        max = [0, 1].map(|k| max[k].min(at[2 * k] + reach + 1));
        if (0..2).any(|k| max[k] <= min[k]) {
            return Err(nothing.into());
        }
    }
    let inside = |at: Cell| {
        (0..2).all(|k| (min[k]..max[k]).contains(&at[2 * k]))
            && (area.min[1]..area.max[1]).contains(&at[1])
    };
    let mut cells = Cells::new();
    let mut keep = |at: Cell, material: u16| {
        if inside(at)
            && let Ok(material) = u8::try_from(material)
        {
            cells.insert(at, material);
        }
    };
    if !gm {
        let (at, _) = eye.ok_or("there is nothing there that you can see")?;
        let low = [0, 1].map(|k| min[k].min(at[2 * k]).max(0));
        let high = [0, 1].map(|k| max[k].max(at[2 * k] + 1).min(side));
        let volume = volume_over(session, area.site, low, high)?;
        let viewer = View {
            session,
            game,
            access,
            site: area.site,
            eye,
        };
        for (at, material) in ground::exposed(&volume, |cell| viewer.sees(&volume, cell)) {
            keep(at, material);
        }
    } else if whole && (0..2).any(|k| max[k] - min[k] > AREA_SIDE) {
        for x in (min[0]..max[0]).step_by(VIEW_SIDE as usize) {
            for z in (min[1]..max[1]).step_by(VIEW_SIDE as usize) {
                let low = [x, z].map(|v| (v - 1).max(0));
                let high = [x, z].map(|v| (v + VIEW_SIDE + 1).min(side));
                let volume = volume_over(session, area.site, low, high)?;
                for (at, material) in ground::exposed(&volume, |_| true) {
                    let own =
                        (x..x + VIEW_SIDE).contains(&at[0]) && (z..z + VIEW_SIDE).contains(&at[2]);
                    if own {
                        keep(at, material);
                    }
                }
            }
        }
    } else {
        let volume = volume_over(session, area.site, min, max)?;
        let (low, high) = (
            area.min[1].max(volume.datum),
            area.max[1].min(volume.ceiling()),
        );
        let air = volume.materials.air;
        for x in min[0]..max[0] {
            for y in low..high {
                for z in min[1]..max[1] {
                    if let Some(material) = volume.material([x, y, z]).filter(|m| *m != air) {
                        keep([x, y, z], u16::from(material));
                    }
                }
            }
        }
    }
    if cells.is_empty() {
        return Err("there is nothing there that you can see".into());
    }
    Ok(cells)
}

pub(crate) fn glimpses(
    session: &Session,
    game: &GameBindings,
    access: OrdinaryAccess,
    body: Id,
) -> Result<bool, String> {
    if access.seat == Seat::Dm {
        return Ok(true);
    }
    let Some(held) = game.positions().values().find(|p| p.entity == body) else {
        return Ok(native::open_to_players(session, body));
    };
    let site = held.placement.site;
    let Some(eye) = eye_of(session, game, access, site) else {
        return Ok(false);
    };
    let Ok(at) = held.current(session) else {
        return Ok(false);
    };
    let side = session.sim.atlas()?.footprint.side as i64;
    let (min, max) = window([at[0], at[2]], side, crate::native::cells_per_foot(session));
    let volume = volume_over(session, site, min, max)?;
    let viewer = View {
        session,
        game,
        access,
        site,
        eye: Some(eye),
    };
    Ok(viewer.sees(&volume, at))
}

pub(crate) fn stamp(
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    site: Id,
    at: Cell,
    size: [i64; 3],
    cells: &Cells,
) -> Result<(), String> {
    if !session.sim.state().sites.contains_key(&site) {
        return Err("there is no such region".into());
    }
    let side = session.sim.atlas()?.footprint.side as i64;
    if size.iter().any(|v| !(1..=AREA_SIDE).contains(v)) {
        return Err("that is too large to place".into());
    }
    native::in_region(session, at)?;
    let origin = corner(at, size.map(|v| v as u32));
    let far = [0, 1, 2].map(|k| origin[k].saturating_add(size[k]));
    if [0, 2].into_iter().any(|k| origin[k] < 0 || far[k] > side) {
        return Err("that does not fit inside the region".into());
    }
    let mut tiles: BTreeMap<[i64; 3], Cells> = BTreeMap::new();
    for (cell, material) in cells {
        let tile = cell.map(|v| v.div_euclid(TILE));
        let at = [0, 1, 2].map(|k| origin[k] + cell[k]);
        tiles.entry(tile).or_default().insert(at, *material);
    }
    let edits: Vec<_> = tiles
        .values()
        .filter_map(|tile| works::brush(Op::Stamp, tile))
        .collect();
    if edits.is_empty() {
        return Err("there is nothing in that to place".into());
    }
    let mut hands = works::Hands {
        access,
        game: sections
            .get(crate::endpoint::MODE)
            .cloned()
            .unwrap_or_default(),
        fight: false,
    };
    let (made, _) = hands.run(session, site, edits)?;
    let mut shelf = Shelf::read(sections)?;
    shelf.together(made);
    shelf.write(sections)?;
    sections.insert(crate::endpoint::MODE.into(), hands.game);
    Ok(())
}
