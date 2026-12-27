use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Board {
    Open,
    Food,
    Light,
    Front,
    Passage,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Standards {
    pub version: u16,
    pub ticks: u16,
    pub run: u16,
    pub share: u16,
    pub range: i16,
}

impl Default for Standards {
    fn default() -> Self {
        Self {
            version: VERSION,
            ticks: 64,
            run: 12,
            share: 75,
            range: 32,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Habit {
    Repeat { length: u16 },
    Branch { every: u16, depth: u16 },
    Accrete,
    Radiate,
    Symmetry,
    Differentiate,
    Switch(Input),
    Partner,
    Fuse,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub board: Board,
    pub positions: Vec<[i16; 2]>,
    pub longest: u16,
    pub holds: u16,
    pub turns: u16,
    pub beside: u16,
    pub slopes: u16,
    pub close: u16,
    pub kin: u16,
    pub directions: [u16; 4],
    pub forks: Vec<u16>,
}

const STEPS: [[i8; 3]; 4] = [[1, 0, 0], [0, 1, 0], [-1, 0, 0], [0, -1, 0]];

impl Board {
    pub const ALL: [Self; 5] = [
        Self::Open,
        Self::Food,
        Self::Light,
        Self::Front,
        Self::Passage,
    ];

    fn food(self, [x, y]: [i16; 2]) -> i16 {
        if self != Board::Food {
            return 0;
        }
        let gap = |v: i16| ((v + 3).rem_euclid(7) - 3).abs();
        6 - gap(x - 2) - gap(y + 2)
    }

    fn rivals(self, [x, _]: [i16; 2]) -> i16 {
        i16::from(self == Board::Front && x == 2)
    }

    fn walk(self, rule: &MovementRule, limits: &Standards) -> Reading {
        let mut r = Reading {
            board: self,
            positions: vec![[0, 0]],
            longest: 0,
            holds: 0,
            turns: 0,
            beside: 0,
            slopes: 0,
            kin: 0,
            close: 0,
            directions: [0; 4],
            forks: Vec::new(),
        };
        let mut runs = 0;
        let mut heading = 0;
        let mut exits = BTreeMap::<_, BTreeSet<_>>::new();
        let mut at = [0i16; 2];
        let kin = [[-2i16, 1i16], [-2, -1]];
        let touching = |[x, y]: [i16; 2]| {
            kin.iter()
                .filter(|p| p[0].abs_diff(x) + p[1].abs_diff(y) <= 1)
                .count() as i16
        };
        for tick in 1..=limits.ticks {
            let mut choices = vec![];
            for d in 0..=4 {
                let (to, next) = if d == 4 {
                    (To::Stay, at)
                } else {
                    let dir = STEPS[d];
                    let next = [at[0] + i16::from(dir[0]), at[1] + i16::from(dir[1])];
                    if next.iter().any(|v| v.abs() > limits.range)
                        || (self == Self::Passage && next[0].abs() < 5 && next[1] != 0)
                    {
                        continue;
                    }
                    (To::Cell(dir), next)
                };
                let food = self.food(next);
                let crowd = touching(next);
                let mut step = Step::new(to)
                    .read(Input::Food, food)
                    .read(Input::FoodSlope, food - self.food(at))
                    .read(
                        Input::Light,
                        if self == Self::Light {
                            next[0] - at[0]
                        } else {
                            0
                        },
                    )
                    .read(Input::Soil, 0)
                    .read(Input::Kin, crowd)
                    .read(Input::Reserve, 1)
                    .read(Input::Rivals, self.rivals(next))
                    .read(Input::RivalSlope, self.rivals(next) - self.rivals(at))
                    .read(Input::Need, i16::from(food > self.food(at)));
                for (k, axis) in [Input::Ahead, Input::Right, Input::Back, Input::Left]
                    .into_iter()
                    .enumerate()
                {
                    step = step.read(axis, i16::from(d == (heading + k) % 4));
                }
                choices.push(step);
            }
            let pick = rule
                .choose(
                    u64::from(limits.version),
                    self as u64,
                    u64::from(tick),
                    &choices,
                )
                .unwrap();
            if let To::Cell(dir) = pick.to {
                let d = STEPS.iter().position(|&s| s == dir).unwrap();
                let ways = exits.entry(at).or_default();
                if ways.insert(d) && ways.len() == 2 {
                    r.forks.push(tick);
                }
                if d != heading {
                    r.turns += 1;
                    runs = 0;
                }
                runs += 1;
                r.longest = r.longest.max(runs);
                r.directions[d] += 1;
                heading = d;
                at = [at[0] + i16::from(dir[0]), at[1] + i16::from(dir[1])];
            } else {
                r.holds += 1;
                runs = 0;
            }
            if at[0] == 1 && self == Self::Front {
                r.beside += 1;
            }
            if pick.inputs[Input::FoodSlope as usize].unwrap_or(0) > 0
                || pick.inputs[Input::Light as usize].unwrap_or(0) > 0
            {
                r.slopes += 1;
            }
            if touching(at) > 0 {
                r.kin += 1;
            }
            if at.iter().all(|v| v.abs() <= 2) {
                r.close += 1;
            }
            r.positions.push(at);
        }
        r
    }
}

impl Standards {
    pub(super) fn validate(&self) -> Result<()> {
        if self.version != VERSION
            || self.ticks == 0
            || self.range < 5
            || self.range > 1024
            || self.run == 0
            || self.share > 100
            || self.share == 0
        {
            return Err("invalid movement board settings".into());
        }
        Ok(())
    }

    pub fn read(&self, rule: &MovementRule) -> Result<Vec<Reading>> {
        self.validate()?;
        Ok(Board::ALL
            .into_iter()
            .map(|board| board.walk(rule, self))
            .collect())
    }

    pub fn offer(&self, rule: &MovementRule) -> Result<Option<Habit>> {
        let readings = self.read(rule)?;
        let [open, food, light, front, _] = readings.as_slice() else {
            unreachable!()
        };
        let strong = |n: u16| u64::from(n) * 100 >= u64::from(self.ticks) * u64::from(self.share);
        let changes = |board: &Reading| board.turns.abs_diff(open.turns) >= self.run;
        let turns: Vec<_> = open.forks.windows(2).map(|w| w[1] - w[0]).collect();
        let axes = open.directions.iter().filter(|&&n| n > 0).count();
        let least = *open.directions.iter().min().unwrap();
        let most = *open.directions.iter().max().unwrap();
        Ok(if strong(front.beside) && front.beside > open.close {
            Some(Habit::Partner)
        } else if strong(open.kin) {
            Some(Habit::Fuse)
        } else if strong(light.slopes) && !strong(open.directions[0]) {
            Some(Habit::Switch(Input::Light))
        } else if changes(front) {
            Some(Habit::Differentiate)
        } else if changes(food) && food.slopes >= self.run {
            Some(Habit::Switch(Input::Food))
        } else if open.longest >= self.run {
            Some(Habit::Repeat {
                length: open.longest,
            })
        } else if turns.len() >= 2 && turns.iter().all(|&n| n.abs_diff(turns[0]) <= 1) {
            Some(Habit::Branch {
                every: turns[0],
                depth: turns.len() as u16,
            })
        } else if strong(open.close) {
            Some(Habit::Accrete)
        } else if axes == 4 && most <= least.saturating_mul(2) {
            Some(Habit::Radiate)
        } else if axes == 2 && (0..2).any(|k| open.directions[k] > 0 && open.directions[k + 2] > 0)
        {
            Some(Habit::Symmetry)
        } else {
            None
        })
    }
}

impl Habit {
    pub fn growth(&self, available: &[crate::rules::Rule]) -> Option<crate::rules::Rule> {
        use crate::rules::{Condition, Rule};
        available.iter().find_map(|rule| match (self, rule) {
            (Self::Branch { every, depth }, Rule::Branch { tagma, taper, anchor, facing, .. }) => {
                Some(Rule::Branch {
                    tagma: *tagma,
                    every: u8::try_from(*every).ok()?,
                    depth: u8::try_from(*depth).ok()?,
                    taper: *taper,
                    anchor: *anchor,
                    facing: *facing,
                })
            }
            (Self::Repeat { .. }, Rule::Repeat { .. })
            | (Self::Accrete, Rule::Accrete { .. })
            | (Self::Radiate, Rule::Radiate { .. })
            | (Self::Symmetry, Rule::Symmetry { .. })
            | (Self::Differentiate, Rule::Differentiate { .. })
            | (Self::Switch(Input::Reserve), Rule::Switch { when: Condition::FullReserves, .. })
            | (Self::Switch(Input::Crowding), Rule::Switch { when: Condition::Crowding { .. }, .. })
            | (Self::Partner, Rule::Partner { .. })
            | (Self::Fuse, Rule::Fuse { .. }) => Some(rule.clone()),
            _ => None,
        })
    }
}

impl crate::simulation::Simulation {
    pub fn movement_offer(&self, actor: Id) -> Result<Option<Habit>> {
        let Some(settings) = self.genesis.rules.directing.as_ref().and_then(|d| d.movement.as_ref()) else {
            return Ok(None);
        };
        let Some(rule) = self.movement_rule(actor) else { return Ok(None) };
        settings.standards.offer(&rule)
    }
}
