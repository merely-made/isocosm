use super::*;
use cosmograph::{
    knowing::{
        routes::{Account, Basis, Condition, Passage},
        statements::{self, Statement},
    },
    party::{self, Outcome},
    schema::Border,
};

fn roads() -> World {
    let mut w = party_world(1410);
    w.genesis.rules.telling = Some(cosmograph::rules::Telling {
        base: 1000,
        floor: 1000,
        ceiling: 1000,
        ..Default::default()
    });
    w.genesis
        .rules
        .note_kinds
        .extend(statements::NOTE_KINDS.map(String::from));
    w.genesis.world.footprint = Some(cosmograph::schema::Footprint {
        sides: 4,
        side: 1 << 20,
    });
    for (from, to) in [(w.home, w.away), (w.away, w.home)] {
        w.genesis.sites.get_mut(&from).unwrap().routes = [0, 2]
            .map(|side| Route {
                to,
                travel: 4,
                transmission: 0,
                border: Some(Border {
                    side,
                    enters: (side + 2) % 4,
                    flipped: false,
                }),
                authored: None,
            })
            .into();
    }
    w.genesis.rules.processes.get_mut(GO).unwrap().effects = vec![Effect::Move {
        destination: w.away,
        via: Some(2),
    }];
    w
}

fn account(w: &World, side: u8, basis: Basis) -> Account {
    Account {
        from: w.home,
        to: w.away,
        travel: 9,
        basis,
        condition: Condition::Passable,
        passage: Passage::Border(Border {
            side,
            enters: (side + 2) % 4,
            flipped: false,
        }),
        observed_at: Some(0),
    }
}

fn observe(s: &mut Session, participant: Id, member: Id, key: &str, account: Account) -> String {
    let statement = Statement::Route(account);
    s.command(Command::Assert(Assertion::Fact(
        statement.fact(member, format!("evidence:{key}")).unwrap(),
    )))
    .unwrap();
    let source_note = s
        .sim
        .statement_sources(member)
        .unwrap()
        .into_iter()
        .find(|r| r.1 == statement)
        .unwrap()
        .0;
    let Outcome::Learned { record, .. } =
        outcome(s.command(party(party::Change::ObserveStatement {
            participant,
            member,
            source_note,
        })))
    else {
        panic!()
    };
    record
}

fn share(participant: Id, member: Id, record: &str) -> Command {
    party(party::Change::DiscloseDetails {
        participant,
        member,
        party: BAND.into(),
        sites: BTreeSet::new(),
        events: BTreeSet::new(),
        held: [record.to_string()].into(),
    })
}

#[test]
fn parallel_equal_cost_accounts_require_independent_evidence_and_disclosure() {
    let w = roads();
    let [a, b, c] = w.bodies;
    let (mut s, p) = table(&w);
    outcome(s.command(join(p[0], a)));
    outcome(s.command(join(p[2], c)));
    outcome(s.command(disclose(p[0], a, &[w.home])));
    let north = observe(&mut s, p[0], a, "map:north", account(&w, 0, Basis::Map));
    assert_eq!(s.sim.known_routes(a).unwrap().len(), 1);
    assert!(s.sim.known_routes(b).unwrap().is_empty());
    assert!(!party::knowledge(&s.sim, a).unwrap().sites.contains(&w.away));
    let south = observe(
        &mut s,
        p[0],
        a,
        "sight:south",
        account(&w, 2, Basis::Observation),
    );
    assert_eq!(s.sim.known_routes(a).unwrap().len(), 2);
    refused(&mut s, share(p[2], c, &south));
    outcome(s.command(share(p[0], a, &north)));
    assert!(party::shared_map(&s, BAND).unwrap().routes.is_empty());
    outcome(s.command(disclose(p[2], c, &[w.away])));
    let map = party::shared_map(&s, BAND).unwrap();
    assert_eq!(map.routes.len(), 1);
    assert_eq!(map.routes.first().unwrap().evidence.record, north);
    outcome(s.command(share(p[0], a, &south)));
    let both = party::shared_map(&s, BAND).unwrap();
    assert_eq!(both.routes.len(), 2);
    assert!(both.routes.iter().all(|r| r.travel == 9));
    assert!(s.sim.known_routes(c).unwrap().is_empty());
    s.advance(3).unwrap();
    outcome(s.command(party(party::Change::Tell {
        participant: p[0],
        member: a,
        hearer: b,
        held_note: north,
    })));
    let told = s.sim.known_routes(b).unwrap();
    assert_eq!(told.len(), 1);
    let route = told.first().unwrap();
    let evidence = &route.evidence;
    assert_eq!(
        (
            route.travel,
            evidence.observed_at,
            evidence.received,
            evidence.reporter
        ),
        (9, Some(0), s.sim.state().tick, Some(a))
    );
    assert_eq!(evidence.source, map.routes.first().unwrap().evidence.source);
    exact(&s, s.sim.matter());
}

#[test]
fn a_journey_learns_only_the_passage_actually_traversed_at_arrival() {
    let w = roads();
    let [a, _, _] = w.bodies;
    let (mut s, p) = table(&w);
    outcome(s.command(join(p[0], a)));
    s.advance(1).unwrap();
    let receipt: cosmograph::simulation::Receipt = serde_json::from_str(
        &s.command(Command::Act {
            actor: a,
            target: None,
            process: GO.into(),
            cause: None,
        })
        .unwrap(),
    )
    .unwrap();
    assert!(receipt.accepted());
    assert!(s.sim.known_routes(a).unwrap().is_empty());
    let arrival = s.sim.state().tick + 4;
    s.advance(4).unwrap();
    let known = s.sim.known_routes(a).unwrap();
    assert_eq!(known.len(), 1);
    let evidence = &known.first().unwrap().evidence;
    assert_eq!(evidence.basis, Basis::Journey);
    assert_eq!(evidence.observed_at, Some(arrival));
    assert_eq!(evidence.passage, account(&w, 2, Basis::Journey).passage);
    outcome(s.command(disclose(p[0], a, &[w.home, w.away])));
    assert!(party::shared_map(&s, BAND).unwrap().routes.is_empty());
    outcome(s.command(share(p[0], a, &evidence.record)));
    assert_eq!(party::shared_map(&s, BAND).unwrap().routes, known);
    exact(&s, s.sim.matter());
}

#[test]
fn a_missing_passage_never_falls_back_to_an_equal_cost_parallel() {
    let w = roads();
    let mut home = w.genesis.sites[&w.home].clone();
    assert!(cosmograph::journey::route(&home, w.away, None).is_none());
    home.routes.reverse();
    assert_eq!(
        cosmograph::journey::route(&home, w.away, Some(2)),
        home.routes.first()
    );
    home.routes.remove(0);
    assert!(cosmograph::journey::route(&home, w.away, Some(2)).is_none());
    assert!(cosmograph::journey::route(&home, w.away, Some(0)).is_some());
}

fn select(participant: Id, member: Id, record: &str) -> Command {
    party(party::Change::SelectRoute {
        participant,
        member,
        party: BAND.into(),
        record: Some(record.into()),
    })
}

fn attempt(s: &mut Session, actor: Id) -> bool {
    let receipt: cosmograph::simulation::Receipt = serde_json::from_str(
        &s.command(Command::Act {
            actor,
            target: None,
            process: GO.into(),
            cause: None,
        })
        .unwrap(),
    )
    .unwrap();
    receipt.accepted()
}

#[test]
fn a_public_choice_survives_a_save_and_an_inaccurate_choice_does_not_substitute_a_real_route() {
    let mut w = roads();
    w.genesis.rules.processes.get_mut(GO).unwrap().effects = vec![Effect::Move {
        destination: w.away,
        via: None,
    }];
    let [a, b, c] = w.bodies;
    let (mut s, p) = table(&w);
    for (participant, body) in p.into_iter().zip(w.bodies) {
        outcome(s.command(join(participant, body)));
    }
    outcome(s.command(disclose(p[0], a, &[w.home])));
    outcome(s.command(disclose(p[2], c, &[w.away])));
    let north = observe(&mut s, p[0], a, "old-map", account(&w, 0, Basis::Map));
    let lost = observe(&mut s, p[0], a, "lost", account(&w, 1, Basis::Map));
    refused(&mut s, select(p[1], b, &north));
    outcome(s.command(share(p[0], a, &north)));
    refused(&mut s, select(p[2], c, &north));
    outcome(s.command(select(p[1], b, &north)));
    outcome(s.command(select(p[0], a, &lost)));
    s.advance(1).unwrap();
    let mut restored =
        Session::load_json(&serde_json::to_vec(&s.save()).unwrap(), Execution::Grouped).unwrap();
    assert!(!attempt(&mut restored, a));
    assert_eq!(
        restored
            .sim
            .state()
            .population
            .get(a)
            .unwrap()
            .resident_site(),
        Some(w.home)
    );
    assert!(attempt(&mut restored, b));
    let crossing = restored
        .sim
        .state()
        .population
        .get(b)
        .unwrap()
        .journey
        .unwrap();
    assert_eq!(crossing.border.unwrap().side, 0);
    assert_eq!(crossing.arrives - crossing.departed, 4);
    assert_eq!(
        party::shared_map(&restored, BAND)
            .unwrap()
            .routes
            .first()
            .unwrap()
            .travel,
        9
    );
    restored.advance(4).unwrap();
    assert_eq!(
        restored
            .sim
            .known_routes(b)
            .unwrap()
            .first()
            .unwrap()
            .travel,
        4
    );
    assert_eq!(
        party::shared_map(&restored, BAND)
            .unwrap()
            .routes
            .first()
            .unwrap()
            .travel,
        9
    );
    exact(&restored, restored.sim.matter());
}

#[test]
fn named_roads_are_distinct_regardless_of_storage_order_and_cost() {
    for names in [["ford", "bridge"], ["bridge", "ford"]] {
        for selected in names {
            let mut w = party_world(1410);
            w.genesis
                .rules
                .note_kinds
                .extend(statements::NOTE_KINDS.map(String::from));
            w.genesis.sites.get_mut(&w.home).unwrap().routes = names
                .map(|name| Route {
                    to: w.away,
                    travel: 4,
                    transmission: 0,
                    border: None,
                    authored: Some(cosmograph::asserted::Route {
                        key: name.into(),
                        from: "home".into(),
                        to: "away".into(),
                        weight: 4,
                        tags: BTreeSet::new(),
                    }),
                })
                .into();
            let (mut s, p) = table(&w);
            let a = w.bodies[0];
            let map = Account {
                passage: Passage::Named(selected.into()),
                ..account(&w, 0, Basis::Map)
            };
            let record = observe(&mut s, p[0], a, "old-map", map);
            outcome(s.command(select(p[0], a, &record)));
            assert!(attempt(&mut s, a));
            s.advance(4).unwrap();
            let known = s.sim.known_routes(a).unwrap();
            let walked = known
                .iter()
                .find(|r| r.evidence.basis == Basis::Journey)
                .unwrap();
            assert_eq!(walked.evidence.passage, Passage::Named(selected.into()));
            assert_eq!(walked.travel, 4);
            assert!(
                known
                    .iter()
                    .all(|r| r.evidence.passage == walked.evidence.passage)
            );
            exact(&s, s.sim.matter());
        }
    }
}

#[test]
fn a_new_report_cannot_revise_an_earlier_disclosure_or_an_unrelated_passage() {
    let w = roads();
    let [a, b, c] = w.bodies;
    let (mut s, p) = table(&w);
    for (participant, body) in p.into_iter().zip(w.bodies) {
        outcome(s.command(join(participant, body)));
    }
    outcome(s.command(disclose(p[0], a, &[w.home])));
    outcome(s.command(disclose(p[2], c, &[w.away])));
    for (side, key) in [(0, "ford"), (2, "bridge")] {
        let map = observe(&mut s, p[0], a, key, account(&w, side, Basis::Map));
        outcome(s.command(share(p[0], a, &map)));
    }
    let before = party::shared_map(&s, BAND).unwrap();
    s.advance(3).unwrap();
    let closure = Account {
        condition: Condition::Blocked,
        observed_at: Some(s.sim.state().tick),
        ..account(&w, 2, Basis::Observation)
    };
    let id = observe(&mut s, p[1], b, "flood", closure.clone());
    let Outcome::Told { record, .. } = outcome(s.command(party(party::Change::Tell {
        participant: p[1],
        member: b,
        hearer: a,
        held_note: id,
    }))) else {
        panic!()
    };
    assert_eq!(party::shared_map(&s, BAND).unwrap(), before);
    outcome(s.command(share(p[0], a, &record)));
    let after = party::shared_map(&s, BAND).unwrap();
    assert_eq!(after.routes.len(), 3);
    let added = after.routes.difference(&before.routes).next().unwrap();
    assert_eq!(added.evidence.condition, Condition::Blocked);
    assert_eq!(added.evidence.passage, closure.passage);
    assert_eq!(added.evidence.reporter, Some(b));
    outcome(s.command(leave(p[0], a)));
    outcome(s.command(join(p[0], a)));
    assert_eq!(party::shared_map(&s, BAND).unwrap(), after);
    exact(&s, s.sim.matter());
}

#[test]
fn telling_a_place_does_not_tell_a_road_and_telling_a_road_requires_contact_and_belief() {
    use cosmograph::knowing::{
        Knowing,
        telling::{Telling, Topic},
    };
    for chance in [0, 1000] {
        let mut w = roads();
        w.genesis.rules.telling = Some(cosmograph::rules::Telling {
            base: chance,
            floor: chance,
            ceiling: chance,
            ..Default::default()
        });
        let [a, b, c] = w.bodies;
        let (mut s, p) = table(&w);
        let north = observe(&mut s, p[0], a, "north", account(&w, 0, Basis::Map));
        observe(&mut s, p[0], a, "south", account(&w, 2, Basis::Map));
        let tell = |hearer, topic| {
            Command::Know(Knowing::Tell {
                teller: a,
                hearer,
                topic,
            })
        };
        s.command(tell(b, Topic::Place(w.home))).unwrap();
        assert!(s.sim.known_routes(b).unwrap().is_empty());
        refused(&mut s, tell(c, Topic::Route(north.clone())));
        refused(&mut s, tell(b, Topic::Route("absent".into())));
        let outcome = s.command(tell(b, Topic::Route(north))).unwrap();
        let told: Telling = serde_json::from_str(&outcome).unwrap();
        let received = s.sim.known_routes(b).unwrap();
        assert_eq!(told.taken, chance == 1000);
        assert_eq!(received.len(), usize::from(told.taken));
        if let Some(r) = received.first() {
            assert_eq!(r.evidence.passage, account(&w, 0, Basis::Map).passage);
            assert_eq!(r.evidence.reporter, Some(a));
        }
        exact(&s, s.sim.matter());
    }
}

#[test]
fn a_source_cannot_forge_a_walk_or_claim_a_future_observation() {
    let w = roads();
    let (mut s, p) = table(&w);
    let a = w.bodies[0];
    let future = Account {
        observed_at: Some(s.sim.state().tick + 2),
        ..account(&w, 0, Basis::Observation)
    };
    for (key, route) in [
        ("source:fake", account(&w, 0, Basis::Journey)),
        ("source:future", future),
    ] {
        let statement = Statement::Route(route);
        let fact = statement.fact(a, key.into()).unwrap();
        s.command(Command::Assert(Assertion::Fact(fact))).unwrap();
        let source_note = s
            .sim
            .statement_sources(a)
            .unwrap()
            .into_iter()
            .find(|r| r.1 == statement)
            .unwrap()
            .0;
        s.advance(1).unwrap();
        refused(
            &mut s,
            party(party::Change::ObserveStatement {
                participant: p[0],
                member: a,
                source_note,
            }),
        );
    }
    assert!(s.sim.known_routes(a).unwrap().is_empty());
}
