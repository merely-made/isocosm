use super::feeding::{INTAKE, carried, routes};
use super::physiology::*;
use crate::{bodied::SEMELPAROUS, rules::*};
use std::collections::BTreeSet;

pub(super) const BUD_MARK: &str = "part:bud";
pub(super) const ITEROPAROUS: &str = "life:iteroparous";
pub(super) const UNWEANED: &str = "life:unweaned";

fn provisioned(i: u32) -> Query {
    let full = at_least(c(0), provision_gap(i));
    let some = at_least(held(Binding::Actor, &provision(i)), c(1));
    Query::Computed(mul(vec![full, some]))
}

fn reproduces() -> Query {
    routes(Binding::Actor, REPRODUCE, Role::Effect)
}

fn cohort(once: bool) -> Query {
    Query::Trait {
        who: Binding::Actor,
        key: if once { SEMELPAROUS } else { ITEROPAROUS }.into(),
    }
}

fn named(what: &str, i: u32, once: bool) -> String {
    match once {
        true => format!("body:{what}-once-{i}"),
        false => format!("body:{what}-{i}"),
    }
}

fn bud(i: u32, once: bool) -> Process {
    let effect = Effect::Bud {
        mark: BUD_MARK.into(),
        once,
    };
    let mut p = due(&named("bud", i, once), Causation::Choice, vec![effect], 6);
    p.requires
        .extend([own(i), cohort(once), provisioned(i), reproduces()]);
    p
}

fn bear(i: u32, once: bool) -> Process {
    let born = |clutch| Effect::Bear {
        clutch,
        young: Some(UNWEANED.into()),
    };
    let birth = Effect::When {
        guard: hungry(i),
        then: vec![born(true)],
        otherwise: vec![born(false)],
    };
    let effects = match once {
        true => vec![birth, Effect::Death],
        false => vec![birth],
    };
    let mut p = due(&named("bear", i, once), Causation::Choice, effects, 6);
    p.requires
        .extend([own(i), cohort(once), provisioned(i), reproduces()]);
    p
}

fn nurse(i: u32) -> Process {
    let kept = || {
        Expr::Read(Reading::Kept {
            name: "milk".into(),
        })
    };
    let room = most(vec![
        c(0),
        less(
            ceiling_of(Binding::Target),
            held(Binding::Target, &tissue(i)),
        ),
    ]);
    let offered = least(vec![held(Binding::Actor, &provision(i)), room]);
    let route = (INTAKE, Role::Source);
    let milk = carried(Binding::Target, route, offered, vec![tissue(i)]);
    let effects = vec![
        Effect::Keep {
            name: "milk".into(),
            value: milk,
        },
        Effect::Transfer {
            from: Binding::Actor,
            to: Binding::Target,
            account: provision(i),
            amount: computed(kept()),
        },
        Effect::Carry {
            who: Binding::Target,
            function: INTAKE.into(),
            role: Role::Source,
            ask: computed(kept()),
            lands: vec![tissue(i)],
        },
        Effect::Convert {
            who: Binding::Target,
            from: vec![provision(i)],
            to: tissue(i),
            amount: computed(kept()),
            conversion: Conversion::Digestion,
        },
    ];
    let mut p = due(&format!("body:nurse-{i}"), Causation::Choice, effects, 5);
    let fed = less(c(1), hungry(i));
    let something = at_least(held(Binding::Actor, &provision(i)), c(1));
    p.requires.extend([
        own(i),
        Query::Related {
            kind: "sim:child".into(),
        },
        Query::Trait {
            who: Binding::Target,
            key: UNWEANED.into(),
        },
        Query::Computed(mul(vec![fed, something, hungry_of(i, Binding::Target)])),
    ]);
    p.target = Some(Target {
        same_place: true,
        alive: Some(true),
        lineage: Some(format!("lineage:{i}")),
        among: BTreeSet::new(),
        weighted: false,
    });
    p
}

fn wean(i: u32) -> Process {
    let weaned = Effect::Trait {
        who: Binding::Actor,
        key: UNWEANED.into(),
        present: false,
    };
    let mut p = due(
        &format!("body:wean-{i}"),
        Causation::Transition,
        vec![weaned],
        5,
    );
    let unweaned = Query::Trait {
        who: Binding::Actor,
        key: UNWEANED.into(),
    };
    p.requires
        .extend([own(i), unweaned, Query::Computed(less(c(1), hungry(i)))]);
    p
}

pub(super) fn natives(i: u32, producer: bool) -> Vec<Process> {
    match producer {
        true => vec![bud(i, false), bud(i, true)],
        false => vec![bear(i, false), bear(i, true), nurse(i), wean(i)],
    }
}
