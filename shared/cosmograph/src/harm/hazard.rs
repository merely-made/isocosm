use crate::{generate, rules::*, schema::Key};
use std::collections::BTreeSet;

pub const ID: &str = "body:hazard";

pub const RATE: [u64; 2] = [2, 8];
pub const CELLS: [u32; 2] = [1, 8];

pub(crate) fn draw(seed: u64, site: u64, tick: u64, slot: u8) -> u64 {
    crate::draw(seed, "amount", &[site, tick, u64::from(slot)])
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exposure {
    members: std::num::NonZeroU64,
    sites: std::num::NonZeroU64,
}

impl Exposure {
    pub(crate) fn of(g: &crate::simulation::Genesis) -> Option<Self> {
        let among = &g.rules.processes.get(ID)?.target.as_ref()?.among;
        let members = g.population.groups.values()
            .filter(|group| group.entity.alive && among.contains(&group.entity.lineage))
            .map(|group| group.count).sum();
        Some(Self {
            members: std::num::NonZeroU64::new(members)?,
            sites: std::num::NonZeroU64::new(g.sites.len() as u64)?,
        })
    }

    pub(crate) fn lands(self, present: u64, seed: u64, site: u64, tick: u64) -> bool {
        self.occupied(present, draw(seed, site, tick, 2))
    }

    fn occupied(self, present: u64, roll: u64) -> bool {
        let visited = u128::from(roll) * u128::from(self.members.get()) >> 64;
        visited < u128::from(present) * u128::from(self.sites.get())
    }
}

#[cfg(test)]
pub(crate) fn fixture(seed: u64) -> crate::Founding {
    let mut f = crate::Founding::starter(seed);
    let bodies = f.bodies.as_mut().unwrap();
    bodies.hazard = RATE;
    bodies.wound = CELLS;
    bodies.rest = false;
    f.site_hazards = true;
    f
}

#[test]
fn starters_keep_rest_without_rolling_for_wounds() {
    for seed in (0..24).chain([42, 99, 1403, 2026]) {
        let g = crate::Founding::starter(seed).generate().unwrap();
        assert!(!g.rules.processes.contains_key(ID));
        assert!(g.rules.site_hazards.is_none());
        assert_eq!(g.rules.processes[super::rest::ID], super::rest::process("world:soil"));
    }
}

#[test]
fn exposure_uses_the_exact_founding_ratio_and_saturates_at_a_full_site() {
    let mut draft = fixture(0);
    draft.daily = Some(Default::default());
    let g = draft.generate().unwrap();
    let exposure = g.rules.site_hazards.unwrap();
    assert_eq!((exposure.members.get(), exposure.sites.get()), (588, 98));
    for present in 0..=8 {
        let hits = (0..6).filter(|n| exposure.occupied(present, u64::MAX / 12 * (2 * n + 1))).count();
        assert_eq!(hits as u64, present.min(6));
    }
    assert!(!exposure.occupied(0, 0));
    assert!(exposure.occupied(6, u64::MAX));
    let sparse = Exposure { members: 7.try_into().unwrap(), sites: 2.try_into().unwrap() };
    assert!(!sparse.occupied(3, u64::MAX));
    assert!(sparse.occupied(4, u64::MAX));
}

pub fn process(rate: i64, cells: u64, among: BTreeSet<Key>) -> Process {
    let hits = Effect::When {
        guard: Expr::AtLeast(
            Box::new(Expr::Const(rate - 1)),
            Box::new(Expr::Draw {
                below: MAX_DRAW,
                slot: 0,
            }),
        ),
        then: vec![Effect::Wound {
            who: Binding::Target,
            cells: cells.into(),
            slot: 1,
        }],
        otherwise: vec![],
    };
    let mut hazard = generate::process(ID, Causation::Agentless, vec![hits]);
    hazard.period = Some(1);
    hazard.target = Some(Target {
        same_place: true,
        alive: Some(true),
        lineage: None,
        among,
        weighted: true,
    });
    hazard.requires.push(Query::Computed(Expr::AtLeast(
        Box::new(Expr::Read(Reading::LivingCells {
            who: Binding::Target,
        })),
        Box::new(Expr::Const(1)),
    )));
    hazard
}
