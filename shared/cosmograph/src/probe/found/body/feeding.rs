use super::physiology::*;
use crate::{rules::*, schema::*};
use std::collections::BTreeSet;

pub(super) const FACES: i64 = 144;
pub(super) const VOXELS: i64 = 269;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rates {
    pub fixes: i64,
    pub grazes: i64,
}

const CONTRACT: &str = "function:contract";
pub(super) const INTAKE: &str = "function:intake";
const FIX: &str = "function:fix";
const SECRETE: &str = "function:secrete";
const TAKEN: &str = "probe:taken";
const PREY: &str = "probe:prey";

pub(super) fn lands(i: u32) -> Vec<Key> {
    vec![tissue(i), reserve(i), provision(i)]
}

pub(super) fn carried(
    who: Binding,
    (function, role): (&str, Role),
    ask: Expr,
    lands: Vec<Key>,
) -> Expr {
    joint(who, (function, role), ask, lands, None)
}

fn joint(
    who: Binding,
    (function, role): (&str, Role),
    ask: Expr,
    lands: Vec<Key>,
    joined: Option<(&str, Role)>,
) -> Expr {
    Expr::Carried {
        reading: Reading::Carried {
            who,
            function: function.into(),
            role,
            ask: 0,
            lands,
            joined: joined.map(|(f, r)| (f.into(), r)),
        },
        ask: Box::new(ask),
    }
}

pub(super) fn routes(who: Binding, function: &str, role: Role) -> Query {
    Query::Routes {
        who,
        function: function.into(),
        role,
    }
}

fn bounded(i: u32, who: Binding, (function, role): (&str, Role), hand: &str) -> Effect {
    Effect::Carry {
        who,
        function: function.into(),
        role,
        ask: computed(held(who, hand)),
        lands: lands(i),
    }
}

fn income(i: u32, r: Rates) -> Expr {
    let rate = div(
        mul(vec![c(r.fixes), measured(FIX, Measure::Area)]),
        c(FACES),
    );
    least(vec![most(vec![c(1), rate]), room(i)])
}

fn mouthful(i: u32, r: Rates) -> Expr {
    let volume = || measured(INTAKE, Measure::Volume);
    let base = div(mul(vec![c(r.grazes), volume()]), c(VOXELS));
    let priced = add(vec![ceiling(), mul(vec![span(), c(REFERENCE_MASS_MG)])]);
    let built = div(
        mul(vec![c(r.grazes), volume(), priced]),
        mul(vec![c(VOXELS), ceiling()]),
    );
    let share = joint(
        Binding::Actor,
        (CONTRACT, Role::Effect),
        less(built, base.clone()),
        vec![],
        Some((INTAKE, Role::Source)),
    );
    least(vec![most(vec![c(1), add(vec![base, share])]), room(i)])
}

fn bite(i: u32, r: Rates) -> Expr {
    carried(
        Binding::Actor,
        (INTAKE, Role::Source),
        mouthful(i, r),
        lands(i),
    )
}

pub(super) fn fix(i: u32, r: Rates) -> Process {
    let route = (FIX, Role::Source);
    let draw = Effect::Transfer {
        from: Binding::Place,
        to: Binding::Actor,
        account: SOIL.into(),
        amount: computed(carried(Binding::Actor, route, income(i, r), lands(i))),
    };
    let effects = [
        vec![draw, bounded(i, Binding::Actor, route, SOIL)],
        landing(i, SOIL, Conversion::Synthesis),
    ]
    .concat();
    let mut p = due(&format!("body:fix-{i}"), Causation::Choice, effects, 1);
    p.requires
        .extend([own(i), routes(Binding::Actor, FIX, Role::Source)]);
    p
}

pub(super) fn graze(i: u32, prey: u32, r: Rates) -> Process {
    let hand = tissue(prey);
    let eat = |whole| Effect::Eat {
        from: Binding::Target,
        amount: computed(bite(i, r)),
        into: hand.clone(),
        of: vec![hand.clone()],
        whole,
    };
    let eat = Effect::When {
        guard: hungry(i),
        then: vec![eat(false)],
        otherwise: vec![eat(true)],
    };
    let keep = |name: &str, value: Expr| Effect::Keep {
        name: name.into(),
        value,
    };
    let before = add(vec![
        held(Binding::Target, &hand),
        held(Binding::Actor, &hand),
    ]);
    let gland = || {
        Expr::Read(Reading::CellMass {
            who: Binding::Target,
            function: SECRETE.into(),
        })
    };
    let charged = mul(vec![
        at_least(gland(), c(1)),
        at_least(held(Binding::Place, SOIL), gland()),
    ]);
    let kept = |name: &str| Expr::Read(Reading::Kept { name: name.into() });
    let dose = div(
        mul(vec![gland(), kept(TAKEN)]),
        most(vec![c(1), kept(PREY)]),
    );
    let paid = Effect::Spend {
        from: vec![reserve(i)],
        to: Binding::Place,
        amount: computed(carried(
            Binding::Target,
            (SECRETE, Role::Source),
            dose,
            vec![],
        )),
        into: Some(SOIL.into()),
    };
    let effects = [
        vec![
            eat,
            keep(TAKEN, held(Binding::Actor, &hand)),
            keep(PREY, before),
            bounded(i, Binding::Actor, (INTAKE, Role::Source), &hand),
        ],
        landing(i, &hand, Conversion::Digestion),
        vec![Effect::When {
            guard: charged,
            then: vec![paid],
            otherwise: vec![],
        }],
    ]
    .concat();
    let mut p = due(&format!("body:graze-{i}"), Causation::Choice, effects, 2);
    p.port_feeding = Some(PortFeeding {
        meal: None,
        function: INTAKE.into(),
        sources: FeedingSources::Only(BTreeSet::from([format!("lineage:{prey}")])),
    });
    p.requires.extend([
        own(i),
        routes(Binding::Actor, INTAKE, Role::Source),
        Query::Computed(at_least(bite(i, r), c(1))),
    ]);
    p.target = Some(Target {
        same_place: true,
        alive: Some(true),
        lineage: None,
        among: BTreeSet::from([format!("lineage:{prey}")]),
        weighted: true,
    });
    p
}

pub(super) fn natives(i: u32, n: u32, r: Rates) -> Vec<Process> {
    let others: Vec<u32> = (0..n).filter(|j| *j != i).collect();
    let grazes = others.iter().map(|j| {
        let mut p = graze(i, *j, r);
        if others.len() > 1 {
            p.id = format!("body:graze-{i}-{j}");
        }
        p
    });
    [fix(i, r)].into_iter().chain(grazes).collect()
}
