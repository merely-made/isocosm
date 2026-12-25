use super::{Hit, Shown};
use crate::UiState;
use isocosm_core::table_map::{Cell, MapObject, Paint, anchor, corner, turned};
use serde_json::{Value, json};

mod tools;
pub use tools::{Tool, ToolShape};
pub(crate) use tools::{Making, Shaping, Tools};

const LARGEST_PREVIEW: i64 = 60_000;
const LARGEST_BALL: i64 = 24;
const WALL: i64 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stroke {
    Block([Cell; 2]),
    Walls([Cell; 2], i64),
    Ball(Cell, i64),
    Paint(Paint),
    Cells(Vec<Cell>),
}

impl Stroke {
    pub fn bounds(&self) -> [Cell; 2] {
        match self {
            Stroke::Block(held) | Stroke::Walls(held, _) => *held,
            Stroke::Ball(centre, radius) => {
                [centre.map(|v| v - radius), centre.map(|v| v + radius)]
            },
            Stroke::Paint(paint) => [paint.min, paint.max],
            Stroke::Cells(cells) => {
                let first = cells.first().copied().unwrap_or_default();
                cells.iter().fold([first, first.map(|v| v + 1)], |[low, high], at| {
                    [
                        [0, 1, 2].map(|k| low[k].min(at[k])),
                        [0, 1, 2].map(|k| high[k].max(at[k] + 1)),
                    ]
                })
            },
        }
    }

    fn holds(&self, at: Cell) -> bool {
        match self {
            Stroke::Walls([min, max], rings) => [0, 2]
                .into_iter()
                .any(|k| at[k] < min[k] + WALL * rings || at[k] >= max[k] - WALL * rings),
            Stroke::Ball(centre, radius) => {
                let away: i64 = (0..3).map(|k| (2 * (at[k] - centre[k]) + 1).pow(2)).sum();
                away <= (2 * radius).pow(2)
            },
            Stroke::Block(_) | Stroke::Paint(_) | Stroke::Cells(_) => true,
        }
    }

    pub fn cells(&self, shown: &Shown) -> Option<Vec<Cell>> {
        let most = LARGEST_PREVIEW * shown.feet() * shown.feet();
        match self {
            Stroke::Paint(paint) => return paint.cells(|at| shown.material(at) != 0).ok(),
            Stroke::Cells(cells) => {
                return (cells.len() as i64 <= most).then(|| cells.clone());
            },
            _ => {},
        }
        let [min, max] = self.bounds();
        let count: i64 = (0..3).map(|k| (max[k] - min[k]).max(0)).product();
        (count <= most).then(|| {
            let mut out = Vec::new();
            for x in min[0]..max[0] {
                for y in min[1]..max[1] {
                    out.extend((min[2]..max[2]).map(|z| [x, y, z]).filter(|at| self.holds(*at)));
                }
            }
            out
        })
    }

    fn shape(&self) -> Value {
        match self {
            Stroke::Block([min, max]) => json!({ "Box": { "min": min, "max": max } }),
            Stroke::Ball(centre, radius) => {
                json!({ "Sphere": { "centre": centre, "radius": radius } })
            },
            Stroke::Walls([min, max], rings) => {
                let (y, top) = (min[1], max[1]);
                let points: Vec<Cell> = (0..*rings)
                    .flat_map(|ring| {
                        let inset = WALL * ring;
                        let (x, z) = (min[0] + inset, min[2] + inset);
                        let (far_x, far_z) = (max[0] - inset, max[2] - inset);
                        [
                            [x, y, z + 1],
                            [far_x, y, z + 1],
                            [far_x - 1, y, z],
                            [far_x - 1, y, far_z],
                            [far_x, y, far_z - 1],
                            [x, y, far_z - 1],
                            [x + 1, y, far_z],
                            [x + 1, y, z],
                        ]
                    })
                    .collect();
                json!({ "Wall": { "points": points, "thickness": 1, "height": top - y } })
            },
            Stroke::Paint(_) | Stroke::Cells(_) => Value::Null,
        }
    }
}

fn snap(v: i64, size: i64) -> i64 {
    v.div_euclid(size) * size
}

fn block(shown: &Shown, tools: &Tools, hit: Hit) -> [Cell; 2] {
    let size = tools.size * shown.feet();
    let adds = tools.tool == Tool::Place;
    let touched = if adds { hit.open() } else { hit.at };
    let [x, z] = [snap(touched[0], size), snap(touched[2], size)];
    let y = if adds && hit.normal[1] > 0 {
        hit.at[1] + 1
    } else if adds && hit.normal[1] < 0 {
        hit.at[1] - size
    } else if hit.normal[1] > 0 {
        hit.at[1] + 1 - size
    } else {
        let under = (shown.map.datum..=touched[1])
            .rev()
            .find(|y| shown.material([touched[0], *y, touched[2]]) == 0)
            .map_or(touched[1], |_| {
                let column = if adds { touched } else { hit.open() };
                (shown.map.datum..column[1])
                    .rev()
                    .find(|y| shown.material([column[0], *y, column[2]]) != 0)
                    .map_or(shown.map.datum, |y| y + 1)
            });
        under + snap(touched[1] - under, size)
    };
    [[x, y, z], [x + size, y + size, z + size]]
}

pub(crate) fn object_at(shown: &Shown, at: Cell) -> Option<&MapObject> {
    shown.objects.iter().find(|object| object.cells.iter().any(|(cell, _)| *cell == at))
}

fn dragged(object: &MapObject, from: Hit, to: Hit) -> Option<Cell> {
    let [dx, dz] = [to.at[0] - from.at[0], to.at[2] - from.at[2]];
    if dx == 0 && dz == 0 {
        return None;
    }
    let held = anchor(object.cells.iter().map(|(at, _)| *at))?;
    let own = object.cells.iter().any(|(at, _)| *at == to.at);
    let y = if own { held[1] } else { to.open()[1] };
    Some([held[0] + dx, y, held[2] + dz])
}

fn moved_cells(object: &MapObject, to: Option<Cell>) -> Vec<Cell> {
    let held = anchor(object.cells.iter().map(|(at, _)| *at)).unwrap_or_default();
    let to = to.unwrap_or(held);
    object
        .cells
        .iter()
        .map(|(at, _)| [0, 1, 2].map(|k| at[k] - held[k] + to[k]))
        .collect()
}

fn surface(shown: &Shown, centre: [i64; 2], radius: i64) -> Vec<Cell> {
    let mut out = Vec::new();
    for x in -radius..=radius {
        for z in -radius..=radius {
            if x * x + z * z <= radius * radius + radius {
                let floor = shown.floor(centre[0] + x, centre[1] + z);
                out.extend(floor.map(|y| [centre[0] + x, y, centre[1] + z]));
            }
        }
    }
    out
}

fn drawn(shown: &Shown, tools: &Tools, from: Hit, to: Hit) -> Stroke {
    let first = block(shown, tools, from);
    let mut last = block(shown, tools, to);
    if from.normal[1] != 0 {
        (last[0][1], last[1][1]) = (first[0][1], first[1][1]);
    }
    let mut min = [0, 1, 2].map(|k| first[0][k].min(last[0][k]));
    let mut max = [0, 1, 2].map(|k| first[1][k].max(last[1][k]));
    if tools.tool == Tool::Paint {
        let axis = (0..3).find(|k| from.normal[*k] != 0).unwrap_or(1);
        (min[axis], max[axis]) = (from.at[axis], from.at[axis] + 1);
        let (site, material) = (shown.map.site, tools.material as u8);
        return Stroke::Paint(Paint { site, min, max, normal: from.normal, material });
    }
    if tools.tool == Tool::Copy {
        max[1] = max[1].max(min[1] + tools.height * shown.feet());
        return Stroke::Block([min, max]);
    }
    match tools.shape {
        ToolShape::Box => Stroke::Block([min, max]),
        ToolShape::Floor => {
            if tools.tool == Tool::Place {
                max[1] = min[1] + 1;
            } else {
                min[1] = max[1] - 1;
            }
            Stroke::Block([min, max])
        },
        ToolShape::Walls => {
            let feet = shown.feet();
            max[1] = min[1] + tools.height * feet;
            if [0, 2].into_iter().all(|k| max[k] - min[k] > 2 * WALL * feet) {
                Stroke::Walls([min, max], feet)
            } else {
                Stroke::Block([min, max])
            }
        },
        ToolShape::Ball => {
            let middle = [0, 1, 2].map(|k| (first[0][k] + first[1][k]).div_euclid(2));
            let drawn = [0, 2].map(|k| (to.at[k] - from.at[k]).abs());
            let feet = shown.feet();
            let radius = drawn[0].max(drawn[1]).max((tools.size * feet + 1) / 2);
            Stroke::Ball(middle, radius.min(LARGEST_BALL * feet))
        },
    }
}

pub(crate) fn stroke(shown: &Shown, tools: &Tools, from: Hit, to: Hit) -> Option<Stroke> {
    let cells = match tools.tool {
        Tool::Select => {
            if let Some(object) = object_at(shown, from.at) {
                moved_cells(object, dragged(object, from, to))
            } else {
                let chosen = shown.objects.iter().find(|o| tools.chosen == Some(o.id));
                moved_cells(object_at(shown, to.at).or(chosen)?, None)
            }
        },
        Tool::Make => {
            let (blocks, size) = turned(&tools.blocks(shown)?, tools.turns);
            let origin = corner(tools.lands(shown, to), size);
            blocks
                .into_iter()
                .map(|(at, _)| [0, 1, 2].map(|k| origin[k] + i64::from(at[k])))
                .collect()
        },
        Tool::Land => surface(shown, [to.at[0], to.at[2]], tools.reach(shown)),
        Tool::Water => {
            let at = to.open();
            surface(shown, [at[0], at[2]], tools.reach(shown))
        },
        _ => return Some(drawn(shown, tools, from, to)),
    };
    Some(Stroke::Cells(cells))
}

pub(crate) fn act(tools: &Tools, stroke: &Stroke) -> Value {
    let shape = stroke.shape();
    let op = match tools.tool {
        Tool::Loosen => return json!({ "Lift": { "shape": shape } }),
        Tool::Remove => json!("Carve"),
        _ => json!({ "Fill": tools.material }),
    };
    json!({ "Brush": { "edit": { "op": op, "shape": shape } } })
}

impl UiState {
    pub(crate) fn map_stroke(&self) -> Option<Stroke> {
        let map = &self.table_map;
        if map.side != super::Side::Build || !self.table_map_shown() {
            return None;
        }
        let shown = map.shown.as_ref()?;
        let held = match (map.hover, map.tool.tool, map.tool.copied) {
            (None, Tool::Copy, Some(copied)) => return Some(Stroke::Block(copied)),
            (hover, ..) => hover,
        };
        let Some(hover) = held else {
            let chosen = shown.objects.iter().find(|o| map.tool.chosen == Some(o.id));
            return chosen
                .filter(|_| map.tool.tool == Tool::Select)
                .map(|object| Stroke::Cells(moved_cells(object, None)));
        };
        let from = match map.press {
            Some(super::Press::Build { from }) => from,
            _ => hover,
        };
        stroke(shown, &map.tool, from, hover)
    }

    pub(crate) fn build_stroke(&mut self, from: Hit, to: Hit) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        self.table_map.tool.material = self.map_material(&shown);
        let tools = self.table_map.tool.clone();
        let site = shown.map.site;
        let hidden = match tools.tool {
            Tool::Place | Tool::Paint => [from, to].iter().any(|hit| shown.hidden_above(*hit)),
            Tool::Make | Tool::Water => shown.hidden_above(to),
            Tool::Land => surface(&shown, [to.at[0], to.at[2]], tools.reach(&shown))
                .iter()
                .any(|at| shown.covered([at[0], at[2]])),
            _ => false,
        };
        if hidden {
            self.status = "Part of that is hidden. Press Show more, then build there.".into();
            return;
        }
        match tools.tool {
            Tool::Select => {
                let object = object_at(&shown, from.at);
                self.table_map.tool.chosen = object.map(|object| object.id);
                let moved = object.and_then(|object| {
                    Some((object.id, dragged(object, from, to)?))
                });
                if let Some((id, at)) = moved {
                    self.change_object(id, json!({ "Move": at }));
                }
            },
            Tool::Make => match tools.placing(&shown) {
                Some(what) => {
                    self.table_map.hover = None;
                    self.request_map(
                        "vtt.map-place",
                        json!({
                            "site": site,
                            "at": tools.lands(&shown, to),
                            "turns": tools.turns,
                            "loose": tools.loose,
                            "what": what,
                        }),
                    );
                },
                None => self.status = "Choose something to put down first.".into(),
            },
            Tool::Land => self.request_map(
                "vtt.map-land",
                json!({
                    "site": site,
                    "at": to.at,
                    "radius": tools.radius,
                    "how": tools.shaping.label(),
                    "step": tools.step,
                }),
            ),
            Tool::Water => self.request_map(
                "vtt.map-water",
                json!({
                    "site": site,
                    "at": to.open(),
                    "radius": tools.radius,
                    "depth": tools.depth,
                    "remove": tools.drain,
                }),
            ),
            Tool::Copy => {
                self.table_map.tool.copied = Some(drawn(&shown, &tools, from, to).bounds());
            },
            _ => match drawn(&shown, &tools, from, to) {
                Stroke::Paint(paint) => self.request_map("vtt.map-paint", json!(paint)),
                drawn => {
                    let act = act(&tools, &drawn);
                    self.request_map("vtt.map-build", json!({ "site": site, "act": act }));
                },
            },
        }
    }

    pub(crate) fn change_object(&mut self, object: u64, change: Value) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        self.request_map(
            "vtt.map-object",
            json!({ "site": shown.map.site, "object": object, "change": change }),
        );
    }

    pub(crate) fn keep_copy(&mut self) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        let Some([min, max]) = self.table_map.tool.copied else {
            self.status = "Drag a box around what you want to keep first.".into();
            return;
        };
        let name = self.fields.text("build:copy").trim().to_owned();
        if name.is_empty() {
            self.status = "Give the copy a name first.".into();
            return;
        }
        self.status.clear();
        self.request_map(
            "vtt.map-keep",
            json!({ "site": shown.map.site, "name": name, "min": min, "max": max }),
        );
    }

    pub(crate) fn map_material(&self, shown: &Shown) -> u16 {
        let held = self.table_map.tool.material;
        if held > 1 && usize::from(held) < shown.map.materials.len() {
            return held;
        }
        let named = |key: &str| shown.map.materials.iter().position(|held| held == key);
        named("build:stone-block")
            .or_else(|| named("world:rock"))
            .unwrap_or(3) as u16
    }
}
