use std::cell::Cell;
use std::collections::BTreeSet;
use std::ops::Range;
use std::time::{Duration, Instant};

use isometer::BrickSource;
use isometer::core::ground::{BRICK, MAX_MATERIAL, Terrain};
use isocosm_core::MapDocument;

use super::SiteColumns;
use super::overlay::Overlays;
use super::terrain::{MapTerrain, VOID_SURFACE, VOXELS_PER_TILE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Column {
    surface: i32,
    top: u8,
    body: u8,
}

const VOID: Column = Column {
    surface: VOID_SURFACE,
    top: 0,
    body: 0,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileColumns {
    width: i32,
    height: i32,
    origin: (i32, i32),
    cells: Vec<Column>,
    tallest: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnChange {
    pub tiles: usize,
    pub bricks: Vec<[i16; 3]>,
}

impl TileColumns {
    pub fn of(map: &MapDocument, overlays: &Overlays) -> Self {
        let terrain = MapTerrain::with_overlays(map, Some(overlays));
        let (width, height) = terrain.size();
        let extent = terrain.extent();
        let mut cells = Vec::with_capacity(width as usize * height as usize);
        let mut tallest = VOID_SURFACE;
        for row in 0..height {
            for col in 0..width {
                let (x, z) = terrain.column(col, row);
                let surface = terrain.surface(extent, x, z);
                let column = if surface < 0 {
                    VOID
                } else {
                    Column {
                        surface,
                        top: terrain.material(x, z, 0).min(MAX_MATERIAL),
                        body: terrain.material(x, z, 1).min(MAX_MATERIAL),
                    }
                };
                tallest = tallest.max(column.surface);
                cells.push(column);
            }
        }
        let (x, z) = terrain.column(0, 0);
        Self {
            width: width as i32,
            height: height as i32,
            origin: (-x / VOXELS_PER_TILE, -z / VOXELS_PER_TILE),
            cells,
            tallest,
        }
    }

    fn cell(&self, col: i32, row: i32) -> Option<&Column> {
        let inside = (0..self.width).contains(&col) && (0..self.height).contains(&row);
        inside.then(|| &self.cells[(row * self.width + col) as usize])
    }

    fn at(&self, x: i32, z: i32) -> Option<&Column> {
        self.cell(
            x.div_euclid(VOXELS_PER_TILE) + self.origin.0,
            z.div_euclid(VOXELS_PER_TILE) + self.origin.1,
        )
    }

    fn corner(&self, col: i32, row: i32) -> (i32, i32) {
        (
            (col - self.origin.0) * VOXELS_PER_TILE,
            (row - self.origin.1) * VOXELS_PER_TILE,
        )
    }

    pub fn changed(&self, before: &TileColumns) -> Option<ColumnChange> {
        if (self.width, self.height, self.origin) != (before.width, before.height, before.origin) {
            return None;
        }
        let mut change = ColumnChange::default();
        let mut bricks = BTreeSet::new();
        let span =
            |from: i32| from.div_euclid(BRICK)..=(from + VOXELS_PER_TILE - 1).div_euclid(BRICK);
        for (index, (now, was)) in self.cells.iter().zip(&before.cells).enumerate() {
            if now == was {
                continue;
            }
            change.tiles += 1;
            let top = now.surface.max(was.surface);
            if top < 0 {
                continue;
            }
            let index = index as i32;
            let (x, z) = self.corner(index % self.width, index / self.width);
            for kz in span(z) {
                for kx in span(x) {
                    for ky in 0..=top.div_euclid(BRICK) {
                        bricks.insert([kx as i16, ky as i16, kz as i16]);
                    }
                }
            }
        }
        change.bricks = bricks.into_iter().collect();
        Some(change)
    }
}

#[derive(Clone, Copy)]
enum From<'a> {
    Tiles(&'a TileColumns),
    Site(&'a SiteColumns),
}

pub struct BoardBricks<'a> {
    from: From<'a>,
    ceiling: Option<i32>,
    made: Cell<Duration>,
}

impl<'a> BoardBricks<'a> {
    pub fn new(columns: &'a TileColumns, ceiling: Option<i32>) -> Self {
        Self::made(From::Tiles(columns), ceiling)
    }

    pub fn of_site(columns: &'a SiteColumns, ceiling: Option<i32>) -> Self {
        Self::made(From::Site(columns), ceiling)
    }

    fn made(from: From<'a>, ceiling: Option<i32>) -> Self {
        Self {
            from,
            ceiling,
            made: Cell::new(Duration::ZERO),
        }
    }

    pub fn fill_time(&self) -> Duration {
        self.made.get()
    }

    fn top(&self, surface: i32) -> i32 {
        self.ceiling.map_or(surface, |ceiling| surface.min(ceiling))
    }
}

impl BoardBricks<'_> {
    fn tile_bounds(&self, columns: &TileColumns) -> Option<[[i16; 3]; 2]> {
        let top = self.top(columns.tallest);
        if top < 0 {
            return None;
        }
        let key = |voxel: i32| voxel.div_euclid(BRICK) as i16;
        let low = columns.corner(0, 0);
        let high = columns.corner(columns.width, columns.height);
        Some([
            [key(low.0), 0, key(low.1)],
            [key(high.0 - 1), key(top), key(high.1 - 1)],
        ])
    }

    fn tile_layers(&self, columns: &TileColumns, column: [i16; 2]) -> Range<i16> {
        let [x, z] = column.map(|key| i32::from(key) * BRICK);
        let cells = |from: i32, origin: i32| {
            from.div_euclid(VOXELS_PER_TILE) + origin
                ..=(from + BRICK - 1).div_euclid(VOXELS_PER_TILE) + origin
        };
        let mut top = -1;
        for row in cells(z, columns.origin.1) {
            for col in cells(x, columns.origin.0) {
                if let Some(cell) = columns.cell(col, row) {
                    top = top.max(self.top(cell.surface));
                }
            }
        }
        if top < 0 {
            0..0
        } else {
            0..top.div_euclid(BRICK) as i16 + 1
        }
    }

    fn fill_tiles(&self, columns: &TileColumns, key: [i16; 3], out: &mut [u8]) {
        let [x0, y0, z0] = key.map(|k| i32::from(k) * BRICK);
        for z in 0..BRICK {
            for x in 0..BRICK {
                let Some(column) = columns.at(x0 + x, z0 + z) else {
                    continue;
                };
                let top = self.top(column.surface);
                for y in y0.max(0)..=top.min(y0 + BRICK - 1) {
                    let material = if y == column.surface {
                        column.top
                    } else {
                        column.body
                    };
                    out[(((y - y0) * BRICK + z) * BRICK + x) as usize] = material;
                }
            }
        }
    }
}

impl BrickSource for BoardBricks<'_> {
    fn bounds(&self) -> Option<[[i16; 3]; 2]> {
        match self.from {
            From::Tiles(columns) => self.tile_bounds(columns),
            From::Site(columns) => columns.bounds(self.ceiling),
        }
    }

    fn layers(&self, column: [i16; 2]) -> Range<i16> {
        match self.from {
            From::Tiles(columns) => self.tile_layers(columns, column),
            From::Site(columns) => columns.layers(column, self.ceiling),
        }
    }

    fn fill(&self, key: [i16; 3], out: &mut [u8]) {
        let started = Instant::now();
        out.fill(0);
        match self.from {
            From::Tiles(columns) => self.fill_tiles(columns, key, out),
            From::Site(columns) => columns.fill(key, self.ceiling, out),
        }
        self.made.set(self.made.get() + started.elapsed());
    }
}
