use std::collections::BTreeMap;

mod parse;
#[cfg(test)]
mod tests;

pub const MODEL_SIDE: i64 = 256;
pub const MOST_CELLS: usize = 4_000_000;
const MAGIC: &[u8; 4] = b"VOX ";
const VERSION: u32 = 150;

pub type Colour = [u8; 4];
pub type Cell = [i64; 3];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoxScene {
    pub palette: Vec<Colour>,
    pub cells: BTreeMap<Cell, u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoxModel {
    pub size: [i64; 3],
    pub palette: Vec<Colour>,
    pub cells: BTreeMap<Cell, u8>,
}

fn filed(at: Cell) -> Cell {
    [at[0], -at[2] - 1, at[1]]
}

fn placed(at: Cell) -> Cell {
    [at[0], at[2], -at[1] - 1]
}

pub fn default_palette() -> Vec<Colour> {
    const STEPS: [u8; 6] = [255, 204, 153, 102, 51, 0];
    const RAMP: [u8; 10] = [238, 221, 187, 170, 136, 119, 85, 68, 34, 17];
    let mut held = vec![[0; 4]];
    for red in STEPS {
        for green in STEPS {
            for blue in STEPS {
                held.push([red, green, blue, 255]);
            }
        }
    }
    held.truncate(216);
    for channel in 0..3 {
        for level in RAMP {
            let mut colour = [0, 0, 0, 255];
            colour[channel] = level;
            held.push(colour);
        }
    }
    held.extend(RAMP.map(|level| [level, level, level, 255]));
    held
}

fn word(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(&(value as i32).to_le_bytes());
}

fn chunk(out: &mut Vec<u8>, id: &[u8; 4], content: &[u8]) {
    out.extend_from_slice(id);
    word(out, content.len() as i64);
    word(out, 0);
    out.extend_from_slice(content);
}

fn text(out: &mut Vec<u8>, value: &str) {
    word(out, value.len() as i64);
    out.extend_from_slice(value.as_bytes());
}

fn transform(out: &mut Vec<u8>, id: i64, child: i64, centre: Option<Cell>) {
    let mut body = Vec::new();
    for value in [id, 0, child, -1, 0, 1] {
        word(&mut body, value);
    }
    match centre {
        None => word(&mut body, 0),
        Some([x, y, z]) => {
            word(&mut body, 1);
            text(&mut body, "_t");
            text(&mut body, &format!("{x} {y} {z}"));
        },
    }
    chunk(out, b"nTRN", &body);
}

struct Piece {
    low: [i64; 3],
    high: [i64; 3],
    voxels: Vec<(Cell, u8)>,
}

fn bounds(cells: impl Iterator<Item = Cell>) -> Option<(Cell, Cell)> {
    cells.fold(None, |held, at| {
        let (low, high) = held.unwrap_or((at, at));
        Some((
            [0, 1, 2].map(|k| low[k].min(at[k])),
            [0, 1, 2].map(|k| high[k].max(at[k])),
        ))
    })
}

pub fn write(scene: &VoxScene) -> Result<Vec<u8>, String> {
    if scene.cells.values().any(|index| *index == 0) {
        return Err("that shape cannot be saved as a .vox file".into());
    }
    let (low, high) = bounds(scene.cells.keys().map(|at| filed(*at)))
        .ok_or("there is nothing there to save")?;
    let span = [0, 1, 2].map(|k| high[k].saturating_sub(low[k]).saturating_add(1));
    if span.iter().any(|side| *side > i64::from(i32::MAX / 2)) {
        return Err("that shape cannot be saved as a .vox file".into());
    }
    let corner = [-(span[0] / 2), -(span[1] / 2), 0];
    let mut pieces: BTreeMap<Cell, Piece> = BTreeMap::new();
    for (at, index) in &scene.cells {
        let at = filed(*at);
        let within = [0, 1, 2].map(|k| at[k] - low[k]);
        let tile = within.map(|v| v / MODEL_SIDE);
        let local = within.map(|v| v % MODEL_SIDE);
        let piece = pieces.entry(tile).or_insert(Piece {
            low: local,
            high: local,
            voxels: Vec::new(),
        });
        piece.low = [0, 1, 2].map(|k| piece.low[k].min(local[k]));
        piece.high = [0, 1, 2].map(|k| piece.high[k].max(local[k]));
        piece.voxels.push((local, *index));
    }
    let mut children = Vec::new();
    for piece in pieces.values() {
        let mut size = Vec::new();
        for k in 0..3 {
            word(&mut size, piece.high[k] - piece.low[k] + 1);
        }
        chunk(&mut children, b"SIZE", &size);
        let mut body = Vec::new();
        word(&mut body, piece.voxels.len() as i64);
        for (at, index) in &piece.voxels {
            let [x, y, z] = [0, 1, 2].map(|k| (at[k] - piece.low[k]) as u8);
            body.extend_from_slice(&[x, y, z, *index]);
        }
        chunk(&mut children, b"XYZI", &body);
    }
    transform(&mut children, 0, 1, None);
    let mut group = Vec::new();
    for value in [1, 0, pieces.len() as i64] {
        word(&mut group, value);
    }
    for n in 0..pieces.len() as i64 {
        word(&mut group, 2 + 2 * n);
    }
    chunk(&mut children, b"nGRP", &group);
    for (n, (tile, piece)) in pieces.iter().enumerate() {
        let n = n as i64;
        let centre = [0, 1, 2].map(|k| {
            let size = piece.high[k] - piece.low[k] + 1;
            corner[k] + tile[k] * MODEL_SIDE + piece.low[k] + size / 2
        });
        transform(&mut children, 2 + 2 * n, 3 + 2 * n, Some(centre));
        let mut shape = Vec::new();
        for value in [3 + 2 * n, 0, 1, n, 0] {
            word(&mut shape, value);
        }
        chunk(&mut children, b"nSHP", &shape);
    }
    let mut palette = Vec::with_capacity(1024);
    for index in 1..=256 {
        palette.extend_from_slice(&scene.palette.get(index).copied().unwrap_or([0; 4]));
    }
    chunk(&mut children, b"RGBA", &palette);
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(b"MAIN");
    word(&mut out, 0);
    word(&mut out, children.len() as i64);
    out.extend_from_slice(&children);
    Ok(out)
}

pub fn read(bytes: &[u8]) -> Result<VoxScene, String> {
    let file = parse::File::read(bytes)?;
    let cells = file.scene()?;
    if cells.is_empty() {
        return Err("there is nothing in that .vox file".into());
    }
    Ok(VoxScene {
        palette: file.palette,
        cells: cells.into_iter().map(|(at, index)| (placed(at), index)).collect(),
    })
}

pub fn model(bytes: &[u8]) -> Result<VoxModel, String> {
    let file = parse::File::read(bytes)?;
    let first = file.models.first().ok_or("there is nothing in that .vox file")?;
    let [wide, deep, high] = first.size;
    let cells = first
        .voxels
        .iter()
        .map(|(at, index)| {
            let [x, y, z] = at.map(i64::from);
            ([x, z, deep - 1 - y], *index)
        })
        .collect::<BTreeMap<_, _>>();
    if cells.is_empty() {
        return Err("there is nothing in that .vox file".into());
    }
    Ok(VoxModel {
        size: [wide, high, deep],
        palette: file.palette,
        cells,
    })
}
