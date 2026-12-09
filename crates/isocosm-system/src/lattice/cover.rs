//! Cover and line of effect, drawn the way each edition draws its lines
//! through the occupancy view with `isometer-space`'s exact segment walk
//! (World 6: the render side's occlusion volume is never read for rules).
//!
//! Points are in half cells: a body's space is its squares by its size's
//! band of height, and its corners and centre fall on half-cell points.

use super::{BoardView, Cell, Edition, Size, body_box};
use isocosm_core::lattice::{Lattice, Spot};
use isometer_space::places::segment;

/// A body on the board: the spot its space's low corner square stands at,
/// and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodySpace {
    pub spot: Spot,
    pub size: Size,
}

/// 5e cover (SRD, Combat): the degree an obstacle gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cover5e {
    None,
    Half,
    ThreeQuarters,
    /// Can't be targeted directly.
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

    /// The bonus to AC and Dexterity saving throws.
    pub fn bonus(self) -> i64 {
        match self {
            Cover5e::None | Cover5e::Total => 0,
            Cover5e::Half => 2,
            Cover5e::ThreeQuarters => 5,
        }
    }
}

/// PF2e cover (Player Core): lesser, standard and greater; `Total` when no
/// line of effect remains.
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

    /// The circumstance bonus to AC (standard and greater also to Reflex
    /// against areas and to Stealth).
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
    let rule = edition.rule(body.size, lattice.cells_per_square);
    body_box(lattice, &rule, body.spot, body.size)
}

/// A box's eight corners in half cells.
fn corners(b: Box3) -> [[i64; 3]; 8] {
    std::array::from_fn(|i| [0, 1, 2].map(|k| 2 * b[(i >> k) & 1][k]))
}

fn centre(b: Box3) -> [i64; 3] {
    [0, 1, 2].map(|k| b[0][k] + b[1][k])
}

/// Cell centres of a box in half cells: every cell along an axis of up to
/// four, else four spread from end to end, so a large body's line of
/// effect costs at most 64 points a side.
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

/// Lines through the view between bodies, with what may stop them.
struct Lines<'a, V: BoardView> {
    view: &'a V,
    others: Vec<(Box3, Size)>,
    /// Terrain the attacker stands right behind (within a cell of its
    /// space) shields nobody from it: PF2e's archer at an arrow slit.
    at_hand: Option<Box3>,
}

impl<V: BoardView> Lines<'_, V> {
    fn terrain(&self, cells: &[[i64; 3]]) -> bool {
        cells.iter().all(|c| self.view.cell(*c) == Cell::Solid)
            && !self
                .at_hand
                .is_some_and(|h| cells.iter().all(|c| inside(&h, c)))
    }

    /// Whether terrain stops the line `a`..`b`.
    fn by_terrain(&self, a: [i64; 3], b: [i64; 3]) -> bool {
        !segment(a, b, 2, |cells| self.terrain(cells))
    }

    /// The largest body the line `a`..`b` passes through, if any.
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

    /// Line of effect: some clear line between a cell of one space and a
    /// cell of the other.
    fn reach(&self, from: Box3, to: Box3) -> bool {
        cell_centres(from).any(|a| cell_centres(to).any(|b| !self.by_terrain(a, b)))
    }
}

/// The cover `target` has against `attacker`, as `edition`'s grade
/// ([`Cover5e::grade`], [`CoverPf2e::grade`]), with `others` the bodies
/// that may stand between.
///
/// 5e draws from a corner of the attacker's space, the attacker choosing
/// the corner, to the eight corners of the target's: none blocked is no
/// cover, up to half of them half cover, more than half three-quarters
/// while a line of effect remains, else total; bodies alone give no more
/// than half. PF2e draws one line from centre to centre: terrain on it is
/// standard cover, a body lesser (standard when that body is two or more
/// sizes larger than both); a target whose every corner is hidden from the
/// attacker's centre while a line of effect remains has greater cover, and
/// none remaining is total.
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
        Edition::Srd5e => {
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
        Edition::Pf2e => {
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
    /// [`cover`], kept in the target spot's memo by the attacker's spot
    /// until the view changes or a body moves ([`super::Readings::clear_cover`]).
    /// A target standing on no spot of the readings is read without a memo.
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
