//! Local, y-up wood and foliage masks. Integer strokes keep the editor preview,
//! the terrain brush and replay independent of the camera and host math library.
use std::collections::BTreeMap;

pub type Point = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crown {
    Broad,
    Weeping,
    Pine,
    Palm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tissue {
    Wood,
    Leaf,
}

use Tissue::*;

struct Tree {
    tape: u32,
    cells: BTreeMap<Point, Tissue>,
}

const WIND: [[i32; 2]; 16] = [
    [16, 0],
    [15, 6],
    [11, 11],
    [6, 15],
    [0, 16],
    [-6, 15],
    [-11, 11],
    [-15, 6],
    [-16, 0],
    [-15, -6],
    [-11, -11],
    [-6, -15],
    [0, -16],
    [6, -15],
    [11, -11],
    [15, -6],
];

fn offset([x, y, z]: Point, dir: i32, reach: i32, rise: i32) -> Point {
    let [a, b] = WIND[dir.rem_euclid(16) as usize];
    [x + a * reach / 16, y + rise, z + b * reach / 16]
}

impl Tree {
    fn draw(&mut self, n: i32) -> i32 {
        self.tape = self.tape.wrapping_mul(1664525).wrapping_add(1013904223);
        ((u64::from(self.tape) * n as u64) >> 32) as i32
    }

    fn put(&mut self, p: Point, tissue: Tissue) {
        if tissue == Wood {
            self.cells.insert(p, Wood);
        } else {
            self.cells.entry(p).or_insert(Leaf);
        }
    }

    // Join steps one axis at a time. Even a one-cell twig has face contact.
    fn line(&mut self, mut p: Point, q: Point, r: i32, end: i32, tissue: Tissue) {
        let d = [0, 1, 2].map(|k| q[k] - p[k]);
        let steps = d.map(i32::abs).into_iter().max().unwrap().max(1);
        let start = p;
        for i in 0..=steps {
            for k in [1, 0, 2] {
                let next = start[k] + i * d[k] / steps;
                if p[k] != next {
                    p[k] = next;
                    self.put(p, tissue);
                }
            }
            let rad = r + (end - r) * i / steps;
            for x in -rad..=rad {
                for z in -rad..=rad {
                    if x * x + z * z <= rad * rad + rad / 2 {
                        self.put([p[0] + x, p[1], p[2] + z], tissue);
                    }
                }
            }
        }
    }

    fn spray(&mut self, [x, y, z]: Point, r: i32, fall: i32) {
        for a in -r..=r {
            for b in -r..=r {
                let d = a * a + b * b;
                if d > r * r {
                    continue;
                }
                let half = (r * r - d).isqrt() * 2 / 3;
                let top = y + half + self.draw(3);
                let mut bottom = y - half;
                if fall > 0 && d * 3 >= r * r && self.draw(5) == 0 {
                    bottom -= 1 + self.draw(fall);
                }
                for h in bottom.max(1)..=top {
                    self.put([x + a, h, z + b], Leaf);
                }
            }
        }
    }

    fn fork(&mut self, h: i32, r: i32, root: i32, weeping: bool) {
        let turn = self.draw(16);
        let girth = (r / 6).max(1);
        let knee = offset([0; 3], turn, girth, h / 4);
        let fork = offset(knee, turn + 6, girth + 1, h / 8);
        self.line([0, -root, 0], [0; 3], girth, girth, Wood);
        self.line([0; 3], knee, girth + 1, girth, Wood);
        self.line(knee, fork, girth, girth, Wood);
        for j in 0..5 {
            let toe = offset([0; 3], turn + 3 * j, girth * 2 + 1, 0);
            self.line(knee, toe, girth / 2, 0, Wood);
        }
        let fall = if weeping { h * 3 / 5 } else { r / 4 };
        let count = 5 + self.draw(3);
        // Uneven leader, then radial scaffold limbs at different heights.
        for j in 0..=count {
            let dir = turn + j * 16 / count + self.draw(2);
            let reach = if j == 0 {
                1
            } else {
                r / 2 + self.draw((r / 3).max(1))
            };
            let rise = if j == 0 {
                h
            } else {
                h - h / 12 - self.draw((h / 4).max(1))
            };
            let elbow = offset(fork, dir + 1, reach * 2 / 3, (rise - fork[1]) / 3);
            let tip = offset([0; 3], dir, reach, rise);
            self.line(fork, elbow, girth / 2, girth / 2, Wood);
            self.line(elbow, tip, girth / 2, 0, Wood);
            self.spray(tip, (r / 3).max(2), fall / 2);
            for side in [-1, 1] {
                let bud = offset(tip, dir + side * 3, r / 3, self.draw(5) - 2);
                self.line(tip, bud, 0, 0, Wood);
                self.spray(bud, (r / 4).max(1), fall);
            }
        }
    }

    fn spire(&mut self, h: i32, r: i32, palm: bool) {
        let turn = self.draw(16);
        let mut last = [0; 3];
        for y in 1..h {
            let at = offset([0; 3], turn, if palm { y * y / (h * 5) } else { 0 }, y);
            self.line(last, at, r / 9, r / 9, Wood);
            last = at;
            if !palm && y > h / 5 && y % ((h / 9).max(2)) == 0 {
                for j in 0..7 {
                    let reach = (h - y) * r / h + 1 + self.draw(3);
                    let end = offset(at, turn + y + j * 7, reach, -reach / 3);
                    self.line(at, end, reach / 3, 0, Leaf);
                }
            }
        }
        if palm {
            for j in 0..12 {
                let dir = turn + j * 7;
                let lift = self.draw((r / 3).max(1));
                let arch = offset(last, dir, r / 2, lift);
                let tip = offset(last, dir, r - self.draw(r / 3), lift - r / 2);
                self.line(last, arch, 0, r / 6, Leaf);
                self.line(arch, tip, r / 6, 0, Leaf);
            }
        }
        self.line(last, offset(last, turn, 0, 1), 1, 0, Leaf);
    }
}

/// Height to the leader, lateral reach, depth to firm ground (all in cells).
pub fn grow(kind: Crown, seed: u32, height: u8, reach: u8, root: u8) -> BTreeMap<Point, Tissue> {
    let mut t = Tree {
        tape: seed,
        cells: BTreeMap::new(),
    };
    let (h, r) = (i32::from(height.max(6)), i32::from(reach.max(3)));
    match kind {
        Crown::Broad | Crown::Weeping => t.fork(h, r, i32::from(root), kind == Crown::Weeping),
        Crown::Pine | Crown::Palm => t.spire(h, r, kind == Crown::Palm),
    }
    t.cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoots_grow_from_the_root_and_leave_gaps() {
        for kind in [Crown::Broad, Crown::Weeping, Crown::Palm, Crown::Pine] {
            for seed in 0..8 {
                let mut tree = grow(kind, seed, 28, 14, 0);
                assert_eq!(tree.get(&[0; 3]), Some(&Wood));
                assert!(tree.values().any(|t| *t == Leaf));
                let mut frontier = vec![[0; 3]];
                while let Some(p) = frontier.pop() {
                    if tree.remove(&p).is_none() { continue; }
                    for k in 0..3 {
                        for step in [-1, 1] {
                            let mut near = p;
                            near[k] += step;
                            frontier.push(near);
                        }
                    }
                }
                assert!(tree.is_empty(), "detached tissue on {kind:?} seed {seed}");
            }
        }
        let stand = |seed| grow(Crown::Weeping, seed, 28, 14, 6);
        let willow = stand(17);
        assert_eq!(willow, stand(17));
        assert_ne!(willow, stand(18));
        let lower = |tree: &BTreeMap<Point,Tissue>| tree.iter()
            .filter(|(p,t)| p[1] < 14 && **t == Leaf).count();
        assert!(lower(&willow) > lower(&grow(Crown::Broad, 17, 28, 14, 6)));
        assert!(!willow.contains_key(&[13, 12, 13]));
    }
}
