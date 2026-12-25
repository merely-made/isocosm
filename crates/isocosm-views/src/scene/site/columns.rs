use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;

use isocosm_core::{MapDocument, TileCoord};
use isometer::core::ground::{AIR, BRICK};

use super::super::columns::ColumnChange;
use super::super::overlay::{Overlays, Tint};
use super::{SiteCells, SitePalette};

const RIM: i32 = 2;
const OPENING: f32 = 0.75;
const VIEW: [f32; 3] = [-0.612_372_4, -0.5, -0.612_372_4];

fn filled(tint: Tint) -> bool { matches!(tint, Tint::Selected | Tint::Path | Tint::Template) }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Square {
    paint: Option<u8>,
    height: Option<i32>,
    cleared: bool,
    behind: Vec<[i32; 3]>,
    mark: Option<u8>,
    hidden: bool,
    dim: bool,
    tint: Option<Tint>,
}

pub struct SiteColumns {
    cells: Rc<SiteCells>,
    palette: SitePalette,
    squares: Vec<Square>,
    layers: Vec<[i16; 2]>,
}

impl SiteColumns {
    pub fn of(cells: &Rc<SiteCells>, map: &MapDocument, overlays: &Overlays) -> Self {
        let palette = SitePalette::of(cells, map);
        let [columns, rows] = cells.size();
        let mut behind: BTreeMap<TileCoord, Vec<[i32; 3]>> = BTreeMap::new();
        for at in &overlays.people {
            let level = i32::from(map.elevation.get(at.0.max(0) as u32, at.1.max(0) as u32).copied().unwrap_or(0));
            let feet = cells.feet(map, *at).unwrap_or(cells.base + level * cells.step);
            let middle = [cells.corner[0] + at.0 * cells.tile + cells.tile / 2, feet + cells.tile * 2 / 3,
                cells.corner[1] + at.1 * cells.tile + cells.tile / 2];
            for shade in cells.shades(*at).collect::<BTreeSet<_>>() { behind.entry(shade).or_default().push(middle); }
        }
        let mut squares = Vec::with_capacity((columns * rows) as usize);
        for row in 0..rows {
            for col in 0..columns {
                let at = (col, row);
                let painted = cells.painted(map, at);
                let kind = map.ground.get(col as u32, row as u32).map_or(0, |kind| kind.0);
                let level = map.elevation.get(col as u32, row as u32).copied().unwrap_or(0);
                squares.push(Square {
                    paint: (painted.ground || painted.height).then(|| palette.painted(kind)),
                    height: painted.height.then(|| cells.base + i32::from(level) * cells.step - 1),
                    cleared: painted.prop,
                    behind: behind.remove(&at).unwrap_or_default(),
                    mark: if overlays.chosen == Some(at) { Some(palette.chosen()) }
                        else if overlays.turn == Some(at) { Some(palette.turn()) } else { None },
                    hidden: kind == 0 || overlays.hidden.contains(&at),
                    dim: overlays.dim.contains(&at),
                    tint: overlays.tint(at),
                });
            }
        }
        let mut held = Self { cells: cells.clone(), palette, squares, layers: Vec::new() };
        held.layers = held.reach();
        held
    }

    fn reach(&self) -> Vec<[i16; 2]> {
        let cells = &self.cells;
        let mut own = cells.layers.clone();
        let deepest = own.iter().map(|held| held[0]).min().unwrap_or(0);
        for (index, square) in self.squares.iter().enumerate() {
            let shown = square.height.map(|top| top.div_euclid(BRICK) as i16);
            if shown.is_none() && !square.hidden { continue; }
            let [xs, zs] = cells.bricks_of(self.at(index));
            for z in zs {
                for x in xs.clone() {
                    let Some(slot) = cells.slot(x, z) else { continue };
                    own[slot][0] = own[slot][0].min(if square.hidden { deepest } else { shown.unwrap_or(deepest) });
                    own[slot][1] = own[slot][1].max(shown.unwrap_or(i16::MIN));
                }
            }
        }
        let [wide, deep] = cells.across;
        let mut out = own.clone();
        for z in 0..deep {
            for x in 0..wide {
                let edge = x == 0 || z == 0 || x + 1 == wide || z + 1 == deep;
                let low = if edge { deepest } else {
                    (z - 1..=z + 1).flat_map(|z| (x - 1..=x + 1).map(move |x| (x, z)))
                        .map(|(x, z)| own[z * wide + x][0]).min().unwrap_or(deepest)
                };
                out[z * wide + x][0] = low;
            }
        }
        out
    }

    fn at(&self, index: usize) -> TileCoord {
        let wide = self.cells.size()[0];
        (index as i32 % wide, index as i32 / wide)
    }

    fn square(&self, (col, row): TileCoord) -> &Square {
        &self.squares[(row * self.cells.size()[0] + col) as usize]
    }

    pub fn cells(&self) -> &Rc<SiteCells> { &self.cells }
    pub(in crate::scene) fn palette(&self) -> &SitePalette { &self.palette }

    pub fn ceiling_of(&self, level: i32) -> i32 {
        self.cells.base + level * self.cells.step + self.cells.step / 2 - 1
    }

    pub fn changed(&self, before: &Self) -> Option<ColumnChange> {
        if !Rc::ptr_eq(&self.cells, &before.cells) || self.palette != before.palette { return None; }
        let mut change = ColumnChange::default();
        let mut bricks = BTreeSet::new();
        for (index, (now, was)) in self.squares.iter().zip(&before.squares).enumerate() {
            if now == was { continue; }
            change.tiles += 1;
            let [xs, zs] = self.cells.bricks_of(self.at(index));
            for z in zs {
                for x in xs.clone() {
                    let Some(slot) = self.cells.slot(x, z) else { continue };
                    let (now, was) = (self.layers[slot], before.layers[slot]);
                    for y in now[0].min(was[0])..=now[1].max(was[1]) {
                        bricks.insert([x as i16, y, z as i16]);
                    }
                }
            }
        }
        change.bricks = bricks.into_iter().collect();
        Some(change)
    }

    fn surface(&self, square: &Square, x: i32, z: i32) -> i32 {
        square.height.unwrap_or_else(|| self.cells.top(x, z))
    }

    pub fn ground_under(&self, from: [f32; 3], along: [f32; 3], voxel: [i32; 3]) -> Option<[i32; 3]> {
        let mut at = voxel;
        let mut far = 0.0_f32;
        let deepest = self.cells.bottom();
        loop {
            let square = self.square(self.cells.tile_at(at[0], at[2])?);
            if at[1] <= self.surface(square, at[0], at[2]) { return Some(at); }
            if at[1] < deepest || along[1] >= 0.0 { return None; }
            far += 0.5;
            at = [0, 1, 2].map(|k| (from[k] + along[k] * far).floor() as i32);
        }
    }

    pub(in crate::scene) fn bounds(&self, ceiling: Option<i32>) -> Option<[[i16; 3]; 2]> {
        let low = self.layers.iter().map(|held| held[0]).min()?;
        let high = self.layers.iter().map(|held| held[1]).max()?;
        let clip = |y: i16| ceiling.map_or(y, |c| y.min(c.div_euclid(BRICK) as i16));
        let ([x, z], [wide, deep]) = (self.cells.first, self.cells.across.map(|n| n as i16));
        Some([[x, clip(low), z], [x + wide - 1, clip(high), z + deep - 1]])
    }

    pub(in crate::scene) fn layers(&self, [x, z]: [i16; 2], ceiling: Option<i32>) -> Range<i16> {
        let Some(slot) = self.cells.slot(x.into(), z.into()) else { return 0..0 };
        let clip = |y: i16| ceiling.map_or(y, |c| y.min(c.div_euclid(BRICK) as i16));
        let [low, high] = self.layers[slot].map(clip);
        low..high + 1
    }

    pub(in crate::scene) fn fill(&self, key: [i16; 3], ceiling: Option<i32>, out: &mut [u8]) {
        let raw = self.cells.board.volume().ground().brick_materials(key).map(|(brick, _)| brick.raw());
        let [x0, y0, z0] = key.map(|k| i32::from(k) * BRICK);
        let ceiling = ceiling.unwrap_or(i32::MAX);
        for z in z0..z0 + BRICK {
            for x in x0..x0 + BRICK {
                let Some(tile) = self.cells.tile_at(x, z) else { continue };
                let square = self.square(tile);
                if square.hidden { continue; }
                let surface = self.surface(square, x, z);
                for y in y0..(y0 + BRICK).min(ceiling.saturating_add(1)) {
                    let index = (((y - y0) * BRICK + z - z0) * BRICK + x - x0) as usize;
                    let held = raw.map_or(AIR, |cells| cells[index]);
                    out[index] = self.shown(square, held, [x, y, z], surface, tile);
                }
            }
        }
    }

    fn shown(&self, square: &Square, held: u8, at: [i32; 3], surface: i32, tile: TileCoord) -> u8 {
        let y = at[1];
        let mut slot = if y > surface {
            let leaf = self.cells.leaves.get(usize::from(held)).copied().unwrap_or(false);
            if square.height.is_some() || square.cleared || leaf && self.hides(square, at) { return 0; }
            self.palette.cell(held, false, at)
        } else if let Some(paint) = square.paint.filter(|_| y == surface || square.height.is_some() && held == AIR) {
            self.palette.grained(paint, at)
        } else {
            self.palette.cell(held, y == surface, at)
        };
        if let Some(tint) = square.tint.filter(|tint| y == surface && slot != 0 && (filled(*tint) || self.rim(at, tile))) {
            slot = self.palette.tint(tint);
        }
        if let Some(mark) = square.mark.filter(|_| y == surface && slot != 0) { slot = mark; }
        if square.dim { self.palette.shroud(slot) } else { slot }
    }

    fn hides(&self, square: &Square, at: [i32; 3]) -> bool {
        let round = self.cells.tile as f32 * OPENING;
        square.behind.iter().any(|person| {
            let away = [0, 1, 2].map(|k| (at[k] - person[k]) as f32);
            let along: f32 = [0, 1, 2].iter().map(|k| away[*k] * VIEW[*k]).sum();
            along < 0.0 && away.iter().map(|v| v * v).sum::<f32>() - along * along < round * round
        })
    }

    fn rim(&self, at: [i32; 3], (col, row): TileCoord) -> bool {
        let cells = &self.cells;
        let rim = (cells.tile * RIM / 15).max(1);
        [at[0] - cells.corner[0] - col * cells.tile, at[2] - cells.corner[1] - row * cells.tile]
            .into_iter().any(|inside| inside < rim || inside >= cells.tile - rim)
    }
}
