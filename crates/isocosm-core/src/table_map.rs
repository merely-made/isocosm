use serde::{Deserialize, Serialize};

mod pieces;
pub use pieces::{Piece, PieceKind};

pub const MAP_VALUE: &str = "Map";
pub const CHUNK_VALUE: &str = "Chunk";
pub const OBJECTS_VALUE: &str = "Objects";
pub const OPEN_VALUE: &str = "Open characters";
pub const STRUCTURES_VALUE: &str = "Structures";
pub const CATALOG_VALUE: &str = "Catalog";
pub const STRUCTURE_SIDE: i64 = 64;
pub const LAND_REACH: i64 = 12;
pub const WATER_DEPTH: i64 = 6;
pub const EDGE_REACH: i64 = 10;
pub const CHUNK_SIDE: i64 = 16;
pub const VIEW_SIDE: i64 = 128;
pub const WIDEST_VIEW: i64 = 512;
pub const SQUARE_FEET: u32 = 5;

pub type Cell = [i64; 3];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableMap {
    pub site: u64,
    pub side: i64,
    pub min: [i64; 2],
    pub max: [i64; 2],
    pub datum: i64,
    pub ceiling: i64,
    pub focus: [i64; 2],
    pub regions: Vec<MapRegion>,
    /// Display-only heights from the regions disclosed to this seat.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chart: Vec<ChartTile>,
    pub cells_per_square: u32,
    pub materials: Vec<String>,
    pub people: Vec<MapPerson>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wildlife: Vec<Wildlife>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub players: Vec<MapPlayer>,
    pub me: u64,
    pub gm: bool,
    pub build: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<u64>,
    #[serde(default)]
    pub neighbours: [Option<u64>; 4],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wildlife {
    pub name: String,
    pub site: u64,
    pub at: Cell,
    pub count: u64,
    pub doing: String,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub exterior: Option<Exterior>,
}

/// Exposed runs of microvoxels, not an inspectable anatomy or a lineage recipe.
/// Each run holds x, y, z, length along x and an index into the visible palette.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Exterior {
    pub size:[u32;3],
    pub runs:Vec<[u32;5]>,
    pub palette:Vec<[u8;3]>,
    pub pattern:u32,

}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChartTile {
    pub offset: [i64;2],
    pub heights: Vec<(i64,u8)>,
}
pub const CHART_SAMPLES: i64 = 16;

impl TableMap {
    pub fn cells_per_foot(&self) -> i64 {
        i64::from(self.cells_per_square / SQUARE_FEET).max(1)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapRegion {
    pub site: u64,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPlayer {
    pub participant: u64,
    pub name: String,
    pub gm: bool,
    pub builds: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPerson {
    pub body: u64,
    pub key: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Cell>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elsewhere: Option<(u64, [i64; 2])>,
    #[serde(default)]
    pub quarter: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub players: Vec<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// A visual default only. Never saved back with the player's overrides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_frame: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<crate::Look>,
    pub movable: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lent: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<MapAsk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<MapCopy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_of: Option<u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fighting: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapAsk {
    pub by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapCopy {
    pub body: u64,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run(pub u8, pub u8, pub i32, pub u8, pub u16);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapChunk {
    pub site: u64,
    pub at: [i64; 2],
    pub runs: Vec<Run>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapObject {
    pub id: u64,
    pub cells: Vec<(Cell, u16)>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

pub type Block = ([i32; 3], u8);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Structure {
    pub name: String,
    pub by: u64,
    pub size: [u32; 3],
    pub runs: Vec<Run>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared: bool,
}

impl Structure {
    pub fn pack(name: String, by: u64, blocks: &[Block]) -> Self {
        let (blocks, size) = settled(blocks);
        let chunk = MapChunk::runs_of(
            blocks
                .iter()
                .map(|([x, y, z], material)| (*y, *z as u8, *x as u8, u16::from(*material))),
        );
        Self { name, by, size, runs: chunk, shared: false }
    }

    pub fn blocks(&self) -> Vec<Block> {
        let chunk = MapChunk { site: 0, at: [0, 0], runs: self.runs.clone() };
        chunk
            .cells()
            .map(|(at, material)| (at.map(|v| v as i32), material as u8))
            .collect()
    }
}

pub fn settled(blocks: &[Block]) -> (Vec<Block>, [u32; 3]) {
    let low = [0, 1, 2].map(|k| blocks.iter().map(|b| b.0[k]).min().unwrap_or(0));
    let high = [0, 1, 2].map(|k| blocks.iter().map(|b| b.0[k]).max().unwrap_or(-1));
    let moved = blocks
        .iter()
        .map(|(at, material)| ([0, 1, 2].map(|k| at[k] - low[k]), *material))
        .collect();
    (moved, [0, 1, 2].map(|k| (high[k] - low[k] + 1).max(0) as u32))
}

pub fn turned(blocks: &[Block], quarters: u8) -> (Vec<Block>, [u32; 3]) {
    let spun: Vec<Block> = blocks
        .iter()
        .map(|([x, y, z], material)| {
            let [x, z] = match quarters % 4 {
                0 => [*x, *z],
                1 => [-z, *x],
                2 => [-x, -z],
                _ => [*z, -x],
            };
            ([x, *y, z], *material)
        })
        .collect();
    settled(&spun)
}

pub fn swelled(blocks: Vec<Block>, by: i64) -> Vec<Block> {
    let by = by.clamp(1, 16) as i32;
    if by == 1 {
        return blocks;
    }
    let mut out = Vec::with_capacity(blocks.len() * (by * by * by) as usize);
    for ([x, y, z], material) in blocks {
        for dx in 0..by {
            for dy in 0..by {
                out.extend((0..by).map(|dz| ([x * by + dx, y * by + dy, z * by + dz], material)));
            }
        }
    }
    out
}

pub fn corner(anchor: Cell, size: [u32; 3]) -> Cell {
    [
        anchor[0] - i64::from(size[0]) / 2,
        anchor[1],
        anchor[2] - i64::from(size[2]) / 2,
    ]
}

pub fn anchor(cells: impl IntoIterator<Item = Cell>) -> Option<Cell> {
    let mut cells = cells.into_iter();
    let first = cells.next()?;
    let (low, high) = cells.fold((first, first), |(low, high), at| {
        (
            [0, 1, 2].map(|k| low[k].min(at[k])),
            [0, 1, 2].map(|k| high[k].max(at[k])),
        )
    });
    Some([
        low[0] + (high[0] - low[0] + 1) / 2,
        low[1],
        low[2] + (high[2] - low[2] + 1) / 2,
    ])
}

impl MapChunk {
    pub fn pack(site: u64, at: [i64; 2], cells: impl IntoIterator<Item = (Cell, u16)>) -> Self {
        let local: Vec<(i32, u8, u8, u16)> = cells
            .into_iter()
            .map(|([x, y, z], material)| {
                let [x, z] = [x - at[0], z - at[1]].map(|v| v.clamp(0, CHUNK_SIDE - 1) as u8);
                (y as i32, z, x, material)
            })
            .collect();
        let runs = Self::runs_of(local);
        Self { site, at, runs }
    }

    fn runs_of(local: impl IntoIterator<Item = (i32, u8, u8, u16)>) -> Vec<Run> {
        let mut local: Vec<_> = local.into_iter().collect();
        local.sort_unstable();
        let mut runs: Vec<Run> = Vec::new();
        for (y, z, x, material) in local {
            match runs.last_mut() {
                Some(run)
                    if run.1 == z
                        && run.2 == y
                        && run.4 == material
                        && run.0 + run.3 == x =>
                {
                    run.3 += 1;
                },
                _ => runs.push(Run(x, z, y, 1, material)),
            }
        }
        runs
    }

    pub fn cells(&self) -> impl Iterator<Item = (Cell, u16)> + '_ {
        self.runs.iter().flat_map(move |Run(x, z, y, length, material)| {
            (0..i64::from(*length)).map(move |step| {
                (
                    [
                        self.at[0] + i64::from(*x) + step,
                        i64::from(*y),
                        self.at[1] + i64::from(*z),
                    ],
                    *material,
                )
            })
        })
    }

    pub fn fits(&self) -> bool {
        let side = CHUNK_SIDE as u32;
        self.runs.iter().all(|Run(x, z, _, length, _)| {
            u32::from(*z) < side && u32::from(*x) + u32::from(*length) <= side && *length > 0
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenCharacters {
    pub me: u64,
    pub people: Vec<(u64, String)>,
}

pub const PAINT_REACH: i64 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    pub site: u64,
    pub min: Cell,
    pub max: Cell,
    pub normal: Cell,
    pub material: u8,
}

impl Paint {
    pub fn cells(&self, solid: impl Fn(Cell) -> bool) -> Result<Vec<Cell>, String> {
        let Some(axis) = (0..3).find(|k| self.normal[*k] != 0) else {
            return Err("paint needs a face to land on".into());
        };
        let side = self.normal[axis].signum();
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let wide = |k: usize| self.max[k].checked_sub(self.min[k]);
        if [a, b].iter().any(|k| wide(*k).is_none_or(|v| !(1..=WIDEST_VIEW).contains(&v))) {
            return Err("that is too much to paint at once".into());
        }
        let level = self.min[axis];
        let near = (0..=PAINT_REACH).flat_map(|away| [level + away, level - away]);
        let near: Vec<i64> = near.collect();
        let mut out = Vec::new();
        for u in self.min[a]..self.max[a] {
            for v in self.min[b]..self.max[b] {
                let at = |w: i64| {
                    let mut at = [0; 3];
                    (at[axis], at[a], at[b]) = (w, u, v);
                    at
                };
                let face = near.iter().find(|w| solid(at(**w)) && !solid(at(**w + side)));
                out.extend(face.map(|w| at(*w)));
            }
        }
        Ok(out)
    }
}

pub const MATERIAL_COLOURS: [(&str, &str, [u8; 3]); 28] = [
    ("world:water", "Water", [58, 110, 165]),
    ("world:soil", "Soil", [112, 84, 56]),
    ("world:rock", "Rock", [104, 106, 112]),
    ("world:lava", "Lava", [224, 92, 32]),
    ("world:sand", "Sand", [214, 194, 138]),
    ("world:snow", "Snow", [232, 238, 244]),
    ("build:grass", "Grass", [94, 142, 66]),
    ("build:sand", "Sand", [218, 200, 146]),
    ("build:gravel", "Gravel", [140, 136, 130]),
    ("build:clay", "Clay", [172, 124, 98]),
    ("build:snow", "Snow", [234, 240, 246]),
    ("build:ice", "Ice", [160, 206, 228]),
    ("build:cobble", "Cobble", [122, 122, 126]),
    ("build:stone-block", "Stone block", [158, 158, 160]),
    ("build:brick", "Brick", [158, 74, 58]),
    ("build:marble", "Marble", [226, 222, 214]),
    ("build:plank", "Plank", [178, 134, 82]),
    ("build:log", "Log", [104, 74, 46]),
    ("build:leaves", "Leaves", [58, 104, 52]),
    ("build:thatch", "Thatch", [204, 174, 96]),
    ("build:tile", "Roof tile", [122, 58, 52]),
    ("build:glass", "Glass", [176, 214, 220]),
    ("build:iron", "Iron", [92, 98, 108]),
    ("build:gold", "Gold", [230, 186, 66]),
    ("build:cloth", "Cloth", [136, 52, 82]),
    ("build:lamp", "Lamp", [255, 226, 142]),
    ("world:ash", "Ash", [84, 82, 84]),
    ("world:wood", "Wood", [150, 108, 66]),
];

pub fn material_colour(key: &str) -> [u8; 3] {
    if let Some((_, _, colour)) = MATERIAL_COLOURS.iter().find(|(held, ..)| *held == key) {
        return *colour;
    }
    let mut hash: u32 = 0x811c_9dc5;
    for byte in key.bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    [0, 8, 16].map(|shift| 70 + ((hash >> shift) & 0x7f) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_packs_into_runs_and_unpacks_to_the_same_cells() {
        let mut cells: Vec<(Cell, u16)> = (32..48)
            .flat_map(|x| (-16..0).map(move |z| ([x, 3, z], if x == 40 { 5 } else { 2 })))
            .collect();
        cells.push(([33, 4, -2], 9));
        let chunk = MapChunk::pack(7, [32, -16], cells.clone());
        assert_eq!(chunk.runs.len(), 16 * 3 + 1);
        assert!(chunk.fits());
        let mut back: Vec<_> = chunk.cells().collect();
        back.sort_unstable();
        cells.sort_unstable();
        assert_eq!(back, cells);
        let text = serde_json::to_string(&chunk).unwrap();
        assert_eq!(serde_json::from_str::<MapChunk>(&text).unwrap(), chunk);
        assert!(text.len() < 1_200, "{}", text.len());
    }

    #[test]
    fn a_structure_keeps_its_shape_through_packing_and_four_turns() {
        let blocks: Vec<Block> = vec![([4, 1, 9], 2), ([5, 1, 9], 2), ([6, 1, 9], 3), ([4, 2, 10], 5)];
        let kept = Structure::pack("Step".into(), 3, &blocks);
        assert_eq!(kept.size, [3, 2, 2]);
        let mut back = kept.blocks();
        back.sort_unstable();
        let mut quarter = turned(&back, 1);
        assert_eq!(quarter.1, [2, 2, 3]);
        for _ in 0..3 {
            quarter = turned(&quarter.0, 1);
        }
        let mut again = quarter.0;
        again.sort_unstable();
        assert_eq!(again, back);
        assert_eq!(corner([10, 5, 10], [3, 2, 4]), [9, 5, 8]);
        let cells = [[9, 5, 8], [11, 6, 11]];
        assert_eq!(anchor(cells), Some([10, 5, 10]));
    }

    #[test]
    fn paint_follows_a_slope_and_leaves_open_air_alone() {
        let paint = Paint {
            site: 0,
            min: [0, 4, 0],
            max: [4, 5, 1],
            normal: [0, 1, 0],
            material: 7,
        };
        let solid = |[x, y, _]: Cell| x < 3 && y <= x + 3;
        assert_eq!(paint.cells(solid).unwrap(), [[0, 3, 0], [1, 4, 0], [2, 5, 0]]);
        let flat = Paint { normal: [0; 3], ..paint };
        assert!(flat.cells(solid).is_err());
    }
}
