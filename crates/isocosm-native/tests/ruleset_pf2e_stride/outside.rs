//! Initiative, an independently played traveller and native arrivals share a family history.
use super::*;
use cosmograph::{
    Command,
    rules::{Binding, Causation, Effect, PaceDuration, PaceProfile, Process, Query},
    schema::Method,
    simulation::Genesis,
};
use isocosm_native::{
    JOURNEYS,
    native::joint_journey::{DepartureInput, JourneyEnvelope, JourneyInput},
    ruleset::elapsed_clock,
};

const WALK: &str = "process:outside-walk";
const PACE: &str = "pace:outside-walk";
const COURIER: &str = "trait:outside-courier";
const FROM: u64 = 3;

fn route(genesis: &mut Genesis) {
    let to = genesis.sites[&FROM].routes[0].to;
    // A player-driven native body with an authored, one-tick route.
    let mut traveller = genesis
        .population
        .groups
        .values()
        .find(|group| group.entity.method == Method::Deliberative)
        .unwrap()
        .entity
        .as_ref()
        .clone();
    traveller.method = Method::Normative;
    traveller.place = FROM;
    traveller.traits.insert(COURIER.into());
    genesis.population.insert(traveller, 1).unwrap();
    genesis.rules.traits.insert(COURIER.into());
    genesis.rules.pace_profiles.insert(
        PACE.into(),
        PaceProfile {
            duration: PaceDuration::Ticks { ticks: 1 },
            costs: vec![],
        },
    );
    genesis.rules.processes.insert(
        WALK.into(),
        Process {
            id: WALK.into(),
            causation: Causation::Choice,
            requires: vec![Query::Trait {
                who: Binding::Actor,
                key: COURIER.into(),
            }],
            commitments: vec![],
            effects: vec![Effect::MovePaced {
                destination: to,
                profile: PACE.into(),
                via: None,
            }],
            risk: None,
            target: None,
            period: None,
            priority: 0,
            need_account: None,
            need_below: 0,
            glyphs: Default::default(),
            invariants: Default::default(),
            note: true,
            port_feeding: None,
            goal_directives: vec![],
            turn: None,
        },
    );
}

fn accepted(endpoint: &mut VttEndpoint, projection: &str, card: &str, intent: &str) {
    assert_eq!(
        click(endpoint, projection, card, intent, &[]),
        IntentResult::Accepted,
        "{card}: {intent}"
    );
}

fn time(host: &FamilyHost) -> u128 {
    host.read(|session, sections| {
        elapsed_clock(session, State::read(sections).unwrap().as_ref())
            .unwrap()
            .elapsed_microseconds()
    })
    .unwrap()
}

fn fighter(endpoint: &mut VttEndpoint, body: u64) {
    let card = format!("sheet:{body}");
    accepted(endpoint, SHEETS, &card, "vtt.sheet-create");
    for value in DWARF_FIGHTER {
        accepted(endpoint, SHEETS, &card, &format!("vtt.draft-{value}"));
    }
    accepted(endpoint, SHEETS, &card, "vtt.draft-finish");
}

#[test]
fn outside_seat_travels_while_initiative_advances_one_shared_clock() {
    let source = table::configured_table(4, true, route);
    let (traveller, to) = source
        .world
        .read(|session| {
            let native = session.sim.state();
            (
                native
                    .population
                    .groups
                    .iter()
                    .find(|(_, g)| g.entity.traits.contains(COURIER))
                    .unwrap()
                    .0
                    .to_owned(),
                native.sites[&FROM].routes[0].to,
            )
        })
        .unwrap();
    source
        .world
        .command(Command::Take {
            participant: source.player.0,
            critter: traveller,
        })
        .unwrap();
    let admitted::Admitted {
        world,
        dm,
        player,
        characters,
    } = admitted::place_characters(source, [false, false], None);
    founded(&world);
    let mut host = FamilyHost::new(SessionId([92; 16]), world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let mut outside = VttEndpoint::open(host.world(), player, Seat::Player).unwrap();
    for body in characters {
        fighter(&mut gm, body);
    }
    fighter(&mut outside, traveller);
    accepted(
        &mut gm,
        TABLE,
        &format!("player:{}", player.0),
        "vtt.roster-toggle",
    );
    for seat in [&mut gm, &mut outside] {
        accepted(
            seat,
            TABLE,
            &format!("party:{}", table::BAND),
            "vtt.read-party",
        );
    }
    accepted(
        &mut outside,
        TABLE,
        &format!("body:{traveller}"),
        "vtt.join",
    );

    let (board_card, board, _, _) = boards(&mut gm).pop().unwrap();
    assert_ne!(board.site, FROM, "the traveller starts at another site");
    let checkpoint = host.checkpoint().unwrap();
    host.drain_records();
    let start = time(&host);
    accepted(&mut gm, TABLE, &board_card, "vtt.pf2e-start-encounter");
    accepted(
        &mut gm,
        TABLE,
        &format!("pf2e-encounter-roster:{}", board.site),
        "vtt.pf2e-confirm-encounter",
    );
    assert_eq!(state(&host).encounter.unwrap().order.len(), 2);
    let outside_card = format!("sheet:{traveller}");
    assert_ne!(
        click(
            &mut outside,
            SHEETS,
            &outside_card,
            "vtt.pf2e-end-turn",
            &[]
        ),
        IntentResult::Accepted
    );

    let envelope = JourneyEnvelope {
        participant: dm.0,
        tick: host.read(|s, _| s.sim.state().tick).unwrap(),
        intent: JourneyInput::Propose {
            party: table::BAND.into(),
            departures: vec![DepartureInput {
                participant: player.0,
                body: traveller,
                from: FROM,
                to,
                process: WALK.into(),
                profile: PACE.into(),
                target: None,
                debits: vec![],
            }],
        },
    };
    assert_eq!(
        click(
            &mut gm,
            AUTHORING,
            "authoring",
            "vtt.apply",
            &serde_json::to_vec(&envelope).unwrap()
        ),
        IntentResult::Accepted
    );
    let journey = host
        .read(|_, sections| {
            let bindings = GameBindings::decode(&sections["vtt"]).unwrap();
            format!(
                "journey:{}",
                bindings.journeys().values().next().unwrap().witness.event.0
            )
        })
        .unwrap();
    accepted(&mut outside, JOURNEYS, &journey, "vtt.journey-approve");
    accepted(&mut gm, JOURNEYS, &journey, "vtt.journey-apply");
    let location = |host: &FamilyHost| {
        host.read(|s, _| {
            s.sim
                .state()
                .population
                .get(traveller)
                .unwrap()
                .resident_site()
        })
        .unwrap()
    };
    assert_eq!(location(&host), None);
    let current = u64::from(state(&host).encounter.unwrap().current().unwrap().token);
    let target = *characters.iter().find(|&&c| c != current).unwrap();
    let active_card = format!("sheet:{current}");
    accepted(
        &mut gm,
        SHEETS,
        &active_card,
        &format!("vtt.pf2e-rule-strike-{target}"),
    );
    assert_eq!(
        click(
            &mut gm,
            AUTHORING,
            "ruleset-scale",
            "vtt.ruleset-scale",
            br#"{"cells_per_square":4}"#
        ),
        IntentResult::Accepted
    );
    let (_, board, _, _) = boards(&mut gm).pop().unwrap();
    let destination = board
        .cells
        .iter()
        .find(|c| c.stride.is_some())
        .expect("measured Stride over this site's ground");
    accepted(
        &mut gm,
        TABLE,
        &board_card,
        destination.stride.as_ref().unwrap(),
    );
    assert_eq!(at(&host, current), destination.at);
    assert_eq!(time(&host), start);
    for round in 1..=10 {
        accepted(&mut gm, TABLE, &board_card, "vtt.pf2e-end-turn");
        assert_eq!(time(&host), start + (round - 1) * 6_000_000);
        accepted(&mut gm, TABLE, &board_card, "vtt.pf2e-end-turn");
        assert_eq!(time(&host), start + round * 6_000_000);
        if round < 10 {
            assert_eq!(location(&host), None);
        }
    }
    assert_eq!(
        location(&host),
        Some(to),
        "native arrival occurs at the first complete minute"
    );
    accepted(&mut gm, TABLE, &board_card, "vtt.pf2e-end-turn");
    accepted(&mut gm, TABLE, &board_card, "vtt.pf2e-end-turn");
    accepted(&mut outside, SHEETS, &outside_card, "vtt.pf2e-rest");
    assert_eq!(state(&host).activities[0].until_microseconds, 6_000_000);
    assert_ne!(
        click(
            &mut outside,
            SHEETS,
            &outside_card,
            "vtt.pf2e-complete",
            &[]
        ),
        IntentResult::Accepted
    );
    accepted(&mut gm, SHEETS, "pf2e-table", "vtt.pf2e-end-encounter");
    assert_eq!(time(&host), start + 66_000_000);

    let mut replica = FamilyReplica::install(checkpoint, &[], Execution::Individuals).unwrap();
    for record in host.drain_records() {
        replica.apply(record).unwrap();
    }
    assert_eq!(
        replica.snapshot().unwrap().save,
        host.world().save().unwrap()
    );
}

#[test]
fn outside_rest_completes_on_its_exact_deadline_during_combat() {
    // This world's tick stops six seconds short of an eight-hour rest.
    // The last round finishes the rest without advancing another native tick.
    let table::Table {
        world,
        dm,
        player,
        bodies,
    } = table::configured_table(1, false, |g| {
        g.rules.tick_microseconds = Some((8 * 3600 - 6) * 1_000_000);
    });
    founded(&world);
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    let mut outside = VttEndpoint::open(&world, player, Seat::Player).unwrap();
    fighter(&mut gm, bodies[0]);
    fighter(&mut outside, bodies[1]);
    let resting = format!("sheet:{}", bodies[1]);
    accepted(&mut gm, SHEETS, &resting, "vtt.sheet-damage-1");
    accepted(&mut outside, SHEETS, &resting, "vtt.pf2e-rest");
    accepted(
        &mut gm,
        TABLE,
        &format!("player:{}", player.0),
        "vtt.roster-toggle",
    );
    accepted(&mut gm, TABLE, "time", "vtt.propose-1");
    let proposal = world
        .read_sections(|_, sections| {
            let game = GameBindings::decode(&sections["vtt"]).unwrap();
            format!(
                "proposal:{}",
                game.downtime().values().next().unwrap().witness.event.0
            )
        })
        .unwrap();
    accepted(&mut outside, TABLE, &proposal, "vtt.consent");
    accepted(&mut gm, TABLE, &proposal, "vtt.advance");
    let site = world
        .read(|s| {
            s.sim
                .state()
                .population
                .get(bodies[0])
                .unwrap()
                .resident_site()
                .unwrap()
        })
        .unwrap();
    let roster = format!("pf2e-encounter-roster:{site}");
    accepted(
        &mut gm,
        SHEETS,
        &format!("pf2e-encounter-site:{site}"),
        "vtt.pf2e-start-encounter",
    );
    accepted(
        &mut gm,
        SHEETS,
        &roster,
        &format!("vtt.pf2e-encounter-exclude-{}", bodies[1]),
    );
    accepted(&mut gm, SHEETS, &roster, "vtt.pf2e-confirm-encounter");
    let before = world.save().unwrap();
    assert_ne!(
        click(&mut outside, SHEETS, &resting, "vtt.pf2e-complete", &[]),
        IntentResult::Accepted
    );
    assert_eq!(world.save().unwrap(), before);
    accepted(
        &mut gm,
        SHEETS,
        &format!("sheet:{}", bodies[0]),
        "vtt.pf2e-end-turn",
    );
    accepted(&mut outside, SHEETS, &resting, "vtt.pf2e-complete");
    world
        .read_sections(|_, sections| {
            let state = State::read(sections).unwrap().unwrap();
            assert!(state.activities.is_empty());
            assert_eq!(state.encounter.unwrap().round, 2);
            assert_eq!(state.elapsed_remainder_microseconds, 6_000_000);
        })
        .unwrap();
}
