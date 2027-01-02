use super::*;
use cosmograph::{
    asserted::Assertion,
    knowing::{
        Knowing, SHARED_MIND,
        statements::{self, Statement},
    },
};

fn organism(mode: Execution, shared: bool, viable: bool, limit: Option<usize>) -> Session {
    let mut genesis = fixture(viable);
    genesis
        .rules
        .note_kinds
        .extend(statements::NOTE_KINDS.map(String::from));
    genesis.rules.conditions.insert("condition:poison".into());
    if shared {
        genesis.rules.traits.insert(SHARED_MIND.into());
        genesis
            .lineages
            .get_mut("lineage:1")
            .unwrap()
            .traits
            .insert(SHARED_MIND.into());
    }
    if let Some(limit) = limit {
        genesis.rules.limits.notes = limit;
    }
    genesis.population.lift(1).unwrap().places = Some(std::sync::Arc::new(RememberedPlaces {
        hurt: Some((0, 0)),
        ..Default::default()
    }));
    genesis.population.lift(1).unwrap().learned = Some(Learned {
        pending: Some(Pending {
            act: "sim:rest".into(),
            since: 0,
        }),
        ..Default::default()
    });
    let mut s = Session::new(genesis, mode).unwrap();
    s.advance(3).unwrap();
    learn(&mut s, 1, 1);
    s
}

fn learn(s: &mut Session, observer: Id, value: i64) {
    let statement = Statement::Condition {
        site: 0,
        key: "condition:poison".into(),
        value,
    };
    let fact = statement.fact(observer, format!("spring:{value}")).unwrap();
    s.command(Command::Assert(Assertion::Fact(fact))).unwrap();
    let source_note = s
        .sim
        .statement_sources(observer)
        .unwrap()
        .into_iter()
        .find(|r| r.1 == statement)
        .unwrap()
        .0;
    s.command(Command::Know(Knowing::ObserveStatement {
        observer,
        source_note,
    }))
    .unwrap();
}

fn divide(s: &mut Session) -> Result<Id, String> {
    let cut = s.command(Command::Wound {
        entity: 1,
        part: Some(PartId(1)),
        cells: 8,
    })?;
    let wound: harm::Wounded = serde_json::from_str(&cut).unwrap();
    Ok(wound.fragment.unwrap())
}

#[test]
fn shared_experience_stops_at_division() {
    for mode in [Execution::Individuals, Execution::Grouped] {
        let mut s = organism(mode, true, true, None);
        let original = s.sim.held_statements(1).unwrap().pop().unwrap();
        let id = divide(&mut s).unwrap();
        let body = s.sim.state().population.get(id).unwrap();
        assert_eq!(body.born, 3);
        assert!(body.visits.is_empty());
        let waiting = body.learned.as_ref().unwrap().pending.as_ref().unwrap();
        assert_eq!((waiting.act.as_str(), waiting.since), ("sim:rest", 0));
        let places = body.places.as_ref().unwrap();
        assert_eq!(places.hurt, Some((0, 0)));
        assert_eq!(places.experience[0].observer, 1);
        assert_eq!(places.experience[0].until, 3);
        let inherited = s.sim.held_statements(id).unwrap().pop().unwrap();
        assert_eq!(inherited.holder, id);
        assert_ne!(inherited.id, original.id);
        assert_eq!(inherited.source, original.source);
        assert_eq!(inherited.received, original.received);
        learn(&mut s, 1, 0);
        learn(&mut s, id, 2);
        let loaded = Session::load(s.save(), mode).unwrap();
        for (observer, own) in [(1, 0), (id, 2)] {
            let now = loaded.sim.held_statements(observer).unwrap();
            assert_eq!(now.len(), 2);
            assert_eq!(now[0].statement, original.statement);
            assert!(matches!(now[1].statement, Statement::Condition{value,..} if value == own));
        }
    }
}

#[test]
fn neither_common_descent_nor_detached_dead_tissue_carries_a_mind() {
    for (shared, viable) in [(false, true), (true, false)] {
        let mut s = organism(Execution::Grouped, shared, viable, None);
        let id = divide(&mut s).unwrap();
        assert!(s.sim.held_statements(id).unwrap().is_empty());
        assert_eq!(s.sim.held_statements(1).unwrap().len(), 1);
    }
}

#[test]
fn insufficient_memory_space_cannot_half_divide_a_life() {
    let count = organism(Execution::Grouped, true, true, None)
        .sim
        .state()
        .notes
        .len();
    let mut s = organism(Execution::Grouped, true, true, Some(count));
    let before = s.save();
    assert_eq!(divide(&mut s).unwrap_err(), "note budget exhausted");
    assert_eq!(s.save(), before);
}
