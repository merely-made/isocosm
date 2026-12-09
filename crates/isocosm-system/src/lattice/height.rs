//! Height in each edition's terms: stepping and climbing between spots,
//! falling when a floor is gone or a body steps off, and how far a body
//! jumps.

use super::{Edition, ReadingRule};

/// What a step between two adjacent spots asks of a walker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Within the rule's step: a walk.
    Walk,
    /// A climb up, costing this many extra feet of movement (5e: one foot
    /// more for each foot climbed, none with a climbing speed).
    Climb { extra_feet: u64 },
    /// Not within a walk or a stride: PF2e's Stride climbs nothing (Climb
    /// is its own action), and a step down past the rule's step is a fall.
    Refused,
}

/// Feet a span of base cells measures.
fn feet(edition: Edition, cells: u64, cells_per_square: u32) -> u64 {
    cells * u64::from(edition.feet_per_square()) / u64::from(cells_per_square.max(1))
}

/// The step from a floor at `from` to one at `to` (base cells) under
/// `rule`, for a walker with or without a climbing speed.
pub fn step(
    edition: Edition,
    rule: &ReadingRule,
    cells_per_square: u32,
    from: i64,
    to: i64,
    climb_speed: bool,
) -> Step {
    let rise = to - from;
    if rise.unsigned_abs() <= u64::from(rule.step) {
        return Step::Walk;
    }
    if rise < 0 {
        return Step::Refused;
    }
    match edition {
        Edition::Srd5e => Step::Climb {
            extra_feet: if climb_speed {
                0
            } else {
                feet(edition, rise as u64, cells_per_square)
            },
        },
        Edition::Pf2e if climb_speed => Step::Climb { extra_feet: 0 },
        Edition::Pf2e => Step::Refused,
    }
}

/// Falling damage, as each edition states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    None,
    /// Bludgeoning dice: `count` d`sides`.
    Dice {
        count: u32,
        sides: u32,
    },
    /// A fixed amount of bludgeoning damage.
    Flat(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    pub feet: u64,
    pub damage: Damage,
}

/// A fall of `cells` base cells: 5e's 1d6 bludgeoning per 10 feet, at most
/// 20d6; PF2e's half the distance fallen, past 5 feet.
pub fn fall(edition: Edition, cells: u64, cells_per_square: u32) -> Fall {
    let feet = feet(edition, cells, cells_per_square);
    let damage = match edition {
        Edition::Srd5e => match (feet / 10).min(20) as u32 {
            0 => Damage::None,
            count => Damage::Dice { count, sides: 6 },
        },
        Edition::Pf2e if feet > 5 => Damage::Flat(feet / 2),
        Edition::Pf2e => Damage::None,
    };
    Fall { feet, damage }
}

/// What a jumper brings to a jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jumper {
    pub strength_score: i64,
    pub strength_modifier: i64,
    /// Land speed in feet.
    pub speed_feet: u64,
    /// 5e: moved at least 10 feet on foot right before the jump.
    pub running: bool,
}

/// How far a jump carries, in feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jump {
    pub across_feet: u64,
    pub up_feet: u64,
}

/// A jump's reach without a check: 5e's long jump of the Strength score
/// and high jump of 3 plus the Strength modifier, each halved from a
/// standing start; PF2e's Leap, 10 feet across with a Speed of 15 or more
/// and 15 with 30 or more, or 3 feet up.
pub fn jump(edition: Edition, j: Jumper) -> Jump {
    match edition {
        Edition::Srd5e => {
            let across = j.strength_score.max(0) as u64;
            let up = (3 + j.strength_modifier).max(0) as u64;
            if j.running {
                Jump {
                    across_feet: across,
                    up_feet: up,
                }
            } else {
                Jump {
                    across_feet: across / 2,
                    up_feet: up / 2,
                }
            }
        },
        Edition::Pf2e => Jump {
            across_feet: match j.speed_feet {
                30.. => 15,
                15.. => 10,
                _ => 0,
            },
            up_feet: 3,
        },
    }
}
