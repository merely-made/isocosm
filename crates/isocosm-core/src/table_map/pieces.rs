use super::{Block, settled};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PieceKind {
    Wall,
    Room,
    House,
    Tower,
    Stairs,
    Bridge,
    Well,
    Fence,
    Oak,
    Pine,
    Palm,
    Rock,
    Table,
    Bed,
    Chest,
}

impl PieceKind {
    pub const ALL: [PieceKind; 15] = [
        PieceKind::Wall,
        PieceKind::Room,
        PieceKind::House,
        PieceKind::Tower,
        PieceKind::Stairs,
        PieceKind::Bridge,
        PieceKind::Well,
        PieceKind::Fence,
        PieceKind::Oak,
        PieceKind::Pine,
        PieceKind::Palm,
        PieceKind::Rock,
        PieceKind::Table,
        PieceKind::Bed,
        PieceKind::Chest,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PieceKind::Wall => "Wall with a door",
            PieceKind::Room => "Room",
            PieceKind::House => "House",
            PieceKind::Tower => "Tower",
            PieceKind::Stairs => "Stairs",
            PieceKind::Bridge => "Bridge",
            PieceKind::Well => "Well",
            PieceKind::Fence => "Fence",
            PieceKind::Oak => "Oak tree",
            PieceKind::Pine => "Pine tree",
            PieceKind::Palm => "Palm tree",
            PieceKind::Rock => "Rock",
            PieceKind::Table => "Table and chairs",
            PieceKind::Bed => "Bed",
            PieceKind::Chest => "Chest",
        }
    }

    pub fn loose(self) -> bool {
        matches!(self, PieceKind::Table | PieceKind::Bed | PieceKind::Chest)
    }

    pub fn clears(self) -> bool {
        matches!(self, PieceKind::Room | PieceKind::House | PieceKind::Tower)
    }

    pub fn axes(self) -> [Option<&'static str>; 3] {
        match self {
            PieceKind::Wall | PieceKind::Fence => [Some("Length"), Some("Height"), None],
            PieceKind::Room | PieceKind::House => [Some("Width"), Some("Wall height"), Some("Depth")],
            PieceKind::Tower => [Some("Across"), Some("Height"), None],
            PieceKind::Stairs => [Some("Width"), Some("Rise"), None],
            PieceKind::Bridge => [Some("Width"), Some("Arch"), Some("Length")],
            PieceKind::Well => [Some("Across"), None, None],
            PieceKind::Oak | PieceKind::Pine | PieceKind::Palm => [None, Some("Height"), None],
            PieceKind::Rock => [Some("Size"), None, None],
            PieceKind::Table => [Some("Length"), None, None],
            PieceKind::Bed => [Some("Width"), None, None],
            PieceKind::Chest => [Some("Length"), None, None],
        }
    }

    pub fn limits(self) -> [[u8; 2]; 3] {
        match self {
            PieceKind::Wall => [[5, 60], [6, 20], [1, 1]],
            PieceKind::Room => [[8, 40], [6, 16], [8, 40]],
            PieceKind::House => [[10, 40], [6, 14], [10, 40]],
            PieceKind::Tower => [[7, 24], [12, 56], [1, 1]],
            PieceKind::Stairs => [[2, 12], [3, 32], [1, 1]],
            PieceKind::Bridge => [[4, 16], [0, 8], [8, 60]],
            PieceKind::Well => [[5, 9], [1, 1], [1, 1]],
            PieceKind::Fence => [[4, 60], [2, 6], [1, 1]],
            PieceKind::Oak | PieceKind::Pine | PieceKind::Palm => [[1, 1], [8, 32], [1, 1]],
            PieceKind::Rock => [[2, 12], [1, 1], [1, 1]],
            PieceKind::Table => [[3, 8], [1, 1], [1, 1]],
            PieceKind::Bed => [[3, 6], [1, 1], [1, 1]],
            PieceKind::Chest => [[2, 6], [1, 1], [1, 1]],
        }
    }

    pub fn usual(self) -> [u8; 3] {
        match self {
            PieceKind::Wall => [15, 10, 1],
            PieceKind::Room => [16, 10, 16],
            PieceKind::House => [20, 10, 16],
            PieceKind::Tower => [13, 30, 1],
            PieceKind::Stairs => [4, 10, 1],
            PieceKind::Bridge => [7, 3, 24],
            PieceKind::Well => [7, 1, 1],
            PieceKind::Fence => [20, 3, 1],
            PieceKind::Oak => [1, 16, 1],
            PieceKind::Pine => [1, 20, 1],
            PieceKind::Palm => [1, 16, 1],
            PieceKind::Rock => [5, 1, 1],
            PieceKind::Table => [4, 1, 1],
            PieceKind::Bed => [4, 1, 1],
            PieceKind::Chest => [3, 1, 1],
        }
    }

    pub fn materials(self) -> [&'static str; 2] {
        match self {
            PieceKind::Wall | PieceKind::Stairs => ["build:stone-block", "build:plank"],
            PieceKind::Room => ["build:stone-block", "build:plank"],
            PieceKind::House => ["build:plank", "build:tile"],
            PieceKind::Tower => ["build:cobble", "build:plank"],
            PieceKind::Bridge => ["build:stone-block", "build:log"],
            PieceKind::Well => ["build:cobble", "build:thatch"],
            PieceKind::Fence => ["build:plank", "build:log"],
            PieceKind::Oak | PieceKind::Pine | PieceKind::Palm => ["build:log", "build:leaves"],
            PieceKind::Rock => ["world:rock", "build:gravel"],
            PieceKind::Table => ["build:plank", "build:log"],
            PieceKind::Bed => ["build:log", "build:cloth"],
            PieceKind::Chest => ["build:plank", "build:iron"],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub kind: PieceKind,
    pub size: [u8; 3],
    pub main: u8,
    pub trim: u8,
}

#[derive(Default)]
struct Draft(BTreeMap<[i32; 3], u8>);

impl Draft {
    fn set(&mut self, at: [i32; 3], material: u8) {
        if material != 0 {
            self.0.insert(at, material);
        }
    }

    fn open(&mut self, at: [i32; 3]) {
        self.0.remove(&at);
    }

    fn fill(&mut self, x: std::ops::Range<i32>, y: std::ops::Range<i32>, z: std::ops::Range<i32>, material: u8) {
        for x in x {
            for y in y.clone() {
                for z in z.clone() {
                    self.set([x, y, z], material);
                }
            }
        }
    }

    fn clear(&mut self, x: std::ops::Range<i32>, y: std::ops::Range<i32>, z: std::ops::Range<i32>) {
        for x in x {
            for y in y.clone() {
                for z in z.clone() {
                    self.open([x, y, z]);
                }
            }
        }
    }
}

fn scatter(x: i32, y: i32, z: i32) -> u32 {
    let mut n = (x as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add((y as u32).wrapping_mul(0x85eb_ca6b))
        .wrapping_add((z as u32).wrapping_mul(0xc2b2_ae35));
    n ^= n >> 15;
    n = n.wrapping_mul(0x2c1b_3c6d);
    n ^ (n >> 13)
}

impl Piece {
    pub fn fitted(self) -> Self {
        let limits = self.kind.limits();
        let size = [0, 1, 2].map(|k| self.size[k].clamp(limits[k][0], limits[k][1]));
        Self { size, ..self }
    }

    /// A tree grows at the map's actual resolution. Enlarging foot-sized
    /// foliage blocks loses the gaps between branches and the tips of fronds.
    pub fn map_blocks(self, named: &dyn Fn(&str) -> u8, feet: i64) -> Vec<Block> {
        let fitted = self.fitted();
        if let Some(blocks) = fitted.tree(feet.clamp(1, 16) as i32) {
            return settled(&blocks).0;
        }
        super::swelled(fitted.blocks(named).0, feet)
    }

    fn tree(self, scale: i32) -> Option<Vec<Block>> {
        use isometer_core::tree::{self, Crown, Tissue};
        let height = i32::from(self.size[1]) * scale;
        // The shared brush uses byte-sized dimensions. On exceptionally
        // fine maps coarsen its grain, not the tree's physical height.
        let grain = (height + 254) / 255;
        let h = (height + grain / 2) / grain;
        let (kind, leader, reach) = match self.kind {
            PieceKind::Oak => (Crown::Broad, h * 4 / 5, h / 3),
            PieceKind::Pine => (Crown::Pine, h - 1, h / 4),
            PieceKind::Palm => (Crown::Palm, h * 9 / 10, h / 3),
            _ => return None,
        };
        let plan = tree::grow(kind, scatter(0, h, 0), leader as u8, reach as u8, 0);
        let blocks = plan.into_iter().filter_map(|(at, tissue)| {
            let material = if tissue == Tissue::Wood { self.main } else { self.trim };
            (material != 0).then_some((at, material))
        }).collect();
        Some(super::swelled(blocks, i64::from(grain)))
    }

    pub fn blocks(self, named: &dyn Fn(&str) -> u8) -> (Vec<Block>, [u32; 3]) {
        let piece = self.fitted();
        let [w, h, d] = piece.size.map(i32::from);
        let (main, trim) = (piece.main, piece.trim);
        let glass = named("build:glass");
        let water = named("world:water");
        let planks = named("build:plank");
        let mut draft = Draft::default();
        match piece.kind {
            PieceKind::Wall => {
                draft.fill(0..w, 0..h, 0..1, main);
                let door = w / 2 - 1;
                draft.clear(door..door + 3, 0..(h - 2).min(7), 0..1);
                draft.fill(door..door + 3, (h - 2).min(7)..(h - 2).min(7) + 1, 0..1, trim);
                for x in (2..w - 3).step_by(6) {
                    if (x + 2) <= door - 1 || x >= door + 4 {
                        draft.fill(x..x + 2, 3..(h - 1).min(6), 0..1, glass);
                    }
                }
            },
            PieceKind::Room => room(&mut draft, [w, h, d], main, trim, glass),
            PieceKind::House => {
                room(&mut draft, [w, h, d], main, planks, glass);
                let layers = (w + 1) / 2;
                for step in 0..layers {
                    let y = h + step;
                    draft.fill(step..step + 1, y..y + 1, -1..d + 1, trim);
                    draft.fill(w - 1 - step..w - step, y..y + 1, -1..d + 1, trim);
                    for x in step + 1..w - 1 - step {
                        draft.set([x, y, 0], main);
                        draft.set([x, y, d - 1], main);
                    }
                }
            },
            PieceKind::Tower => {
                let inside = |x: i32, z: i32, shrink: i32| {
                    let (dx, dz) = (2 * x + 1 - w, 2 * z + 1 - w);
                    let r = w - 2 * shrink;
                    dx * dx + dz * dz <= r * r
                };
                for x in 0..w {
                    for z in 0..w {
                        if !inside(x, z, 0) {
                            continue;
                        }
                        let shell = !inside(x, z, 1);
                        for y in 0..h {
                            if shell {
                                draft.set([x, y, z], main);
                            } else if y == 0 || y % 10 == 9 {
                                draft.set([x, y, z], trim);
                            }
                        }
                        if shell && (x + z) % 3 != 0 {
                            draft.set([x, h, z], main);
                        }
                    }
                }
                let middle = w / 2;
                draft.clear(middle - 1..middle + 2, 1..7.min(h), 0..3);
                for floor in (10..h - 2).step_by(10) {
                    draft.clear(middle - 1..middle + 1, floor - 1..floor, 2..4);
                    for y in [floor + 3, floor + 4] {
                        draft.set([middle, y, w - 1], glass);
                        draft.set([0, y, middle], glass);
                        draft.set([w - 1, y, middle], glass);
                    }
                }
                for y in 1..h - 1 {
                    let turn = [[middle - 1, 2], [middle, 2], [middle, 3], [middle - 1, 3]];
                    let [x, z] = turn[(y % 4) as usize];
                    draft.set([x, y, z], planks);
                }
            },
            PieceKind::Stairs => {
                for step in 0..h {
                    draft.fill(0..w, 0..step + 1, step..step + 1, main);
                }
            },
            PieceKind::Bridge => {
                let length = d;
                let rise = |z: i32| {
                    let from_end = z.min(length - 1 - z);
                    let half = (length / 2).max(1);
                    h - h * (half - from_end).max(0) * (half - from_end).max(0) / (half * half)
                };
                for z in 0..length {
                    let deck = rise(z);
                    draft.fill(0..w, (deck - 1).max(0)..deck + 1, z..z + 1, main);
                    for x in [0, w - 1] {
                        draft.set([x, deck + 2, z], trim);
                        if z % 4 == 0 || z == length - 1 {
                            draft.fill(x..x + 1, deck + 1..deck + 3, z..z + 1, trim);
                        }
                    }
                }
                for z in [0, length - 1] {
                    draft.fill(0..w, 0..rise(z) + 1, z..z + 1, main);
                }
            },
            PieceKind::Well => {
                draft.fill(0..w, 0..3, 0..w, main);
                draft.clear(1..w - 1, 1..3, 1..w - 1);
                draft.fill(1..w - 1, 1..2, 1..w - 1, water);
                let middle = w / 2;
                for x in [0, w - 1] {
                    draft.fill(x..x + 1, 3..8, middle..middle + 1, named("build:log"));
                }
                for step in 0..2 {
                    draft.fill(0..w, 8 + step..9 + step, step + 1..w - 1 - step, trim);
                }
            },
            PieceKind::Fence => {
                for x in 0..w {
                    if x % 4 == 0 || x == w - 1 {
                        draft.fill(x..x + 1, 0..h, 0..1, trim);
                    } else {
                        draft.set([x, h - 1, 0], main);
                        if h > 3 {
                            draft.set([x, h / 2, 0], main);
                        }
                    }
                }
            },
            PieceKind::Oak | PieceKind::Pine | PieceKind::Palm => {
                return settled(&piece.tree(1).unwrap());
            },
            PieceKind::Rock => {
                let r = w;
                for x in 0..r * 2 {
                    for y in 0..r {
                        for z in 0..r * 2 {
                            let (dx, dz, dy) = (2 * x + 1 - 2 * r, 2 * z + 1 - 2 * r, 2 * y);
                            let away = dx * dx + dz * dz + dy * dy * 3;
                            let limit = 4 * r * r;
                            let rough = (scatter(x / 2, y / 2, z / 2) % (r as u32 * 2 + 1)) as i32 * r;
                            if away <= limit - rough / 2 || y == 0 && away <= limit {
                                let speck = scatter(x, y, z) % 7 == 0;
                                draft.set([x, y, z], if speck { trim } else { main });
                            }
                        }
                    }
                }
            },
            PieceKind::Table => {
                draft.fill(2..2 + w, 2..3, 2..5, main);
                for x in [2, w + 1] {
                    for z in [2, 4] {
                        draft.fill(x..x + 1, 0..2, z..z + 1, trim);
                    }
                }
                for x in (2..w + 1).step_by(3) {
                    for (z, back) in [(0, 0), (6, 6)] {
                        draft.fill(x..x + 2, 1..2, z..z + 1, main);
                        draft.fill(x..x + 2, 0..1, z..z + 1, trim);
                        draft.fill(x..x + 2, 2..4, back..back + 1, main);
                    }
                }
            },
            PieceKind::Bed => {
                draft.fill(0..w, 1..2, 0..7, main);
                for x in [0, w - 1] {
                    for z in [0, 6] {
                        draft.set([x, 0, z], main);
                    }
                }
                draft.fill(0..w, 2..3, 0..7, trim);
                draft.fill(0..w, 2..3, 5..7, named("build:snow"));
                draft.fill(0..w, 1..5, 7..8, main);
                draft.set([0, 0, 7], main);
                draft.set([w - 1, 0, 7], main);
            },
            PieceKind::Chest => {
                draft.fill(0..w, 0..2, 0..2, main);
                draft.fill(0..w, 2..3, 0..2, main);
                for x in [0, w - 1] {
                    draft.fill(x..x + 1, 0..3, 0..2, trim);
                }
                draft.set([w / 2, 1, 0], named("build:gold"));
            },
        }
        let blocks: Vec<Block> = draft.0.into_iter().collect();
        settled(&blocks)
    }
}

fn room(draft: &mut Draft, [w, h, d]: [i32; 3], main: u8, floor: u8, glass: u8) {
    draft.fill(0..w, 0..h, 0..d, main);
    draft.clear(1..w - 1, 0..h, 1..d - 1);
    draft.fill(1..w - 1, 0..1, 1..d - 1, floor);
    let door = w / 2 - 1;
    draft.clear(door..door + 3, 1..h.min(8), 0..1);
    let top = (h - 1).min(6);
    for x in [2, w - 4] {
        if x + 2 <= door || x >= door + 3 {
            draft.fill(x..x + 2, 3..top, 0..1, glass);
        }
        draft.fill(x..x + 2, 3..top, d - 1..d, glass);
    }
    let middle = d / 2 - 1;
    draft.fill(0..1, 3..top, middle..middle + 2, glass);
    draft.fill(w - 1..w, 3..top, middle..middle + 2, glass);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(key: &str) -> u8 {
        match key {
            "world:water" => 1,
            "build:glass" => 20,
            "build:plank" => 21,
            _ => 22,
        }
    }

    #[test]
    fn a_tree_uses_the_maps_grain_not_foot_cubes() {
        for kind in [PieceKind::Oak, PieceKind::Pine, PieceKind::Palm] {
            let piece = Piece { kind, size: kind.usual(), main: 4, trim: 5 };
            let blocks = piece.map_blocks(&named, 3);
            assert_ne!(blocks, super::super::swelled(piece.blocks(&named).0, 3));
            for material in [4, 5] {
                assert!(blocks.iter().any(|(_, m)| *m == material));
            }
            assert!(blocks.iter().any(|(p, m)| p[1] == 0 && *m == 4));
        }
    }

    #[test]
    fn every_piece_at_every_limit_fits_one_object_and_stands_on_the_ground() {
        for kind in PieceKind::ALL {
            let limits = kind.limits();
            for size in [0, 1].map(|end| [0, 1, 2].map(|k| limits[k][end])).into_iter().chain([kind.usual()]) {
                let piece = Piece { kind, size, main: 4, trim: 5 };
                let (blocks, span) = piece.blocks(&named);
                assert!(!blocks.is_empty(), "{kind:?} {size:?}");
                assert!(span.iter().all(|v| (1..=64).contains(v)), "{kind:?} {size:?} {span:?}");
                assert!(blocks.iter().any(|b| b.0[1] == 0), "{kind:?} {size:?}");
                assert_eq!(piece.blocks(&named), (blocks, span));
            }
        }
    }

    #[test]
    fn a_wall_has_a_doorway_and_windows_and_a_size_past_its_limit_is_held() {
        let wall = Piece { kind: PieceKind::Wall, size: [200, 10, 9], main: 4, trim: 5 };
        assert_eq!(wall.fitted().size, [60, 10, 1]);
        let (blocks, span) = Piece { size: [15, 10, 1], ..wall }.blocks(&named);
        assert_eq!(span, [15, 10, 1]);
        assert!(!blocks.iter().any(|(at, _)| *at == [7, 0, 0]), "the doorway is open");
        assert!(blocks.iter().any(|(_, m)| *m == 20), "there are windows");
    }
}
