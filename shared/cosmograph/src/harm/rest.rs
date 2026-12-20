use crate::{generate, rules::*};

pub const ID: &str = "body:rest";

pub fn process(into: &str) -> Process {
    let mut rest = generate::process(
        ID,
        Causation::Choice,
        vec![Effect::Heal {
            into: into.into(),
            rest: true,
        }],
    );
    rest.period = Some(1);
    rest.requires.push(Query::Computed(Expr::AtLeast(
        Box::new(Expr::Read(Reading::Healing {
            who: Binding::Actor,
            rest: true,
        })),
        Box::new(Expr::Const(1)),
    )));
    rest
}
