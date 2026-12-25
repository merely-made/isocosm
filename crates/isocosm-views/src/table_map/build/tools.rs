use super::super::{Hit, Shown};
use isocosm_core::table_map::{Cell, LAND_REACH, Piece, PieceKind, Structure, swelled};
use serde_json::{Value, json};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Place,
    Remove,
    Paint,
    Loosen,
    Select,
    Make,
    Copy,
    Land,
    Water,
}

impl Tool {
    pub const ALL: [Tool; 9] = [
        Tool::Place,
        Tool::Remove,
        Tool::Paint,
        Tool::Loosen,
        Tool::Select,
        Tool::Make,
        Tool::Copy,
        Tool::Land,
        Tool::Water,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tool::Place => "Place",
            Tool::Remove => "Remove",
            Tool::Paint => "Paint",
            Tool::Loosen => "Loosen",
            Tool::Select => "Objects",
            Tool::Make => "Pieces",
            Tool::Copy => "Copy",
            Tool::Land => "Ground",
            Tool::Water => "Water",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Tool::Place => "Click to add blocks. Drag to stretch the shape.",
            Tool::Remove => "Click to dig blocks out. Drag to stretch the shape.",
            Tool::Paint => "Click to change what the ground or a wall is made of.",
            Tool::Loosen => "Drag over blocks to turn them into one loose object.",
            Tool::Select => "Click a loose object to pick it. Drag it to move it.",
            Tool::Make => "Choose something, then click the map to put it down.",
            Tool::Copy => "Drag a box around what you built, then name it to keep it.",
            Tool::Land => "Click the ground to shape it with a round brush.",
            Tool::Water => "Click the ground to fill it with water, or to drain it.",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolShape {
    #[default]
    Box,
    Floor,
    Walls,
    Ball,
}

impl ToolShape {
    pub const ALL: [ToolShape; 4] =
        [ToolShape::Box, ToolShape::Floor, ToolShape::Walls, ToolShape::Ball];

    pub fn label(self) -> &'static str {
        match self {
            ToolShape::Box => "Blocks",
            ToolShape::Floor => "Floor",
            ToolShape::Walls => "Room walls",
            ToolShape::Ball => "Ball",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Shaping {
    #[default]
    Raise,
    Lower,
    Smooth,
    Level,
}

impl Shaping {
    pub const ALL: [Shaping; 4] =
        [Shaping::Raise, Shaping::Lower, Shaping::Smooth, Shaping::Level];

    pub fn label(self) -> &'static str {
        match self {
            Shaping::Raise => "Raise",
            Shaping::Lower => "Lower",
            Shaping::Smooth => "Smooth",
            Shaping::Level => "Level",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Making {
    #[default]
    Nothing,
    Piece(PieceKind),
    Saved(Rc<Structure>),
    Item(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tools {
    pub tool: Tool,
    pub shape: ToolShape,
    pub material: u16,
    pub size: i64,
    pub height: i64,
    pub making: Making,
    pub piece: [u8; 3],
    pub main: u16,
    pub trim: u16,
    pub turns: u8,
    pub loose: bool,
    pub shaping: Shaping,
    pub radius: i64,
    pub step: u8,
    pub depth: u8,
    pub drain: bool,
    pub chosen: Option<u64>,
    pub copied: Option<[Cell; 2]>,
}

impl Default for Tools {
    fn default() -> Self {
        Self {
            tool: Tool::Place,
            shape: ToolShape::Box,
            material: 0,
            size: 5,
            height: 10,
            making: Making::Nothing,
            piece: [1; 3],
            main: 0,
            trim: 0,
            turns: 0,
            loose: false,
            shaping: Shaping::Raise,
            radius: 4,
            step: 2,
            depth: 2,
            drain: false,
            chosen: None,
            copied: None,
        }
    }
}

impl Tools {
    pub fn choose_piece(&mut self, kind: PieceKind) {
        self.making = Making::Piece(kind);
        self.piece = kind.usual();
        (self.main, self.trim) = (0, 0);
        self.loose = kind.loose();
    }

    pub fn resize(&mut self, axis: usize, by: i8) {
        if let Making::Piece(kind) = self.making {
            let [low, high] = kind.limits()[axis];
            self.piece[axis] = self.piece[axis].saturating_add_signed(by).clamp(low, high);
        }
    }

    pub fn materials_of(&self, shown: &Shown, kind: PieceKind) -> [u16; 2] {
        let named = |key: &str| {
            let found = shown.map.materials.iter().position(|held| held == key);
            found.unwrap_or(1) as u16
        };
        let held = [self.main, self.trim];
        let usual = kind.materials();
        [0, 1].map(|k| {
            let index = held[k];
            if index > 1 && usize::from(index) < shown.map.materials.len() {
                index
            } else {
                named(usual[k])
            }
        })
    }

    fn piece_of(&self, shown: &Shown, kind: PieceKind) -> Piece {
        let [main, trim] = self.materials_of(shown, kind);
        Piece { kind, size: self.piece, main: main as u8, trim: trim as u8 }
    }

    pub(super) fn placing(&self, shown: &Shown) -> Option<Value> {
        Some(match &self.making {
            Making::Nothing => return None,
            Making::Piece(kind) => json!({ "Piece": self.piece_of(shown, *kind) }),
            Making::Saved(saved) => json!({ "Structure": saved.name }),
            Making::Item(name) => json!({ "Item": name }),
        })
    }

    pub(super) fn blocks(&self, shown: &Shown) -> Option<Vec<([i32; 3], u8)>> {
        let named = |key: &str| {
            let found = shown.map.materials.iter().position(|held| held == key);
            found.unwrap_or(0) as u8
        };
        Some(match &self.making {
            Making::Nothing => return None,
            Making::Piece(kind) => {
                swelled(self.piece_of(shown, *kind).blocks(&named).0, shown.feet())
            },
            Making::Saved(saved) => saved.blocks(),
            Making::Item(_) => {
                let cube = (0..2)
                    .flat_map(|x| (0..2).flat_map(move |y| (0..2).map(move |z| ([x, y, z], 1))));
                swelled(cube.collect(), shown.feet())
            },
        })
    }

    pub(super) fn reach(&self, shown: &Shown) -> i64 {
        self.radius.clamp(1, LAND_REACH) * shown.feet()
    }

    pub(super) fn lands(&self, shown: &Shown, hit: Hit) -> Cell {
        let mut at = hit.open();
        let spans = matches!(self.making, Making::Piece(PieceKind::Bridge));
        while !spans && at[1] > shown.map.datum && shown.material([at[0], at[1] - 1, at[2]]) == 0 {
            at[1] -= 1;
        }
        at
    }
}
