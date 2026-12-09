//! Filling a square's reading from the view, and keeping a board's readings
//! current by re-reading only the squares an edit reached.

use super::{BoardView, Cell, ReadingRule};
use isocosm_core::lattice::{
    CoverMemo, Lattice, OccupancyRevision, SpotReading, Square, SquareReading, Terrain,
};
use std::collections::BTreeMap;

/// One column of a square, read once over the view's span and one cell
/// above it.
struct Column {
    x: i64,
    z: i64,
    low: i64,
    cells: Vec<Cell>,
}

impl Column {
    fn at(&self, y: i64) -> Cell {
        if y < self.low {
            return Cell::Solid;
        }
        self.cells
            .get((y - self.low) as usize)
            .copied()
            .unwrap_or(Cell::Open)
    }

    fn solid(&self, y: i64) -> bool {
        self.at(y) == Cell::Solid
    }

    /// Heights whose cell is open with solid under it, lowest first.
    fn surfaces(&self) -> impl Iterator<Item = i64> + '_ {
        let top = self.low + self.cells.len() as i64;
        (self.low..=top).filter(|y| self.solid(y - 1) && !self.solid(*y))
    }
}

/// What `square` reads under `rule`: each standable surface in its columns
/// (lowest first), with headroom and terrain, at the view's revision.
///
/// Surfaces across the square's columns closer than the band to the one
/// below them are one floor, uneven: its height is the one most columns
/// stand at (the lower on a tie), columns solid at that height cover it, and
/// columns open there are holes in it.
pub fn read_square(
    view: &impl BoardView,
    lattice: &Lattice,
    square: Square,
    rule: &ReadingRule,
) -> SquareReading {
    let [low, high] = view.span();
    let [[x0, x1], [z0, z1]] = lattice.columns(square);
    let columns: Vec<Column> = (x0..x1)
        .flat_map(|x| (z0..z1).map(move |z| (x, z)))
        .map(|(x, z)| Column {
            x,
            z,
            low,
            cells: (low..=high).map(|y| view.cell([x, y, z])).collect(),
        })
        .collect();
    let mut heights: Vec<i64> = columns.iter().flat_map(Column::surfaces).collect();
    heights.sort_unstable();
    heights.dedup();
    let band = i64::from(rule.band.max(1));
    let mut clusters: Vec<Vec<i64>> = Vec::new();
    for h in heights {
        match clusters.last_mut() {
            Some(c) if h - c.last().copied().unwrap_or(h) < band => c.push(h),
            _ => clusters.push(vec![h]),
        }
    }
    let spots = clusters
        .iter()
        .map(|cluster| {
            let floor = cluster
                .iter()
                .map(|h| {
                    (
                        columns
                            .iter()
                            .filter(|c| c.surfaces().any(|s| s == *h))
                            .count(),
                        *h,
                    )
                })
                .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
                .map_or(cluster[0], |(_, h)| h);
            spot(view, &columns, floor, rule)
        })
        .collect();
    SquareReading {
        spots,
        revision: view.revision(),
    }
}

fn spot(view: &impl BoardView, columns: &[Column], floor: i64, rule: &ReadingRule) -> SpotReading {
    let band = i64::from(rule.band.max(1));
    let n = columns.len() as u64;
    let covered = columns.iter().filter(|c| c.solid(floor)).count() as u64;
    let solid: u64 = columns
        .iter()
        .map(|c| (floor..floor + band).filter(|y| c.solid(*y)).count() as u64)
        .sum();
    let open: Vec<&Column> = columns.iter().filter(|c| !c.solid(floor)).collect();
    let top = columns
        .first()
        .map_or(floor, |c| c.low + c.cells.len() as i64);
    let headroom = open
        .iter()
        .map(|c| match (floor..top).find(|y| c.solid(*y)) {
            Some(y) => u32::try_from(y - floor).unwrap_or(u32::MAX),
            None => u32::MAX,
        })
        .min()
        .unwrap_or(0);
    let depth = open
        .iter()
        .map(|c| (floor..).take_while(|y| c.at(*y) == Cell::Fluid).count() as u32)
        .max()
        .unwrap_or(0);
    let hazard = columns
        .iter()
        .find_map(|c| (floor..floor + band).find_map(|y| view.hazard([c.x, y, c.z])));
    let terrain = if rule.blocked.reached(solid, n * band as u64) {
        Terrain::Blocked
    } else if let Some(key) = hazard {
        Terrain::Hazard(key)
    } else if depth > 0 {
        Terrain::Water { depth }
    } else if rule.difficult.reached(covered, n) {
        Terrain::Difficult
    } else {
        Terrain::Open
    };
    SpotReading {
        floor,
        headroom,
        terrain,
        cover_from: CoverMemo::default(),
    }
}

/// A board's readings: every square of an area under one rule, kept at the
/// view's revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readings {
    pub lattice: Lattice,
    pub rule: ReadingRule,
    /// The board's squares, both corners inclusive.
    pub area: [Square; 2],
    pub squares: BTreeMap<Square, SquareReading>,
    /// Squares the last read or update read.
    pub reread: usize,
}

impl Readings {
    /// Every square of `area` read whole.
    pub fn read(
        view: &impl BoardView,
        lattice: Lattice,
        rule: ReadingRule,
        area: [Square; 2],
    ) -> Self {
        let mut squares = BTreeMap::new();
        for col in area[0].col..=area[1].col {
            for row in area[0].row..=area[1].row {
                let s = Square { col, row };
                squares.insert(s, read_square(view, &lattice, s, &rule));
            }
        }
        let reread = squares.len();
        Self {
            lattice,
            rule,
            area,
            squares,
            reread,
        }
    }

    /// Brings the readings to the view's revision after edits whose changed
    /// cells lie in `dirty`, boxes `[lo, hi)` (as the view's dirty bricks
    /// come). Only squares whose columns meet a box are read again; every
    /// reading takes the new revision, and every cover memo is dropped,
    /// since a line may cross a changed cell between two unchanged squares.
    pub fn update(&mut self, view: &impl BoardView, dirty: &[[[i64; 3]; 2]]) {
        let revision = view.revision();
        let mut again = std::collections::BTreeSet::new();
        for [lo, hi] in dirty {
            if (0..3).any(|k| hi[k] <= lo[k]) {
                continue;
            }
            let max = [hi[0] - 1, hi[1] - 1, hi[2] - 1];
            for s in self.lattice.squares_meeting(*lo, max) {
                if self.holds(s) {
                    again.insert(s);
                }
            }
        }
        for s in &again {
            self.squares
                .insert(*s, read_square(view, &self.lattice, *s, &self.rule));
        }
        for reading in self.squares.values_mut() {
            reading.revision = revision;
            for spot in &mut reading.spots {
                spot.cover_from.clear();
            }
        }
        self.reread = again.len();
    }

    pub fn holds(&self, s: Square) -> bool {
        (self.area[0].col..=self.area[1].col).contains(&s.col)
            && (self.area[0].row..=self.area[1].row).contains(&s.row)
    }

    pub fn revision(&self) -> OccupancyRevision {
        self.squares
            .values()
            .next()
            .map(|r| r.revision)
            .unwrap_or_default()
    }

    /// Drops every cover memo: bodies moved.
    pub fn clear_cover(&mut self) {
        for reading in self.squares.values_mut() {
            for spot in &mut reading.spots {
                spot.cover_from.clear();
            }
        }
    }
}
