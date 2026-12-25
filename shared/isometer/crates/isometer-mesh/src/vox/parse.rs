use super::{Cell, Colour, MAGIC, MODEL_SIDE, MOST_CELLS, default_palette};
use std::collections::{BTreeMap, BTreeSet};

const MOST_NODES: usize = 20_000;
const MOST_DEPTH: usize = 32;

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        if count > self.0.len() {
            return Err(broken());
        }
        let (held, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(held)
    }

    fn int(&mut self) -> Result<i64, String> {
        let bytes = self.take(4)?.try_into().map_err(|_| broken())?;
        Ok(i64::from(i32::from_le_bytes(bytes)))
    }

    fn count(&mut self) -> Result<usize, String> {
        let count = usize::try_from(self.int()?).map_err(|_| broken())?;
        if count > self.0.len() {
            return Err(broken());
        }
        Ok(count)
    }

    fn text(&mut self) -> Result<&'a [u8], String> {
        let length = self.count()?;
        self.take(length)
    }

    fn dict(&mut self) -> Result<BTreeMap<&'a [u8], &'a str>, String> {
        let mut held = BTreeMap::new();
        for _ in 0..self.count()? {
            let key = self.text()?;
            let value = std::str::from_utf8(self.text()?).map_err(|_| broken())?;
            held.insert(key, value);
        }
        Ok(held)
    }
}

fn broken() -> String {
    "that .vox file is damaged".into()
}

fn unseen(held: &BTreeMap<&[u8], &str>) -> bool {
    held.get(&b"_hidden"[..]).is_some_and(|value| *value == "1")
}

type Turn = [[i64; 3]; 3];

const UPRIGHT: Turn = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

fn turn_of(byte: &str) -> Result<Turn, String> {
    let byte: u8 = byte.parse().map_err(|_| broken())?;
    let first = usize::from(byte & 3);
    let second = usize::from((byte >> 2) & 3);
    if first > 2 || second > 2 || first == second {
        return Err(broken());
    }
    let places = [first, second, 3 - first - second];
    let mut turn = [[0; 3]; 3];
    for (row, place) in places.into_iter().enumerate() {
        turn[row][place] = if byte & (16 << row) == 0 { 1 } else { -1 };
    }
    Ok(turn)
}

fn apply(turn: &Turn, at: Cell) -> Cell {
    [0, 1, 2].map(|row| (0..3).map(|k| turn[row][k] * at[k]).sum())
}

fn compose(outer: &Turn, inner: &Turn) -> Turn {
    [0, 1, 2].map(|row| [0, 1, 2].map(|col| (0..3).map(|k| outer[row][k] * inner[k][col]).sum()))
}

enum Node {
    Transform {
        child: i64,
        layer: i64,
        unseen: bool,
        turn: Turn,
        shift: Cell,
    },
    Group(Vec<i64>),
    Shape(Option<usize>),
}

pub(super) struct Model {
    pub(super) size: [i64; 3],
    pub(super) voxels: Vec<([u8; 3], u8)>,
}

pub(super) struct File {
    pub(super) models: Vec<Model>,
    pub(super) palette: Vec<Colour>,
    nodes: BTreeMap<i64, Node>,
    unseen: BTreeSet<i64>,
}

struct Walk<'a> {
    file: &'a File,
    cells: BTreeMap<Cell, u8>,
    placed: usize,
    visited: usize,
}

impl Walk<'_> {
    fn model(&mut self, index: usize, turn: &Turn, shift: Cell) -> Result<(), String> {
        let model = self.file.models.get(index).ok_or_else(broken)?;
        self.placed += model.voxels.len();
        if self.placed > MOST_CELLS {
            return Err("that .vox file is too large".into());
        }
        let middle = model.size.map(|v| v / 2);
        for (at, colour) in &model.voxels {
            let doubled = [0, 1, 2].map(|k| 2 * (i64::from(at[k]) - middle[k]) + 1);
            let turned = apply(turn, doubled);
            let cell = [0, 1, 2].map(|k| (turned[k] - 1).div_euclid(2).saturating_add(shift[k]));
            self.cells.insert(cell, *colour);
        }
        Ok(())
    }

    fn visit(&mut self, id: i64, turn: Turn, shift: Cell, depth: usize) -> Result<(), String> {
        self.visited += 1;
        if depth > MOST_DEPTH || self.visited > MOST_NODES {
            return Err(broken());
        }
        let file = self.file;
        match file.nodes.get(&id).ok_or_else(broken)? {
            Node::Transform { unseen, layer, .. } if *unseen || file.unseen.contains(layer) => Ok(()),
            Node::Transform {
                child,
                turn: inner,
                shift: moved,
                ..
            } => {
                let moved = apply(&turn, *moved);
                let shift = [0, 1, 2].map(|k| shift[k].saturating_add(moved[k]));
                self.visit(*child, compose(&turn, inner), shift, depth + 1)
            },
            Node::Group(children) => children
                .iter()
                .try_for_each(|child| self.visit(*child, turn, shift, depth + 1)),
            Node::Shape(None) => Ok(()),
            Node::Shape(Some(model)) => self.model(*model, &turn, shift),
        }
    }
}

fn node(id: &[u8], body: &mut Cursor) -> Result<(i64, Node), String> {
    let number = body.int()?;
    let own = body.dict()?;
    let node = match id {
        b"nTRN" => {
            let child = body.int()?;
            body.int()?;
            let layer = body.int()?;
            let frames = body.count()?;
            let (mut turn, mut shift) = (UPRIGHT, [0; 3]);
            for frame in 0..frames {
                let held = body.dict()?;
                if frame > 0 {
                    continue;
                }
                if let Some(rotation) = held.get(&b"_r"[..]) {
                    turn = turn_of(rotation)?;
                }
                if let Some(moved) = held.get(&b"_t"[..]) {
                    let parts: Vec<i64> = moved
                        .split_whitespace()
                        .map(|part| part.parse::<i32>().map(i64::from))
                        .collect::<Result<_, _>>()
                        .map_err(|_| broken())?;
                    shift = parts.try_into().map_err(|_| broken())?;
                }
            }
            Node::Transform {
                child,
                layer,
                unseen: unseen(&own),
                turn,
                shift,
            }
        },
        b"nGRP" => {
            let count = body.count()?;
            Node::Group((0..count).map(|_| body.int()).collect::<Result<_, _>>()?)
        },
        _ => {
            let count = body.count()?;
            let mut first = None;
            for _ in 0..count {
                let model = usize::try_from(body.int()?).map_err(|_| broken())?;
                body.dict()?;
                first.get_or_insert(model);
            }
            Node::Shape(first)
        },
    };
    Ok((number, node))
}

impl File {
    pub(super) fn read(bytes: &[u8]) -> Result<Self, String> {
        let mut file = Cursor(bytes);
        if file.take(4).ok() != Some(&MAGIC[..]) {
            return Err("that is not a .vox file".into());
        }
        file.int()?;
        if file.take(4)? != b"MAIN" {
            return Err(broken());
        }
        let own = file.count()?;
        let inner = file.count()?;
        file.take(own)?;
        let mut chunks = Cursor(file.take(inner)?);
        let mut held = Self {
            models: Vec::new(),
            palette: default_palette(),
            nodes: BTreeMap::new(),
            unseen: BTreeSet::new(),
        };
        let mut size = None;
        while !chunks.0.is_empty() {
            let id = chunks.take(4)?;
            let length = chunks.count()?;
            let below = chunks.count()?;
            let mut body = Cursor(chunks.take(length)?);
            chunks.take(below)?;
            match id {
                b"SIZE" => size = Some([body.int()?, body.int()?, body.int()?]),
                b"XYZI" => {
                    let size: [i64; 3] = size.take().ok_or_else(broken)?;
                    if size.iter().any(|v| !(0..=MODEL_SIDE).contains(v)) {
                        return Err(broken());
                    }
                    let count = body.count()?;
                    let cells = body.take(count.checked_mul(4).ok_or_else(broken)?)?;
                    let voxels: Vec<([u8; 3], u8)> = cells
                        .chunks_exact(4)
                        .filter(|voxel| voxel[3] != 0)
                        .map(|voxel| ([voxel[0], voxel[1], voxel[2]], voxel[3]))
                        .collect();
                    if voxels.iter().any(|(at, _)| (0..3).any(|k| i64::from(at[k]) >= size[k])) {
                        return Err(broken());
                    }
                    held.models.push(Model { size, voxels });
                },
                b"RGBA" => {
                    let colours = body.take(1024)?;
                    for (index, colour) in colours.chunks_exact(4).take(255).enumerate() {
                        held.palette[index + 1] = [colour[0], colour[1], colour[2], colour[3]];
                    }
                },
                b"LAYR" => {
                    let layer = body.int()?;
                    if unseen(&body.dict()?) {
                        held.unseen.insert(layer);
                    }
                },
                b"nTRN" | b"nGRP" | b"nSHP" => {
                    let (number, made) = node(id, &mut body)?;
                    held.nodes.insert(number, made);
                },
                _ => {},
            }
        }
        Ok(held)
    }

    pub(super) fn scene(&self) -> Result<BTreeMap<Cell, u8>, String> {
        let mut walk = Walk {
            file: self,
            cells: BTreeMap::new(),
            placed: 0,
            visited: 0,
        };
        if self.nodes.is_empty() {
            if let Some(first) = self.models.first() {
                walk.model(0, &UPRIGHT, first.size.map(|v| v / 2))?;
            }
        } else {
            walk.visit(0, UPRIGHT, [0; 3], 0)?;
        }
        Ok(walk.cells)
    }
}
