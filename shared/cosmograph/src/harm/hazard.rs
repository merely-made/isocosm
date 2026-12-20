use crate::{generate, rules::*, schema::Key};
use std::collections::BTreeSet;

pub const ID: &str = "body:hazard";

pub const RATE: [u64; 2] = [2, 8];
pub const CELLS: [u32; 2] = [1, 8];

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
