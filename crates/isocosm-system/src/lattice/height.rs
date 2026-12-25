use super::{Edition, ReadingRule};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Walk,
    Climb { extra_feet: u64 },
    Refused,
}

fn feet(edition: Edition, cells: u64, cells_per_square: u32) -> u64 {
    cells * u64::from(edition.feet_per_square()) / u64::from(cells_per_square.max(1))
}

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
        Edition::Dnd5 | Edition::Ars5 => Step::Climb {
            extra_feet: if climb_speed {
                0
            } else {
                feet(edition, rise as u64, cells_per_square)
            },
        },
        Edition::Pathfinder2 if climb_speed => Step::Climb { extra_feet: 0 },
        Edition::Pathfinder2 => Step::Refused,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    None,
    Dice {
        count: u32,
        sides: u32,
    },
    Flat(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    pub feet: u64,
    pub damage: Damage,
}

pub fn fall(edition: Edition, cells: u64, cells_per_square: u32) -> Fall {
    let feet = feet(edition, cells, cells_per_square);
    let damage = match edition {
        Edition::Dnd5 | Edition::Ars5 => match (feet / 10).min(20) as u32 {
            0 => Damage::None,
            count => Damage::Dice { count, sides: 6 },
        },
        Edition::Pathfinder2 if feet > 5 => Damage::Flat(feet / 2),
        Edition::Pathfinder2 => Damage::None,
    };
    Fall { feet, damage }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jumper {
    pub strength_score: i64,
    pub strength_modifier: i64,
    pub speed_feet: u64,
    pub running: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jump {
    pub across_feet: u64,
    pub up_feet: u64,
}

pub fn jump(edition: Edition, j: Jumper) -> Jump {
    match edition {
        Edition::Dnd5 | Edition::Ars5 => {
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
        Edition::Pathfinder2 => Jump {
            across_feet: match j.speed_feet {
                30.. => 15,
                15.. => 10,
                _ => 0,
            },
            up_feet: 3,
        },
    }
}
