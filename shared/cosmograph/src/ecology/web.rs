use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Web {
    #[default]
    Levels,
    Diets,
}

impl Web {
    pub fn is_levels(&self) -> bool {
        *self == Self::Levels
    }

    pub(crate) fn founder(self, lineages: u32, draw: u64, rates: super::Rates) -> u64 {
        self.draw_founder(lineages,draw,rates,|i| Role::of(self,i))
    }
    pub(crate) fn draw_founder(self, lineages:u32, draw:u64, rates:super::Rates, role:impl Fn(u32)->Role) -> u64 {
        let world_time = rates == super::Rates::WorldTime;
        if self == Self::Levels && !world_time {
            return draw % u64::from(lineages);
        }
        let share = |i: u32| if world_time { super::world_time::founders(role(i)) }
            else { role(i).founders() };
        let total: u64 = (0..lineages).map(share).sum();
        let mut left = draw % total.max(1);
        for i in 0..lineages {
            if left < share(i) {
                return u64::from(i);
            }
            left -= share(i);
        }
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Producer,
    Grazer,
    Decomposer,
    Predator,
    Omnivore,
}

impl Role {
    pub(crate) fn of(web: Web, i: u32) -> Self {
        use Role::*;
        match web {
            Web::Levels => [Producer, Grazer, Decomposer][i as usize % 3],
            Web::Diets => [Producer, Grazer, Decomposer, Predator, Omnivore][i as usize % 5],
        }
    }

    pub(crate) fn level(self) -> usize {
        match self {
            Self::Producer => 0,
            Self::Decomposer => 2,
            Self::Grazer | Self::Predator | Self::Omnivore => 1,
        }
    }

    pub(crate) fn kingdom(self)->&'static str { super::KINGDOMS[self.level()] }

    pub(crate) fn consumer(self) -> bool {
        self.level() == 1
    }

    pub(crate) fn founders(self) -> u64 {
        match self {
            Self::Producer => 5,
            Self::Grazer => 3,
            Self::Decomposer => 2,
            Self::Predator | Self::Omnivore => 1,
        }
    }

    pub(crate) fn eats(self, other: Role) -> bool {
        use Role::*;
        match self {
            Producer => false,
            Grazer => other == Producer,
            Predator => matches!(other, Grazer | Omnivore | Decomposer),
            Omnivore => matches!(other, Producer | Grazer | Decomposer),
            Decomposer => true,
        }
    }
}
