use crate::native::TableEdit;
use cosmograph::{Session, spatial::embodiment::site_window};
use isocosm_core::table_map::{Paint, WIDEST_VIEW};
use isometer_core::hunk::{CubeRotation, HunkContent};
use isometer_space::{Edit, Op, Shape, table::TableAct, volume::Volume};
use std::collections::BTreeSet;

const SIDES: [[i64; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

pub(super) fn faces(at: [i64; 3]) -> [[i64; 3]; 6] {
    SIDES.map(|side| [0, 1, 2].map(|k| at[k] + side[k]))
}

pub(super) fn exposed(
    volume: &Volume,
    mut sees: impl FnMut([i64; 3]) -> bool,
) -> Vec<([i64; 3], u16)> {
    let (min, max) = (volume.min, volume.max);
    let (low, high) = (volume.datum, volume.ceiling());
    let (width, depth) = (max[0] - min[0], max[1] - min[1]);
    let height = high - low;
    if width <= 0 || depth <= 0 || height <= 0 {
        return Vec::new();
    }
    let m = volume.materials;
    let mut cells = vec![m.air; (width * depth * height) as usize];
    let index = |[x, y, z]: [i64; 3]| ((x * depth + z) * height + y) as usize;
    for x in 0..width {
        for z in 0..depth {
            for y in 0..height {
                let at = [min[0] + x, low + y, min[1] + z];
                cells[index([x, y, z])] = volume.material(at).unwrap_or(m.air);
            }
        }
    }
    let inside = |[x, y, z]: [i64; 3]| {
        (0..width).contains(&x) && (0..depth).contains(&z) && (0..height).contains(&y)
    };
    let mut seen = vec![0_u8; cells.len()];
    let mut out = Vec::new();
    for x in 0..width {
        for z in 0..depth {
            for y in 0..height {
                let material = cells[index([x, y, z])];
                if material == m.air {
                    continue;
                }
                let shown = faces([x, y, z]).into_iter().any(|face| {
                    if !inside(face) {
                        return face[1] >= height
                            && sees([min[0] + face[0], low + face[1], min[1] + face[2]]);
                    }
                    let open = cells[index(face)];
                    let clear =
                        open == m.air || open == m.water && material != m.water;
                    clear && {
                        let known = &mut seen[index(face)];
                        if *known == 0 {
                            let at = [min[0] + face[0], low + face[1], min[1] + face[2]];
                            *known = 1 + u8::from(sees(at));
                        }
                        *known == 2
                    }
                });
                if shown {
                    out.push(([min[0] + x, low + y, min[1] + z], u16::from(material)));
                }
            }
        }
    }
    out
}

pub(super) fn painted(session: &Session, paint: &Paint) -> Result<TableEdit, String> {
    let genesis = session.sim.genesis();
    let template = genesis.rules.spatial_templates.as_ref().ok_or("this world has no ground")?;
    if (0..3).any(|k| !(1..=WIDEST_VIEW).contains(&paint.max[k].saturating_sub(paint.min[k]))) {
        return Err("that is too much to paint at once".into());
    }
    crate::native::in_region(session, paint.min)?;
    let side = session.sim.atlas()?.footprint.side as i64;
    let min = [paint.min[0] - 1, paint.min[2] - 1].map(|v| v.clamp(0, side));
    let max = [paint.max[0] + 1, paint.max[2] + 1].map(|v| v.clamp(0, side));
    let depth = site_window(template, [min[0], 0, min[1]]).depth;
    let volume = session.sim.volume(paint.site, min, max, depth)?;
    let (air, water) = (volume.materials.air, volume.materials.water);
    let solid = |at| volume.material(at).is_some_and(|m| m != air && m != water);
    let cells: BTreeSet<[i64; 3]> = paint
        .cells(solid)?
        .into_iter()
        .filter(|at| volume.material(*at) != Some(paint.material))
        .collect();
    let Some(low) = cells.iter().copied().reduce(|a, b| [0, 1, 2].map(|k| a[k].min(b[k]))) else {
        return Err("there is nothing there to paint".into());
    };
    let high = cells.iter().copied().fold(low, |a, b| [0, 1, 2].map(|k| a[k].max(b[k])));
    let size = [0, 1, 2].map(|k| (high[k] - low[k] + 1) as u32);
    let content = HunkContent::from_fn(size, |v| {
        let at = [0, 1, 2].map(|k| low[k] + i64::from(v[k]));
        if cells.contains(&at) { paint.material } else { 0 }
    });
    Ok(TableEdit::Act(TableAct::Brush {
        edit: Edit {
            op: Op::Fill(paint.material),
            shape: Shape::Content {
                content: content.volume_ref(),
                at: low,
                rotation: CubeRotation::IDENTITY,
                flipped: false,
            },
        },
        content: Some(content),
        to: Default::default(),
    }))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CacheKey {
    pub site: u64,
    pub min: [i64; 2],
    pub max: [i64; 2],
    pub eye: Option<([i64; 3], u64)>,
    pub revisions: [u64; 4],
}

pub(crate) struct Cached {
    pub key: CacheKey,
    pub volume: Volume,
    pub chunks: Vec<([i64; 2], String)>,
}

pub(crate) fn revisions(session: &Session, site: u64) -> [u64; 4] {
    let state = session.sim.state();
    [
        state.stores.get(&site).map_or(0, |store| store.revision()),
        state.hunks.get(&site).map_or(0, |table| table.revision),
        state.cells.sites.get(&site).map_or(0, |cells| cells.revision),
        state.edits.len() as u64,
    ]
}
