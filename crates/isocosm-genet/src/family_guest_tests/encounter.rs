use super::*;
use crate::family_table::invite::now_ms;
use isocosm_core::encounter_board::{BADGE, EncounterBoard, VALUE};
use isocosm_native::{TABLE, native::GameBindings};

fn board(
    views: &[VttProjectionView],
) -> Option<(
    &VttProjectionView,
    &isocosm_views::VttCardView,
    EncounterBoard,
)> {
    let view = views.iter().find(|v| v.id == TABLE)?;
    let card = view
        .cards
        .iter()
        .find(|c| c.badges.iter().any(|b| b == BADGE))?;
    let encoded = card.values.iter().find(|value| value.label == VALUE)?;
    Some((view, card, serde_json::from_str(&encoded.value).unwrap()))
}

fn feedback(views: &[VttProjectionView]) -> (String, Option<String>) {
    let (_, card, _) = board(views).expect("the player's encounter board");
    let field = |label: &str| {
        card.values
            .iter()
            .find(|v| v.label == label)
            .map(|v| v.value.clone())
    };
    (
        field("Actions remaining").expect("visible turn budget"),
        field("Last Strike"),
    )
}

fn gm_click(table: &mut FamilyTable, intent: &str) {
    let views = table.projections().unwrap();
    assert_eq!(
        table.invoke(request(&views, intent)).unwrap(),
        IntentResult::Accepted
    );
}

#[test]
#[ignore = "requires a fresh pf2e_table --combat ledger at ISOCOSM_PF2E_TRIAL_DIR/seed.family"]
fn invited_pathfinder_player_strides_strikes_and_rejoins_the_reopened_table() {
    let dir = PathBuf::from(
        std::env::var_os("ISOCOSM_PF2E_TRIAL_DIR").expect("supply the trial directory"),
    );
    let ledger = dir.join("played.family");
    let mut input = std::fs::File::open(dir.join("seed.family")).unwrap();
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ledger)
        .unwrap();
    std::io::copy(&mut input, &mut output).unwrap();
    drop(output);
    let handoff = dir.join("handoff");
    let owner = Arc::new(InMemoryProvider::from_seed([21; 32]));
    let player = Arc::new(InMemoryProvider::from_seed([22; 32]));
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    let mut table = FamilyTable::open(None, None, Some(&ledger)).unwrap();
    let game = GameBindings::decode(&table.vtt_section().unwrap()).unwrap();
    let actor = game.characters()["arden"].entity;
    let target = game.characters()["brisa"].entity;
    let seat = game.controls()[&actor].participant;
    let mut host = table
        .host_peers(
            owner.clone(),
            handoff.clone(),
            None,
            Reach::ThisNetwork,
            wake.clone(),
        )
        .unwrap();
    let (mut guest, contact) = FamilyGuest::start(
        player.clone(),
        handoff.clone(),
        Reach::ThisNetwork,
        false,
        wake.clone(),
    )
    .unwrap();
    let contact: Contact = read_json(&contact).unwrap();
    let now = now_ms();
    let (_, bound) = table
        .invite_player(&*owner, contact.clone(), Some(seat), now, now + 3_600_000)
        .unwrap();
    assert_eq!(bound, seat);
    gm_click(&mut table, "vtt.pf2e-start-encounter");
    gm_click(&mut table, "vtt.pf2e-confirm-encounter");
    let turn = table.edition_state().unwrap().unwrap().encounter.unwrap();
    if u64::from(turn.current().unwrap().token) != actor {
        gm_click(&mut table, "vtt.pf2e-end-turn");
    }
    let (mut pumps, mut seen) = (Vec::new(), Vec::new());
    turns(
        &mut table,
        &mut host,
        &mut guest,
        &mut pumps,
        &mut seen,
        |_, _, views| {
            board(views).is_some_and(|(_, _, b)| b.cells.iter().any(|c| c.stride.is_some()))
        },
    );
    assert!(guest.replica().is_none());
    let (view, card, offered) = board(&seen).unwrap();
    assert_eq!(feedback(&seen), ("3".to_owned(), None));
    let origin = offered
        .tokens
        .iter()
        .find(|token| token.body == actor)
        .unwrap()
        .at;
    let cell = offered
        .cells
        .iter()
        .filter(|c| c.stride.is_some())
        .min_by_key(|c| {
            (0..3)
                .map(|axis| origin[axis].abs_diff(c.at[axis]))
                .max()
                .unwrap()
        })
        .unwrap();
    let destination = cell.at;
    let stride = cell.stride.clone().unwrap();
    let before = table.sequence();
    guest.invoke(VttActionRequest {
        projection: view.id.clone(),
        card: card.id.clone(),
        action: stride,
        payload: vec![],
        epoch: view.epoch,
        revision: view.revision,
    });
    turns(
        &mut table,
        &mut host,
        &mut guest,
        &mut pumps,
        &mut seen,
        |table, _, views| {
            table.sequence() == before + 1
                && board(views).is_some_and(|(_, _, b)| {
                    b.tokens
                        .iter()
                        .any(|t| t.body == actor && t.at == destination)
                })
        },
    );
    assert_eq!(feedback(&seen), ("2".to_owned(), None));
    let strike = format!("vtt.pf2e-strike-{target}");
    let target_token = isocosm_native::ruleset::token(target).unwrap();
    let full_health = table.edition_state().unwrap().unwrap().sheets[&target_token]
        .int("hp_current")
        .unwrap();
    let (view, card, _) = board(&seen).unwrap();
    assert!(
        card.actions.iter().any(|a| a.id == strike),
        "the rogue can see and reach the fighter"
    );
    let stride_revision = view.revision;
    guest.invoke(VttActionRequest {
        projection: view.id.clone(),
        card: card.id.clone(),
        action: strike.clone(),
        payload: vec![],
        epoch: view.epoch,
        revision: view.revision,
    });
    turns(
        &mut table,
        &mut host,
        &mut guest,
        &mut pumps,
        &mut seen,
        |table, _, views| {
            table.sequence() == before + 2
                && views
                    .iter()
                    .find(|v| v.id == TABLE)
                    .is_some_and(|v| v.revision > stride_revision)
        },
    );
    let state = table.edition_state().unwrap().unwrap();
    let turn = state.encounter.as_ref().unwrap().current().unwrap();
    assert_eq!(
        (u64::from(turn.token), turn.actions, turn.attacks),
        (actor, 1, 1)
    );
    for _ in 0..16 {
        let state = table.edition_state().unwrap().unwrap();
        if state.sheets[&target_token].int("hp_current").unwrap() < full_health {
            break;
        }
        let turn = state.encounter.as_ref().unwrap().current().unwrap();
        let view_revision = board(&seen).unwrap().0.revision;
        let before_action = table.sequence();
        if u64::from(turn.token) == actor {
            let action = if turn.actions > 0 {
                &strike
            } else {
                "vtt.pf2e-end-turn"
            };
            guest.invoke(request(&seen, action));
        } else {
            gm_click(&mut table, "vtt.pf2e-end-turn");
        }
        turns(
            &mut table,
            &mut host,
            &mut guest,
            &mut pumps,
            &mut seen,
            |table, _, views| {
                table.sequence() > before_action
                    && board(views).is_some_and(|(view, _, _)| view.revision > view_revision)
            },
        );
    }
    let state = table.edition_state().unwrap().unwrap();
    let hurt = state.sheets[&target_token].int("hp_current").unwrap();
    assert!(
        hurt < full_health,
        "the held encounter never produced an injury to verify"
    );
    let accepted_sequence = table.sequence();
    let turn = state.encounter.as_ref().unwrap().current().unwrap();
    let logged = state.log.last().unwrap();
    let (actions, result) = feedback(&seen);
    let result = result.expect("the player sees the accepted Strike on the board");
    assert!(
        result.contains("Arden") && result.contains("Brisa"),
        "{result}"
    );
    assert!(
        result.contains(&format!("roll {}", logged.rolls[0].total)),
        "{result}"
    );
    assert!(result.contains("success"), "{result}");
    guest.close();
    drop(pumps);
    host.close();
    drop(table);

    let mut table = FamilyTable::open(None, None, Some(&ledger)).unwrap();
    assert_eq!(table.sequence(), accepted_sequence);
    assert_eq!(table.edition_state().unwrap().unwrap(), state);
    assert_eq!(table.participant_for_peer(contact.peer()), Some(seat));
    let mut host = table
        .host_peers(
            owner,
            handoff.clone(),
            None,
            Reach::ThisNetwork,
            wake.clone(),
        )
        .unwrap();
    let (mut guest, _) =
        FamilyGuest::start(player, handoff, Reach::ThisNetwork, false, wake).unwrap();
    let (mut pumps, mut seen) = (Vec::new(), Vec::new());
    turns(
        &mut table,
        &mut host,
        &mut guest,
        &mut pumps,
        &mut seen,
        |_, _, views| {
            board(views).is_some_and(|(_, _, b)| {
                b.tokens
                    .iter()
                    .any(|t| t.body == actor && t.at == destination)
            })
        },
    );
    assert!(guest.replica().is_none());
    assert_eq!(feedback(&seen), (actions, Some(result)));
    assert_eq!(
        table.sequence(),
        accepted_sequence,
        "rejoin must not replay any encounter action"
    );
    println!(
        "seat={seat} actor={actor} stride={destination:?} strike_target={target} hp={full_health}->{hurt} actions={} attacks={} reopened_sequence={}",
        turn.actions,
        turn.attacks,
        table.sequence()
    );
    guest.close();
    drop(pumps);
    host.close();
}

mod fleet {
    use super::*;
    use std::io::Write;
    use std::sync::mpsc;

    fn trial() -> PathBuf {
        PathBuf::from(std::env::var_os("ISOCOSM_PF2E_TRIAL_DIR").unwrap())
    }

    #[test]
    #[ignore = "run with scripts/pf2e-guest.py and a prepared combat save"]
    fn host() {
        let dir = trial();
        let ledger = dir.join("played.family");
        let mut input = std::fs::File::open(dir.join("seed.family")).unwrap();
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&ledger)
            .unwrap();
        std::io::copy(&mut input, &mut output).unwrap();
        drop(output);
        let handoff = dir.join("handoff");
        let owner = Arc::new(InMemoryProvider::from_seed([21; 32]));
        let contact = Contact::create(&InMemoryProvider::from_seed([22; 32]), &TERMS).unwrap();
        let mut table = FamilyTable::open(None, None, Some(&ledger)).unwrap();
        let game = GameBindings::decode(&table.vtt_section().unwrap()).unwrap();
        let actor = game.characters()["arden"].entity;
        let target = game.characters()["brisa"].entity;
        let seat = game.controls()[&actor].participant;
        let token = isocosm_native::ruleset::token(target).unwrap();
        let hp = |table: &FamilyTable| {
            table.edition_state().unwrap().unwrap().sheets[&token]
                .int("hp_current")
                .unwrap()
        };
        let full = hp(&table);
        let (invite, bound) = table
            .invite_player(
                &*owner,
                contact.clone(),
                Some(seat),
                now_ms(),
                now_ms() + 3_600_000,
            )
            .unwrap();
        assert_eq!(bound, seat);
        gm_click(&mut table, "vtt.pf2e-start-encounter");
        gm_click(&mut table, "vtt.pf2e-confirm-encounter");
        let turn = table.edition_state().unwrap().unwrap().encounter.unwrap();
        if u64::from(turn.current().unwrap().token) != actor {
            gm_click(&mut table, "vtt.pf2e-end-turn");
        }
        let initial = table.sequence();
        for round in 0..2 {
            let mut host = table
                .host_peers(
                    owner.clone(),
                    handoff.clone(),
                    None,
                    Reach::ThisNetwork,
                    Arc::new(|| {}),
                )
                .unwrap();
            let ticket = std::fs::read_to_string(handoff.join(CARD_FILE)).unwrap();
            let invitation = format!("guest-{}.invitation.json", hex(&contact.peer()));
            let files = serde_json::json!({ (CARD_FILE): ticket, (invitation): serde_json::to_string(&invite).unwrap() });
            println!("PF2E-HANDOFF {files}");
            std::io::stdout().flush().unwrap();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let mut line = String::new();
                std::io::stdin().read_line(&mut line).unwrap();
                let _ = tx.send(line);
            });
            let mut pumps = Vec::new();
            let deadline = Instant::now() + Duration::from_secs(100);
            let mut observed = table.sequence();
            loop {
                if let Ok(reply) = rx.try_recv() {
                    assert_eq!(reply.trim(), "guest passed");
                    break;
                }
                assert!(
                    Instant::now() < deadline,
                    "player did not finish at {}",
                    table.sequence()
                );
                let (new, notes) = host.tick(&mut table, Arc::new(|| {}));
                pumps.extend(new);
                assert!(
                    notes
                        .iter()
                        .all(|n| !n.contains("refused") && !n.contains("failed")),
                    "{notes:?}"
                );
                pumps.retain(|pump| match table.pump_admitted_requests(pump, 8) {
                    Ok(_) => true,
                    Err(error) if error.contains("bridge is closed") => false,
                    Err(error) => panic!("serving player: {error}"),
                });
                if table.sequence() != observed {
                    assert_eq!(round, 0, "reconnecting must not advance the encounter");
                    let turn = table.edition_state().unwrap().unwrap().encounter.unwrap();
                    if u64::from(turn.current().unwrap().token) != actor && hp(&table) == full {
                        gm_click(&mut table, "vtt.pf2e-end-turn");
                    }
                    observed = table.sequence();
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            drop(pumps);
            host.close();
            let seq = table.sequence();
            let world = table.world_save().unwrap();
            let hurt = hp(&table);
            assert!(hurt < full && seq >= initial + 2);
            drop(table);
            table = FamilyTable::open(None, None, Some(&ledger)).unwrap();
            assert_eq!(table.world_save().unwrap(), world);
            assert_eq!(table.sequence(), seq);
            assert_eq!(table.participant_for_peer(contact.peer()), Some(seat));
            assert_eq!(hp(&table), hurt);
            println!(
                "round={round} seat={seat} actor={actor} target={target} hp={full}->{hurt} reopened_sequence={seq}"
            );
        }
    }

    #[test]
    #[ignore = "independent ordinary player launched by scripts/pf2e-guest.py"]
    fn player() {
        let dir = trial();
        let receipt = dir.join("player-view.json");
        let rejoin = std::env::var("ISOCOSM_PF2E_REJOIN").unwrap() == "1";
        let player = Arc::new(InMemoryProvider::from_seed([22; 32]));
        let (mut guest, _) = FamilyGuest::start(
            player,
            dir.join("handoff"),
            Reach::ThisNetwork,
            false,
            Arc::new(|| {}),
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(65);
        let mut destination = None;
        let mut acted = None;
        let mut attempts = 0;
        loop {
            assert!(
                Instant::now() < deadline,
                "waiting for the disclosed encounter board"
            );
            std::thread::sleep(Duration::from_millis(20));
            let tick = guest.tick();
            if let Some(status) = tick.status {
                assert!(
                    !status.contains("failed") && !status.contains("refused"),
                    "{status}"
                );
            }
            assert!(guest.replica().is_none());
            let Some(views) = tick.projections else {
                continue;
            };
            let Some((view, _, b)) = board(&views) else {
                continue;
            };
            assert!(!has_action(&views, "vtt.roster-toggle"));
            let actor = b.tokens.iter().find(|t| t.name.contains("Arden")).unwrap();
            let target = b.tokens.iter().find(|t| t.name.contains("Brisa")).unwrap();
            let (actions, last) = feedback(&views);
            if rejoin || last.as_ref().is_some_and(|s| s.contains("success")) {
                let result = last.unwrap();
                assert!(
                    result.contains("Arden")
                        && result.contains("Brisa")
                        && result.contains("success")
                );
                let visible = serde_json::json!([b.site, actor, target, actions, result]);
                if rejoin {
                    assert_eq!(read_json::<serde_json::Value>(&receipt).unwrap(), visible);
                } else {
                    assert_eq!(destination, Some(actor.at));
                    write_json(&receipt, &visible).unwrap();
                }
                println!("rejoined={rejoin} disclosed={visible}");
                break;
            }
            if !actor.active || acted == Some(view.revision) {
                continue;
            }
            let action = if let Some(at) = destination {
                assert_eq!(at, actor.at);
                if actions == "0" {
                    "vtt.pf2e-end-turn".to_owned()
                } else {
                    format!("vtt.pf2e-strike-{}", target.body)
                }
            } else {
                assert_eq!(actions, "3");
                let cell = b
                    .cells
                    .iter()
                    .filter(|c| c.stride.is_some())
                    .min_by_key(|c| (0..3).map(|i| actor.at[i].abs_diff(c.at[i])).max().unwrap())
                    .unwrap();
                destination = Some(cell.at);
                cell.stride.clone().unwrap()
            };
            attempts += 1;
            assert!(attempts <= 18, "no successful Strike after ordinary turns");
            guest.invoke(request(&views, &action));
            acted = Some(view.revision);
        }
        guest.close();
    }
}
