use std::ops::Range;
use std::rc::Rc;

use isocosm_core::{MapDocument, TileCoord};
use isocosm_native::native::standing::{SiteBoard, covers, trunk};
use isometer::core::ground::{AIR, BRICK};
use isonetry::lift::{Laid, Painted, level_cells, tile_kind};

mod columns;
mod palette;
#[cfg(test)]
mod tests;

pub use columns::SiteColumns;
pub(super) use palette::SitePalette;

const WIDEST: i32 = 2_048;
const SLOPE: f32 = 0.577_350_3;

pub struct SiteCells {
    board: Rc<SiteBoard>,
    laid: Laid,
    tile: i32,
    step: i32,
    corner: [i32; 2],
    base: i32,
    tops: Vec<i32>,
    canopy: i32,
    first: [i16; 2],
    across: [usize; 2],
    layers: Vec<[i16; 2]>,
    leaves: Vec<bool>,
}

impl std::fmt::Debug for SiteCells {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SiteCells").field("board", &self.board).finish_non_exhaustive()
    }
}

struct Scan {
    top: Option<i32>,
    exposed: i32,
    highest: i32,
    leaf: Option<i32>,
}

impl SiteCells {
    pub fn of(board: Rc<SiteBoard>, laid: Laid) -> Option<Self> {
        let tile = i32::try_from(board.grid.cells_per_square).ok()?;
        let size = [i32::try_from(board.columns).ok()?, i32::try_from(board.rows).ok()?];
        if size.iter().any(|n| *n == 0 || n.checked_mul(tile).is_none_or(|n| n > WIDEST)) { return None; }
        let step = i32::try_from(level_cells(board.grid.cells_per_square)).ok()?;
        let volume = board.volume();
        let [x, _, z] = volume.to_ground([board.first[0], volume.datum, board.first[1]]);
        let floor = |floor: i64| (floor - volume.datum) as i32;
        let base = floor(board.squares.iter().map(|square| square.floor).min()?);
        let leaves: Vec<bool> = board.materials.iter().map(|key| covers(key)).collect();
        let trunks: Vec<bool> = board.materials.iter().map(|key| trunk(key)).collect();
        let last = [x + size[0] * tile - 1, z + size[1] * tile - 1];
        let first = [x, z].map(|at| at.div_euclid(BRICK) as i16);
        let across = [0, 1].map(|k| (last[k].div_euclid(BRICK) - i32::from(first[k]) + 1) as usize);
        let wide = (size[0] * tile) as usize;
        let mut tops = vec![0; wide * (size[1] * tile) as usize];
        let mut layers = vec![[i16::MAX, i16::MIN]; across[0] * across[1]];
        let mut canopy = 0;
        for bz in 0..across[1] {
            for bx in 0..across[0] {
                let key = [first[0] + bx as i16, first[1] + bz as i16];
                let held = &mut layers[bz * across[0] + bx];
                scan(volume.ground(), key, &leaves, &trunks, |[gx, gz], column| {
                    if gx < x || gz < z || gx > last[0] || gz > last[1] { return; }
                    let (col, row) = ((gx - x) / tile, (gz - z) / tile);
                    let square = &board.squares[(row * size[0] + col) as usize];
                    let top = column.top.unwrap_or_else(|| floor(square.floor) - 1);
                    tops[(gz - z) as usize * wide + (gx - x) as usize] = top;
                    if let Some(leaf) = column.leaf { canopy = canopy.max(leaf - top); }
                    held[0] = held[0].min(column.exposed.div_euclid(BRICK) as i16);
                    held[1] = held[1].max(column.highest.div_euclid(BRICK) as i16);
                });
            }
        }
        for held in &mut layers {
            if held[0] > held[1] { *held = [0, 0]; }
        }
        Some(Self { laid, tile, step, corner: [x, z], base, tops, canopy, first, across, layers, leaves, board })
    }

    pub fn is_of(&self, board: &Rc<SiteBoard>, laid: &Laid) -> bool {
        Rc::ptr_eq(&self.board, board) && self.laid == *laid
    }

    pub fn stands_at(&self, site: cosmograph::schema::Id, terrain: &str) -> bool {
        self.board.site == site && self.board.terrain == terrain
    }

    pub fn tile(&self) -> i32 { self.tile }
    pub fn step(&self) -> i32 { self.step }
    pub fn corner(&self) -> [i32; 2] { self.corner }
    pub fn base(&self) -> i32 { self.base }
    pub fn size(&self) -> [i32; 2] { [self.board.columns as i32, self.board.rows as i32] }

    pub fn bottom(&self) -> i32 {
        self.layers.iter().map(|held| i32::from(held[0])).min().unwrap_or(0) * BRICK
    }

    pub fn ceiling(&self) -> i32 {
        (self.layers.iter().map(|held| i32::from(held[1])).max().unwrap_or(0) + 1) * BRICK
    }

    pub fn painted(&self, map: &MapDocument, (col, row): TileCoord) -> Painted {
        self.laid.painted(map, col.max(0) as u32, row.max(0) as u32)
    }

    pub fn feet(&self, map: &MapDocument, at: TileCoord) -> Option<i32> {
        if !map.ground.in_bounds(at.0, at.1) || self.painted(map, at).height { return None; }
        let square = self.board.square([at.0 as u32, at.1 as u32])?;
        Some((square.floor - self.board.volume().datum) as i32)
    }

    fn tile_at(&self, x: i32, z: i32) -> Option<TileCoord> {
        let at = ((x - self.corner[0]).div_euclid(self.tile), (z - self.corner[1]).div_euclid(self.tile));
        let [columns, rows] = self.size();
        ((0..columns).contains(&at.0) && (0..rows).contains(&at.1)).then_some(at)
    }

    fn top(&self, x: i32, z: i32) -> i32 {
        let wide = (self.size()[0] * self.tile) as usize;
        self.tops[(z - self.corner[1]) as usize * wide + (x - self.corner[0]) as usize]
    }

    pub fn shades(&self, (col, row): TileCoord) -> impl Iterator<Item = TileCoord> + use<> {
        let reach = (self.canopy as f32 / SLOPE / (self.tile as f32 * std::f32::consts::SQRT_2)).ceil() as i32;
        (0..=reach).flat_map(|k| (-1..=1).flat_map(move |x| (-1..=1).map(move |z| (k + x, k + z))))
            .map(move |(x, z)| (col + x, row + z))
    }

    fn bricks_of(&self, (col, row): TileCoord) -> [std::ops::RangeInclusive<i32>; 2] {
        [col, row].into_iter().enumerate().map(|(k, at)| {
            let from = self.corner[k] + at * self.tile;
            from.div_euclid(BRICK)..=(from + self.tile - 1).div_euclid(BRICK)
        }).collect::<Vec<_>>().try_into().unwrap_or_else(|_| unreachable!("two axes in, two out"))
    }

    fn slot(&self, x: i32, z: i32) -> Option<usize> {
        let at = [x - i32::from(self.first[0]), z - i32::from(self.first[1])];
        let [wide, deep] = self.across.map(|n| n as i32);
        ((0..wide).contains(&at[0]) && (0..deep).contains(&at[1])).then(|| (at[1] * wide + at[0]) as usize)
    }

    fn kinds(&self) -> impl Iterator<Item = &str> {
        self.board.materials.iter().map(|key| tile_kind(key))
    }
}

fn scan(ground: &isometer::core::ground::Ground, [bx, bz]: [i16; 2], leaves: &[bool], trunks: &[bool],
    mut found: impl FnMut([i32; 2], Scan)) {
    let layers: Range<i16> = ground.column_layers([bx, bz]);
    let held: Vec<(i32, &[u8])> = layers.rev()
        .filter_map(|y| Some((i32::from(y) * BRICK, ground.brick_materials([bx, y, bz])?.0.raw())))
        .collect();
    let is = |set: &[bool], material: u8| set.get(usize::from(material)).copied().unwrap_or(false);
    for z in 0..BRICK {
        for x in 0..BRICK {
            let mut column = Scan { top: None, exposed: i32::MAX, highest: i32::MIN, leaf: None };
            let (mut above, mut wood) = (AIR, false);
            for (y0, cells) in &held {
                for y in (0..BRICK).rev() {
                    let material = cells[((y * BRICK + z) * BRICK + x) as usize];
                    let at = y0 + y;
                    if material != AIR {
                        column.highest = column.highest.max(at);
                        if above == AIR { column.exposed = at; }
                        if column.top.is_none() && !wood {
                            if is(leaves, material) { column.leaf.get_or_insert(at); }
                            else if column.leaf.is_some() && is(trunks, material) { wood = true; }
                            else { column.top = Some(at); }
                        }
                    }
                    above = material;
                }
            }
            if column.highest > i32::MIN {
                found([i32::from(bx) * BRICK + x, i32::from(bz) * BRICK + z], column);
            }
        }
    }
}
