use super::*;
use cosmograph::{
    Command,
    asserted::{Assertion, Character},
    schema::Method,
};
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle};
use isocosm_native::{
    native::{AdmissionBatch, CharacterAdmission, Passage, submit_game_access},
    ruleset::{
        self, Action,
        initiative::{Disposition, Effect, Trigger},
    },
};

fn accept(gm: &mut VttEndpoint, card: &str, intent: &str) {
    assert_eq!(
        click(gm, SHEETS, card, intent, &[]),
        IntentResult::Accepted,
        "{card} {intent}"
    );
}

fn read(world: &World) -> State {
    world
        .read_sections(|_, s| State::read(s).unwrap().unwrap())
        .unwrap()
}

fn elapsed(world: &World) -> u128 {
    world
        .read_sections(|session, s| {
            ruleset::elapsed_clock(session, State::read(s).unwrap().as_ref())
                .unwrap()
                .elapsed_microseconds()
        })
        .unwrap()
}

fn access(session: &cosmograph::Session, participant: ParticipantHandle) -> OrdinaryAccess {
    OrdinaryAccess {
        participant,
        seat: Seat::Dm,
        subject: session.sim.plays(participant.0).map(EntityHandle),
    }
}

struct Game {
    world: World,
    dm: ParticipantHandle,
    player: ParticipantHandle,
    gate: Passage,
    away: u64,
    reserve: u64,
}

fn game() -> Game {
    let admitted::Admitted {
        world,
        dm,
        player,
        characters,
    } = admitted::admitted_table_controlled([false; 2]);
    founded(&world);
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    let first = format!("sheet:{}", characters[0]);
    accept(&mut gm, &first, "vtt.sheet-create");
    for choice in DWARF_FIGHTER {
        accept(&mut gm, &first, &format!("vtt.draft-{choice}"));
    }
    accept(&mut gm, &first, "vtt.draft-finish");
    drop(gm);
    let recipe = read(&world).log;
    let (mut session, mut sections) = world.into_parts().unwrap();
    let bindings = GameBindings::decode(&sections["vtt"]).unwrap();
    let mut base = bindings.positions()["arden"].placement.clone();
    let site = base.site;
    let away = *session
        .sim
        .state()
        .sites
        .keys()
        .find(|&&id| id != site)
        .unwrap();
    let keys = ["curt", "dory", "extra", "resting"];
    for key in keys {
        session
            .command(Command::Assert(Assertion::Character(Character {
                key: key.into(),
                name: key.into(),
                tags: Default::default(),
                faction: None,
                place: None,
                table: None,
            })))
            .unwrap();
    }
    let mut batch = AdmissionBatch {
        version: 2,
        assertions: vec![],
        characters: keys
            .iter()
            .enumerate()
            .map(|(i, key)| CharacterAdmission {
                character: (*key).into(),
                lineage: bindings.characters()["arden"].lineage.clone(),
                seed: 7,
                site: if i < 2 { site } else { away },
                accounts: Default::default(),
                method: Method::Deliberative,
                traits: Default::default(),
                skills: Default::default(),
                disposition: [0; 5],
            })
            .collect(),
        placements: vec![],
        controls: vec![],
        project_carry: None,
        spatial: vec![],
    };
    let who = access(&session, dm);
    let (_, next) = submit_game_access(
        &mut session,
        sections["vtt"].clone(),
        &serde_json::to_vec(&batch).unwrap(),
        who,
    )
    .unwrap();
    let bindings = GameBindings::decode(&next).unwrap();
    let v = session
        .sim
        .volume(site, base.window.min, base.window.max, base.window.depth)
        .unwrap();
    let places = isometer_space::places::Places::derive(&v, base.places).unwrap();
    let z = base.at[2];
    let x = (base.window.min[0]..base.window.max[0])
        .find(|&x| {
            (x..=x + 4).all(|u| {
                v.surface(u, z).is_some_and(|floor| {
                    v.material([u, floor + 1, z]) == Some(v.materials.air)
                        && places.place_at([u, floor + 1, z]).is_some()
                })
            })
        })
        .unwrap();
    let y = v.surface(x, z).unwrap() + 1;
    base.at = [x, y, z];
    base.patch = places.place_at(base.at).unwrap();
    let at = [x + 1, y, z].map(|v| i32::try_from(v).unwrap());
    let gate = Passage {
        site,
        min: at,
        max: at,
    };
    batch.characters.clear();
    for key in ["arden", "brisa", "curt", "dory"] {
        let mut placement = base.clone();
        placement.character = key.into();
        placement.body_revision = session
            .sim
            .state()
            .population
            .get(bindings.characters()[key].entity)
            .unwrap()
            .body_revision;
        batch.placements.push(placement);
    }
    let (_, next) = submit_game_access(
        &mut session,
        next,
        &serde_json::to_vec(&batch).unwrap(),
        who,
    )
    .unwrap();
    sections.insert("vtt".into(), next);
    for key in ["brisa", "curt", "dory", "extra", "resting"] {
        let actor = bindings.characters()[key].entity;
        for log in &recipe {
            let action = match &log.action {
                Action::Create(_) => Action::Create(actor),
                Action::Choose { slot, value, .. } => Action::Choose {
                    actor,
                    slot: slot.clone(),
                    value: value.clone(),
                },
                Action::Finish(_) => Action::Finish(actor),
                _ => continue,
            };
            ruleset::apply(&mut session, &mut sections, who, &action, &[]).unwrap();
        }
    }
    let reserve = bindings.characters()["resting"].entity;
    let world = World::with_sections(session, sections);
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    accept(&mut gm, &format!("sheet:{reserve}"), "vtt.pf2e-rest");
    accept(
        &mut gm,
        &format!("pf2e-encounter-site:{site}"),
        "vtt.pf2e-start-encounter",
    );
    accept(
        &mut gm,
        &format!("pf2e-encounter-roster:{site}"),
        "vtt.pf2e-confirm-encounter",
    );
    assert_eq!(read(&world).encounter.unwrap().order.len(), 4);
    Game {
        world,
        dm,
        player,
        gate,
        away,
        reserve,
    }
}

fn schedule(gm: &mut VttEndpoint, trigger: &Trigger) -> IntentResult {
    let payload = serde_json::to_vec(trigger).unwrap();
    let wire = isocosm_native::vtt_payload("vtt.pf2e-schedule", &payload).unwrap();
    assert_eq!(
        &chirograph::wire::decode::<Trigger>(&wire).unwrap(),
        trigger
    );
    click(gm, SHEETS, "pf2e-events", "vtt.pf2e-schedule", &payload)
}

fn sheet(world: &World) -> String {
    format!(
        "sheet:{}",
        read(world).encounter.unwrap().current().unwrap().token
    )
}

fn check_public(world: &World, player: ParticipantHandle) {
    let mut seat = VttEndpoint::open(world, player, Seat::Player).unwrap();
    let req = seat
        .describe()
        .projections
        .into_iter()
        .find(|p| p.request.session.0 == SHEETS)
        .unwrap()
        .request;
    let snap = seat.snapshot(req).unwrap();
    for (instance, item) in snap.scene.active_items_in_order() {
        let source = snap.scene.tables.sources[item.source.0 as usize]
            .as_ref()
            .unwrap();
        assert_ne!(source.id, "pf2e-events");
        let offer = &snap.presentation.offers_for(instance).unwrap()[0];
        let data = seat
            .resource(ResourceRequest {
                session: snap.session.clone(),
                resource: offer.resource,
            })
            .unwrap()
            .bytes;
        assert!(!String::from_utf8(data).unwrap().contains("secret latch"));
    }
}

#[test]
fn gate_rechecks_its_cells_at_its_place_in_a_shared_round() {
    let Game {
        world,
        dm,
        player,
        gate,
        away,
        reserve,
    } = game();
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    let start = elapsed(&world);
    let initial = read(&world);
    let original = initial.encounter.unwrap().order;
    let trigger = Trigger {
        cause: "secret latch".into(),
        round: 1,
        after: original[1].token,
        effect: Effect::ClosePassage(gate.clone()),
        deadline: None,
    };
    assert_eq!(schedule(&mut gm, &trigger), IntentResult::Accepted);
    let pending = world.save().unwrap();
    let mut corrupt = pending.sections.clone();
    let mut missing = read(&world);
    missing.events.clear();
    corrupt.insert(
        ruleset::SECTION.into(),
        serde_json::to_vec(&missing).unwrap(),
    );
    assert!(State::read(&corrupt).is_err());
    assert_ne!(schedule(&mut gm, &trigger), IntentResult::Accepted);
    assert_eq!(world.save().unwrap(), pending);
    check_public(&world, player);
    let mut stale = trigger.clone();
    stale.cause = "not a player's event".into();
    let mut trial =
        cosmograph::Session::load(pending.native.clone(), Execution::Individuals).unwrap();
    let who = OrdinaryAccess {
        seat: Seat::Player,
        ..access(&trial, player)
    };
    assert!(
        ruleset::apply(
            &mut trial,
            &mut pending.sections.clone(),
            who,
            &Action::ScheduleEvent(stale.clone()),
            &[]
        )
        .is_err()
    );
    let aside = ["west", "south", "north"].into_iter().any(|way| {
        let intent = format!("vtt.pf2e-stride-4-cells-{way}");
        click(&mut gm, SHEETS, &sheet(&world), &intent, &[]) == IntentResult::Accepted
    });
    assert!(aside, "the first to act steps out of the lane");
    accept(&mut gm, &sheet(&world), "vtt.pf2e-end-turn");
    stale.after = original[0].token;
    assert_ne!(schedule(&mut gm, &stale), IntentResult::Accepted);
    let before = read(&world).encounter.unwrap();
    accept(
        &mut gm,
        &format!("pf2e-encounter-site:{away}"),
        "vtt.pf2e-join-encounter",
    );
    let roster = format!("pf2e-encounter-roster:{away}");
    accept(
        &mut gm,
        &roster,
        &format!("vtt.pf2e-encounter-exclude-{reserve}"),
    );
    accept(&mut gm, &roster, "vtt.pf2e-confirm-join");
    let joined = read(&world).encounter.unwrap();
    assert_eq!(joined.order.len(), 5);
    assert_eq!(joined.current(), before.current());
    assert_eq!(
        joined
            .order
            .iter()
            .filter(|t| before.turn(t.token).is_some())
            .cloned()
            .collect::<Vec<_>>(),
        before.order
    );
    assert_eq!(elapsed(&world), start);

    let jammed = World::resume(world.save().unwrap(), Execution::Individuals).unwrap();
    let mut jam = VttEndpoint::open(&jammed, dm, Seat::Dm).unwrap();
    accept(&mut jam, &sheet(&jammed), "vtt.pf2e-stride-1-cells-east");
    accept(&mut jam, &sheet(&jammed), "vtt.pf2e-end-turn");
    assert_eq!(read(&jammed).events[0].disposition, Disposition::Jammed);
    if read(&jammed).encounter.unwrap().current().unwrap().token != original[2].token {
        accept(&mut jam, &sheet(&jammed), "vtt.pf2e-end-turn");
    }
    accept(&mut jam, &sheet(&jammed), "vtt.pf2e-stride-4-cells-east");

    let resumed = World::resume(world.save().unwrap(), Execution::Individuals).unwrap();
    let mut gm = VttEndpoint::open(&resumed, dm, Seat::Dm).unwrap();
    assert_eq!(read(&resumed).events[0].disposition, Disposition::Pending);
    accept(&mut gm, &sheet(&resumed), "vtt.pf2e-stride-4-cells-east");
    accept(&mut gm, &sheet(&resumed), "vtt.pf2e-end-turn");
    assert_eq!(read(&resumed).events[0].disposition, Disposition::Applied);
    assert_eq!(elapsed(&resumed), start);
    let world = World::resume(resumed.save().unwrap(), Execution::Individuals).unwrap();
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    let mut blocked = Vec::new();
    while read(&world).encounter.unwrap().round == 1 {
        let current = read(&world).encounter.unwrap().current().unwrap().token;
        let card = sheet(&world);
        if original.iter().any(|t| t.token == current) {
            let mut s = world.save().unwrap();
            let mut session = cosmograph::Session::load(s.native, Execution::Individuals).unwrap();
            let who = access(&session, dm);
            let [x, y, z] = gate.min.map(i64::from);
            let act = Action::RuleStride {
                actor: u64::from(current),
                to: [x + 3, y, z],
            };
            assert!(
                ruleset::apply(&mut session, &mut s.sections, who, &act, &[])
                    .unwrap_err()
                    .contains("closed passage")
            );
            let saved = world.save().unwrap();
            assert_ne!(
                click(&mut gm, SHEETS, &card, "vtt.pf2e-stride-4-cells-east", &[]),
                IntentResult::Accepted
            );
            assert_eq!(world.save().unwrap(), saved);
            blocked.push(current);
        }
        assert_eq!(elapsed(&world), start);
        accept(&mut gm, &card, "vtt.pf2e-end-turn");
    }
    assert_eq!(blocked, [original[2].token, original[3].token]);
    assert_eq!(read(&world).activities, initial.activities);
    assert_eq!(elapsed(&world), start + 6_000_000);
    assert_eq!(read(&world).events.len(), 1);
    accept(&mut gm, "pf2e-events", "vtt.pf2e-reopen-0");
    assert_eq!(read(&world).events[0].disposition, Disposition::Reopened);
    check_public(&world, player);
}

#[test]
fn ending_early_transfers_only_unresolved_events_to_the_world_clock() {
    let Game {
        world, dm, gate, ..
    } = game();
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    let actor = read(&world).encounter.unwrap().current().unwrap().token;
    let (tick, microseconds) = world
        .read_sections(|session, sections| {
            ruleset::elapsed_clock(session, State::read(sections).unwrap().as_ref())
                .unwrap()
                .after_seconds(3)
                .unwrap()
        })
        .unwrap();
    let mut trigger = Trigger {
        cause: "gate".into(),
        round: 1,
        after: actor,
        effect: Effect::ClosePassage(gate),
        deadline: Some(ruleset::initiative::Deadline { tick, microseconds }),
    };
    assert_eq!(schedule(&mut gm, &trigger), IntentResult::Accepted);
    trigger.cause = "condition".into();
    trigger.effect = Effect::OffGuard {
        target: actor,
        on: true,
    };
    assert_eq!(schedule(&mut gm, &trigger), IntentResult::Accepted);
    accept(&mut gm, "pf2e-events", "vtt.pf2e-cancel-event-1");
    accept(&mut gm, "pf2e-table", "vtt.pf2e-end-encounter");
    let state = read(&world);
    assert_eq!(state.events[1].disposition, Disposition::Cancelled);
    let Disposition::OnClock { deadline, .. } = state.events[0].disposition else {
        panic!()
    };
    drop(gm);
    let (mut session, mut sections) = world.into_parts().unwrap();
    let clock = ruleset::elapsed_clock(&session, Some(&state)).unwrap();
    assert_eq!(
        clock.remaining_microseconds(deadline.tick, deadline.microseconds),
        3_000_000
    );
    let ticks = 6_000_000u64.div_ceil(clock.tick_microseconds);
    isocosm_native::native::hunks::advance(&mut session, ticks).unwrap();
    ruleset::settle(&session, &mut sections).unwrap();
    let after = sections.clone();
    ruleset::settle(&session, &mut sections).unwrap();
    assert_eq!(sections, after);
    let settled = State::read(&sections).unwrap().unwrap();
    assert_eq!(settled.events[0].disposition, Disposition::Applied);
    assert_eq!(settled.events[1].disposition, Disposition::Cancelled);
}
