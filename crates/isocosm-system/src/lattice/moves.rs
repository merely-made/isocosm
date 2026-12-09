//! Moves planned at one revision and walked at another (brief §11.1, stale
//! moves): the remaining path is re-read, movement already spent stays
//! spent, and a path a change blocks stops at the last reachable spot.

use super::{Edition, Fall, Readings, Size, Step, fall, step};
use isocosm_core::lattice::{OccupancyRevision, Spot, Square, Terrain};

/// A move as it was planned: the start, one spot a step, and the view's
/// revision it was read at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedMove {
    pub from: Spot,
    pub path: Vec<Spot>,
    pub revision: OccupancyRevision,
}

/// Why a walk stopped short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The next square holds no spot a step reaches from here.
    Unreachable { square: Square },
    /// The next spot is blocked.
    Blocked { square: Square },
    /// The next spot's headroom is under the body's band.
    Low { square: Square },
    /// The body's own floor was gone: it fell and landed.
    Fell { fall: Fall },
}

/// Where a walk ended: the spot, the steps of the path taken in all
/// (counting those spent before), and why it stopped, if it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walked {
    pub at: Spot,
    pub steps: usize,
    pub stop: Option<Stop>,
}

/// Where a body standing at `at` lands when its floor is gone: the highest
/// spot below it in the same square, and the fall. `None` while the floor
/// stands, or when nothing lies below.
pub fn drop(readings: &Readings, edition: Edition, at: Spot) -> Option<(Spot, Fall)> {
    let reading = readings.squares.get(&at.square)?;
    if reading.spot(at.floor).is_some() {
        return None;
    }
    let below = reading.below(at.floor)?;
    let landed = Spot {
        square: at.square,
        floor: below.floor,
    };
    Some((
        landed,
        fall(
            edition,
            (at.floor - below.floor) as u64,
            readings.lattice.cells_per_square,
        ),
    ))
}

/// The squares a body of `size` covers with its low corner at `anchor`.
fn space(anchor: Square, size: Size) -> impl Iterator<Item = Square> {
    let n = size.squares() as i32;
    (0..n).flat_map(move |dc| {
        (0..n).map(move |dr| Square {
            col: anchor.col + dc,
            row: anchor.row + dr,
        })
    })
}

/// Walks the rest of `planned` over `readings` (read for the body's size)
/// with `spent` steps already taken. A step goes to the spot of each square
/// of the body's space a walk reaches from the current floor (the one
/// nearest the planned floor, the lower on a tie), standing on the highest;
/// a planned walk stays a walk, so a step that now needs a climb or a fall
/// ends it. A body whose floor is gone falls first and goes no further.
pub fn walk(
    readings: &Readings,
    edition: Edition,
    size: Size,
    planned: &PlannedMove,
    spent: usize,
) -> Walked {
    let spent = spent.min(planned.path.len());
    let mut at = if spent == 0 {
        planned.from
    } else {
        planned.path[spent - 1]
    };
    if let Some((landed, fall)) = drop(readings, edition, at) {
        return Walked {
            at: landed,
            steps: spent,
            stop: Some(Stop::Fell { fall }),
        };
    }
    let rule = readings.rule;
    let cps = readings.lattice.cells_per_square;
    for (i, next) in planned.path.iter().enumerate().skip(spent) {
        let mut floor = None::<i64>;
        for square in space(next.square, size) {
            let Some(reading) = readings.squares.get(&square) else {
                return Walked {
                    at,
                    steps: i,
                    stop: Some(Stop::Unreachable { square }),
                };
            };
            let chosen = reading
                .spots
                .iter()
                .filter(|s| step(edition, &rule, cps, at.floor, s.floor, false) == Step::Walk)
                .min_by_key(|s| ((s.floor - next.floor).abs(), s.floor));
            let Some(s) = chosen else {
                return Walked {
                    at,
                    steps: i,
                    stop: Some(Stop::Unreachable { square }),
                };
            };
            if s.terrain == Terrain::Blocked {
                return Walked {
                    at,
                    steps: i,
                    stop: Some(Stop::Blocked { square }),
                };
            }
            if s.headroom < rule.band {
                return Walked {
                    at,
                    steps: i,
                    stop: Some(Stop::Low { square }),
                };
            }
            floor = Some(floor.map_or(s.floor, |f| f.max(s.floor)));
        }
        at = Spot {
            square: next.square,
            floor: floor.unwrap_or(next.floor),
        };
    }
    Walked {
        at,
        steps: planned.path.len(),
        stop: None,
    }
}
