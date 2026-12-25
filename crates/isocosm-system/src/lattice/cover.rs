use super::{BoardView, Cell, Edition, Size, body_box};
use isocosm_core::lattice::{Lattice, Spot};
use isometer_space::places::segment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodySpace {
    pub spot: Spot,
    pub size: Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cover5e {
    None,
    Half,
    ThreeQuarters,
    Total,
}

impl Cover5e {
    pub fn grade(self) -> u8 {
        self as u8
    }

    pub fn of(grade: u8) -> Self {
        match grade {
            0 => Cover5e::None,
            1 => Cover5e::Half,
            2 => Cover5e::ThreeQuarters,
            _ => Cover5e::Total,
        }
    }

    pub fn bonus(self) -> i64 {
        match self {
            Cover5e::None | Cover5e::Total => 0,
            Cover5e::Half => 2,
            Cover5e::ThreeQuarters => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CoverPf2e {
    None,
    Lesser,
    Standard,
    Greater,
    Total,
}

impl CoverPf2e {
    pub fn grade(self) -> u8 {
        self as u8
    }

    pub fn of(grade: u8) -> Self {
        match grade {
            0 => CoverPf2e::None,
            1 => CoverPf2e::Lesser,
            2 => CoverPf2e::Standard,
            3 => CoverPf2e::Greater,
            _ => CoverPf2e::Total,
        }
    }

    pub fn bonus(self) -> i64 {
        match self {
            CoverPf2e::None | CoverPf2e::Total => 0,
            CoverPf2e::Lesser => 1,
            CoverPf2e::Standard => 2,
            CoverPf2e::Greater => 4,
        }
    }
}

type Box3 = [[i64; 3]; 2];

fn space(edition: Edition, lattice: &Lattice, body: BodySpace) -> Box3 {
    let band = edition.band(body.size, lattice.cells_per_square);
    body_box(lattice, band, body.spot, body.size)
}

fn corners(b: Box3) -> [[i64; 3]; 8] {
    std::array::from_fn(|i| [0, 1, 2].map(|k| 2 * b[(i >> k) & 1][k]))
}

fn centre(b: Box3) -> [i64; 3] {
    [0, 1, 2].map(|k| b[0][k] + b[1][k])
}

fn cell_centres(b: Box3) -> impl Iterator<Item = [i64; 3]> {
    let along = move |k: usize| -> Vec<i64> {
        let n = b[1][k] - b[0][k];
        if n <= 4 {
            (b[0][k]..b[1][k]).map(|v| 2 * v + 1).collect()
        } else {
            (0..4)
                .map(|i| 2 * (b[0][k] + i * (n - 1) / 3) + 1)
                .collect()
        }
    };
    let (xs, ys, zs) = (along(0), along(1), along(2));
    xs.into_iter().flat_map(move |x| {
        let zs = zs.clone();
        ys.clone()
            .into_iter()
            .flat_map(move |y| zs.clone().into_iter().map(move |z| [x, y, z]))
    })
}

fn inside(b: &Box3, c: &[i64; 3]) -> bool {
    (0..3).all(|k| b[0][k] <= c[k] && c[k] < b[1][k])
}

struct Lines<'a, V: BoardView> {
    view: &'a V,
    others: Vec<(Box3, Size)>,
    at_hand: Option<Box3>,
}

impl<V: BoardView> Lines<'_, V> {
    fn terrain(&self, cells: &[[i64; 3]]) -> bool {
        cells.iter().all(|c| self.view.cell(*c) == Cell::Solid)
            && !self
                .at_hand
                .is_some_and(|h| cells.iter().all(|c| inside(&h, c)))
    }

    fn by_terrain(&self, a: [i64; 3], b: [i64; 3]) -> bool {
        !segment(a, b, 2, |cells| self.terrain(cells))
    }

    fn by_body(&self, a: [i64; 3], b: [i64; 3]) -> Option<Size> {
        let mut largest = None;
        segment(a, b, 2, |cells| {
            for (bx, size) in &self.others {
                if cells.iter().all(|c| inside(bx, c)) && largest.is_none_or(|l| *size > l) {
                    largest = Some(*size);
                }
            }
            false
        });
        largest
    }

    fn reach(&self, from: Box3, to: Box3) -> bool {
        cell_centres(from).any(|a| cell_centres(to).any(|b| !self.by_terrain(a, b)))
    }
}

pub fn cover(
    edition: Edition,
    view: &impl BoardView,
    lattice: &Lattice,
    attacker: BodySpace,
    target: BodySpace,
    others: &[BodySpace],
) -> u8 {
    let a = space(edition, lattice, attacker);
    let t = space(edition, lattice, target);
    let others: Vec<(Box3, Size)> = others
        .iter()
        .map(|o| (space(edition, lattice, *o), o.size))
        .collect();
    match edition {
        Edition::Dnd5 | Edition::Ars5 => {
            let lines = Lines {
                view,
                others,
                at_hand: None,
            };
            let mut reach = None;
            let mut best = Cover5e::Total;
            for from in corners(a) {
                let (mut terrain, mut any) = (0, 0);
                for to in corners(t) {
                    let blocked = lines.by_terrain(from, to);
                    terrain += usize::from(blocked);
                    any += usize::from(blocked || lines.by_body(from, to).is_some());
                }
                let grade = if any == 0 {
                    Cover5e::None
                } else if terrain > 4 {
                    if *reach.get_or_insert_with(|| lines.reach(a, t)) {
                        Cover5e::ThreeQuarters
                    } else {
                        Cover5e::Total
                    }
                } else {
                    Cover5e::Half
                };
                best = best.min(grade);
            }
            best.grade()
        },
        Edition::Pathfinder2 => {
            let hand = [
                [a[0][0] - 1, a[0][1], a[0][2] - 1],
                [a[1][0] + 1, a[1][1], a[1][2] + 1],
            ];
            let lines = Lines {
                view,
                others,
                at_hand: Some(hand),
            };
            let from = centre(a);
            let hidden = corners(t).iter().all(|to| lines.by_terrain(from, *to));
            let grade = if hidden {
                if lines.reach(a, t) {
                    CoverPf2e::Greater
                } else {
                    CoverPf2e::Total
                }
            } else if lines.by_terrain(from, centre(t)) {
                CoverPf2e::Standard
            } else {
                match lines.by_body(from, centre(t)) {
                    Some(size) if size as u8 >= attacker.size.max(target.size) as u8 + 2 => {
                        CoverPf2e::Standard
                    },
                    Some(_) => CoverPf2e::Lesser,
                    None => CoverPf2e::None,
                }
            };
            grade.grade()
        },
    }
}

impl super::Readings {
    pub fn cover(
        &mut self,
        edition: Edition,
        view: &impl BoardView,
        attacker: BodySpace,
        target: BodySpace,
        others: &[BodySpace],
    ) -> u8 {
        let memo = self
            .squares
            .get(&target.spot.square)
            .and_then(|r| r.spot(target.spot.floor))
            .and_then(|s| s.cover_from.get(attacker.spot));
        if let Some(grade) = memo {
            return grade;
        }
        let grade = cover(edition, view, &self.lattice, attacker, target, others);
        if let Some(spot) = self
            .squares
            .get_mut(&target.spot.square)
            .and_then(|r| r.spots.iter_mut().find(|s| s.floor == target.spot.floor))
        {
            spot.cover_from.put(attacker.spot, grade);
        }
        grade
    }
}
