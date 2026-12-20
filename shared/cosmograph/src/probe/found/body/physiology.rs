use crate::{generate::process, rules::*, schema::*};

pub(super) const REFERENCE_MASS_MG: i64 = 100;
const REFERENCE_SEGMENT_VOXELS: i64 = 125;
const UPKEEP_BASE_MG: i64 = 1;
const UPKEEP_SCALE: i64 = 62;
const STARVED_UPKEEP_TICKS: i64 = 100;

pub(super) const SOIL: &str = "world:soil";
pub(super) const CANDIDATE: &str = "ability:candidate-secrete";
const CONTRACT: &str = "function:contract";
const FIX: &str = "function:fix";
const STORE: &str = "function:store";
const SECRETE: &str = "function:secrete";
pub(super) const REPRODUCE: &str = "function:reproduce";

pub(super) fn tissue(lineage: u32) -> Key {
    format!("tissue:{lineage}")
}

pub(super) fn reserve(lineage: u32) -> Key {
    format!("reserve:{lineage}")
}

pub(super) fn provision(lineage: u32) -> Key {
    format!("provision:{lineage}")
}

pub(super) fn c(v: i64) -> Expr {
    Expr::Const(v)
}

pub(super) fn add(v: Vec<Expr>) -> Expr {
    Expr::Add(v)
}

pub(super) fn mul(v: Vec<Expr>) -> Expr {
    Expr::Mul(v)
}

pub(super) fn div(a: Expr, b: Expr) -> Expr {
    Expr::Div(Box::new(a), Box::new(b))
}

pub(super) fn least(v: Vec<Expr>) -> Expr {
    Expr::Min(v)
}

pub(super) fn most(v: Vec<Expr>) -> Expr {
    Expr::Max(v)
}

pub(super) fn less(a: Expr, b: Expr) -> Expr {
    add(vec![a, mul(vec![c(-1), b])])
}

pub(super) fn at_least(a: Expr, b: Expr) -> Expr {
    Expr::AtLeast(Box::new(a), Box::new(b))
}

pub(super) fn held(who: Binding, key: &str) -> Expr {
    Expr::Read(Reading::Account {
        who,
        key: key.into(),
    })
}

pub(super) fn computed(e: Expr) -> Amount {
    Amount::Computed(e)
}

pub(super) fn ceiling() -> Expr {
    ceiling_of(Binding::Actor)
}

pub(super) fn ceiling_of(who: Binding) -> Expr {
    let voxels = Expr::Read(Reading::Voxels { who: Binding::Part });
    let priced = div(
        mul(vec![voxels, c(REFERENCE_MASS_MG)]),
        c(REFERENCE_SEGMENT_VOXELS),
    );
    let each = Box::new(most(vec![c(1), priced]));
    most(vec![c(1), Expr::Parts { who, each }])
}

fn three_quarter(mass: Expr) -> Expr {
    let m = || most(vec![c(1), mass.clone()]);
    Expr::Sqrt(Box::new(mul(vec![m(), Expr::Sqrt(Box::new(m()))])))
}

pub(super) fn span() -> Expr {
    span_of(Binding::Actor)
}

fn span_of(who: Binding) -> Expr {
    Expr::Read(Reading::Span {
        who,
        function: CONTRACT.into(),
    })
}

fn upkeep(i: u32) -> Expr {
    upkeep_of(i, Binding::Actor)
}

fn upkeep_of(i: u32, who: Binding) -> Expr {
    let m34 = three_quarter(held(who, &tissue(i)));
    let gland = Expr::Read(Reading::CellMass {
        who,
        function: SECRETE.into(),
    });
    let priced = add(vec![
        ceiling_of(who),
        mul(vec![span_of(who), c(REFERENCE_MASS_MG)]),
        gland,
    ]);
    let share = div(
        mul(vec![m34, priced]),
        mul(vec![c(UPKEEP_SCALE), ceiling_of(who)]),
    );
    add(vec![c(UPKEEP_BASE_MG), share])
}

pub(super) fn hungry(i: u32) -> Expr {
    hungry_of(i, Binding::Actor)
}

pub(super) fn hungry_of(i: u32, who: Binding) -> Expr {
    let horizon = mul(vec![upkeep_of(i, who), c(STARVED_UPKEEP_TICKS)]);
    let budget = least(vec![horizon, cells_mass_of(STORE, who)]);
    at_least(budget, add(vec![held(who, &reserve(i)), c(1)]))
}

fn bound(reserve: bool) -> Expr {
    match reserve {
        true => cells_mass(STORE),
        false => ceiling(),
    }
}

pub(super) fn cells_mass(function: &str) -> Expr {
    cells_mass_of(function, Binding::Actor)
}

fn cells_mass_of(function: &str, who: Binding) -> Expr {
    Expr::Read(Reading::CellMass {
        who,
        function: function.into(),
    })
}

fn gap(key: &str, reserve: bool) -> Expr {
    most(vec![c(0), less(bound(reserve), held(Binding::Actor, key))])
}

pub(super) fn provision_gap(i: u32) -> Expr {
    most(vec![
        c(0),
        less(cells_mass(REPRODUCE), held(Binding::Actor, &provision(i))),
    ])
}

pub(super) fn room(i: u32) -> Expr {
    let lacking = Expr::Read(Reading::Lacking {
        who: Binding::Actor,
    });
    add(vec![
        Expr::Read(Reading::Room {
            who: Binding::Actor,
            key: tissue(i),
        }),
        Expr::Read(Reading::Room {
            who: Binding::Actor,
            key: reserve(i),
        }),
        Expr::Read(Reading::Room {
            who: Binding::Actor,
            key: provision(i),
        }),
        Expr::Read(Reading::Healing {
            who: Binding::Actor,
            rest: false,
        }),
        lacking,
    ])
}

pub(super) fn measured(function: &str, measure: Measure) -> Expr {
    Expr::Read(Reading::Measured {
        who: Binding::Actor,
        function: function.into(),
        measure,
    })
}

pub(super) fn landing(i: u32, hand: &str, conversion: Conversion) -> Vec<Effect> {
    let into = |to: Key, gap: Expr| Effect::Convert {
        who: Binding::Actor,
        from: vec![hand.into()],
        amount: computed(least(vec![
            held(Binding::Actor, hand),
            gap,
            Expr::Read(Reading::Room {
                who: Binding::Actor,
                key: to.clone(),
            }),
        ])),
        to,
        conversion,
    };
    let tissue_in = || into(tissue(i), gap(&tissue(i), false));
    let reserve_in = || into(reserve(i), gap(&reserve(i), true));
    let healed = || Effect::Heal { into: SOIL.into(), rest: false };
    let grown = || {
        vec![
            Effect::Grow {
                from: hand.into(),
                into: SOIL.into(),
                conversion,
            },
            into(provision(i), provision_gap(i)),
        ]
    };
    vec![
        Effect::When {
            guard: hungry(i),
            then: [vec![reserve_in(), healed(), tissue_in()], grown()].concat(),
            otherwise: [vec![healed(), tissue_in()], grown(), vec![reserve_in()]].concat(),
        },
        Effect::Transfer {
            from: Binding::Actor,
            to: Binding::Place,
            account: hand.into(),
            amount: computed(held(Binding::Actor, hand)),
        },
    ]
}

pub(super) fn own(i: u32) -> Query {
    Query::Trait {
        who: Binding::Actor,
        key: format!("ability:probe-{i}"),
    }
}

fn expresses(function: &str) -> Query {
    Query::Expresses {
        function: function.into(),
    }
}

pub(super) fn due(id: &str, causation: Causation, effects: Vec<Effect>, priority: i32) -> Process {
    let mut p = process(id, causation, effects);
    p.period = Some(1);
    p.priority = priority;
    p
}

fn upkept(i: u32) -> Process {
    let rent = Effect::Spend {
        from: vec![reserve(i), tissue(i)],
        to: Binding::Place,
        amount: computed(upkeep(i)),
        into: Some(SOIL.into()),
    };
    let mut p = due(
        &format!("body:upkeep-{i}"),
        Causation::Choice,
        vec![rent],
        0,
    );
    p.requires.push(own(i));
    p
}

pub(super) fn gland(i: u32) -> Process {
    let part = |r: Reading| Expr::Read(r);
    let appetite = || add(vec![c(4), Expr::Draw { below: 2, slot: 0 }]);
    let price = mul(vec![
        part(Reading::CellWeight { who: Binding::Part }),
        appetite(),
    ]);
    let rich = at_least(held(Binding::Place, SOIL), price);
    let wanted = add(vec![c(1), mul(vec![rich, add(vec![appetite(), c(-1)])])]);
    let cells = |function: &str| {
        part(Reading::Cells {
            who: Binding::Part,
            function: function.into(),
        })
    };
    let develop = Effect::Allocate {
        from: Some(FIX.into()),
        to: SECRETE.into(),
        cells: computed(least(vec![wanted, cells(FIX)])),
    };
    let once = Effect::When {
        guard: at_least(c(0), cells(SECRETE)),
        then: vec![develop],
        otherwise: vec![],
    };
    let mut p = due(&format!("body:gland-{i}"), Causation::Choice, vec![once], 3);
    p.requires.extend([
        own(i),
        expresses(FIX),
        Query::Trait {
            who: Binding::Actor,
            key: CANDIDATE.into(),
        },
    ]);
    p
}

fn starve(i: u32) -> Process {
    let release = Effect::Spend {
        from: vec![reserve(i)],
        to: Binding::Place,
        amount: computed(held(Binding::Actor, &reserve(i))),
        into: Some(SOIL.into()),
    };
    let effects = vec![release, Effect::Death];
    let mut p = due(
        &format!("body:starve-{i}"),
        Causation::Transition,
        effects,
        4,
    );
    let funds = add(vec![
        held(Binding::Actor, &tissue(i)),
        held(Binding::Actor, &reserve(i)),
    ]);
    p.requires.extend([
        own(i),
        Query::Computed(at_least(upkeep(i), add(vec![funds, c(1)]))),
    ]);
    p
}

pub(super) fn mineralize(lineages: u32, dose: u64) -> Process {
    let living = (0..lineages)
        .flat_map(|i| [tissue(i), reserve(i), provision(i)])
        .collect();
    let effect = Effect::Convert {
        who: Binding::Place,
        from: living,
        to: SOIL.into(),
        amount: dose.into(),
        conversion: Conversion::Mineralization,
    };
    due("body:mineralize", Causation::Agentless, vec![effect], 5)
}

pub(super) fn natives(
    i: u32,
    n: u32,
    producer: bool,
    rates: super::feeding::Rates,
) -> Vec<Process> {
    let mut processes = vec![upkept(i), starve(i)];
    processes.extend(super::feeding::natives(i, n, rates));
    if producer {
        processes.push(gland(i));
    }
    processes.extend(super::life::natives(i, producer));
    processes
}
