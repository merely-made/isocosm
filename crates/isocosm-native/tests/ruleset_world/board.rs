// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ResourceRequest};
use cosmograph_host::world::World;
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::encounter_board::{HUNK_VALUE, HunkLayer};
use isocosm_native::{
    AUTHORING, SHEETS, TABLE, VttEndpoint,
    founding::{Content, TableMetadata},
};
use isonetry::family::{FamilyHost, FamilyReplica, SessionId};
use serde_json::json;

fn card(
    ep: &mut VttEndpoint,
    section: &str,
    id: &str,
) -> Option<(PortableCardV1, Vec<String>, IntentInvocation)> {
    let req = ep
        .describe()
        .projections
        .into_iter()
        .find(|p| p.request.session.0 == section)
        .unwrap()
        .request;
    let snapshot = ep.snapshot(req).unwrap();
    let target = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, item)| {
            snapshot.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                == id
        })?
        .0;
    let offer = &snapshot.presentation.offers_for(target).unwrap()[0];
    let bytes = ep
        .resource(ResourceRequest {
            session: snapshot.session.clone(),
            resource: offer.resource,
        })
        .unwrap()
        .bytes;
    let actions = offer
        .semantics
        .actions
        .iter()
        .map(|a| a.intent.0.clone())
        .collect();
    Some((
        serde_json::from_slice(&bytes).unwrap(),
        actions,
        IntentInvocation {
            session: snapshot.session,
            target,
            observed_epoch: snapshot.scene.epoch,
            observed_revision: snapshot.scene.revision,
            intent: "unused".into(),
            payload: vec![],
        },
    ))
}

fn request(
    ep: &mut VttEndpoint,
    section: &str,
    id: &str,
    intent: &str,
    input: serde_json::Value,
) -> IntentInvocation {
    let (_, actions, mut call) = card(ep, section, id).unwrap_or_else(|| panic!("missing {id}"));
    assert!(
        actions.iter().any(|s| s == intent),
        "{id} lacks {intent}: {actions:?}"
    );
    call.intent = intent.into();
    if !input.is_null() {
        call.payload =
            isocosm_native::vtt_payload(intent, &serde_json::to_vec(&input).unwrap()).unwrap();
    }
    call
}

fn click(ep: &mut VttEndpoint, section: &str, id: &str, intent: &str, input: serde_json::Value) {
    let call = request(ep, section, id, intent, input);
    assert_eq!(ep.invoke(call).unwrap(), IntentResult::Accepted, "{intent}");
}

fn layer(ep: &mut VttEndpoint, id: &str) -> HunkLayer {
    let (c, _, _) = card(ep, TABLE, id).unwrap();
    let value = c
        .values
        .iter()
        .find(|v| v.label == HUNK_VALUE)
        .expect("disclosed geometry");
    serde_json::from_str(&value.value).unwrap()
}

fn family(mut b: Base) -> FamilyHost {
    let draft = content_fixture::draft();
    let content = Content {
        id: "shatter".into(),
        name: "Shatter".into(),
        maps: draft.maps,
        storylets: draft.world.storylets,
        rewards: vec![],
        starting_map: draft.starting_map,
        final_storylet: draft.final_storylet,
        table: TableMetadata::default(),
        edition: ruleset::pack_set(&b.sections).unwrap(),
    };
    b.sections.insert(
        "isocosm-native:campaign".into(),
        serde_json::to_vec(&json!({"content":content,"origin":null})).unwrap(),
    );
    b.sections.insert(
        "isocosm-native:table-access".into(),
        serde_json::to_vec(&json!({"host_participant":b.dm.participant.0,"peers":[]})).unwrap(),
    );
    FamilyHost::new(
        SessionId([82; 16]),
        World::with_sections(b.session, b.sections),
    )
    .unwrap()
}

#[test]
fn catalog_is_edition_bound_and_gm_only() {
    for (edition, n) in [("pf2e-srd", 2), ("5e-srd", 70)] {
        let b = base(edition, 1, furnished);
        let (dm, player, actor, to) = (b.dm.participant, b.player.participant, b.body, b.at);
        let host = family(b);
        let mut ep = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
        let (_, actions, _) = card(&mut ep, AUTHORING, "world-uses").unwrap();
        assert_eq!(actions.len(), n);
        if n == 70 {
            click(
                &mut ep,
                AUTHORING,
                "world-materials",
                "vtt.world-map-ice",
                json!({"key":"world:crystal"}),
            );
            click(
                &mut ep,
                AUTHORING,
                "world-uses",
                "vtt.world-use-spells-fire-bolt",
                json!({"actor":actor,"aim":{"to":to},"damage":"1d10"}),
            );
            let state = host
                .read(|_, s| ruleset::State::read(s).unwrap().unwrap())
                .unwrap();
            assert_eq!(state.materials["ice"], "world:crystal");
            assert_eq!(state.log.last().unwrap().rolls.len(), 1);
        }
        let mut player = VttEndpoint::open(host.world(), player, Seat::Player).unwrap();
        assert!(card(&mut player, AUTHORING, "world-uses").is_none());
    }
}

fn export(host: &FamilyHost, var: &str) {
    // Optional host capture input. Never overwrite an existing campaign.
    if let Some(path) = std::env::var_os(var) {
        let world = host
            .read(|session, sections| World::with_sections(session.clone(), sections.clone()))
            .unwrap();
        FamilyHost::create_file(
            path,
            SessionId([83; 16]),
            world,
            Default::default(),
            Default::default(),
        )
        .unwrap();
    }
}

#[test]
fn family_cast_removes_support_and_discloses_settled_aim() {
    cast_at_structure(true);
}

#[test]
fn settled_in_place_does_not_invent_motion() {
    cast_at_structure(false);
}

fn cast_at_structure(overhang: bool) {
    let mut b = base("5e-srd", 1, furnished);
    let (actor, dm) = (b.body, b.dm.participant);
    let site = b.session.sim.state().spatial_poses[&actor].site;
    let (board, sheet, casting) = (
        format!("5e-board:{site}"),
        format!("sheet:{actor}"),
        format!("casting:{actor}"),
    );
    let ([x, y, z], [dx, _]) = (b.at, inward(&b));
    let x = x + 4 * dx;
    let rock = b
        .session
        .sim
        .genesis()
        .world
        .materials
        .iter()
        .position(|m| m.key == "world:rock")
        .unwrap() as u8;
    b.session
        .command(Command::Edit {
            site,
            edit: Edit {
                op: Op::Fill(rock),
                shape: Shape::Box {
                    min: [x, y, z],
                    max: [x + 1, y + 6, z + 1],
                },
            },
            by: EditBy::Dev,
            to: MatterTo::Carver,
        })
        .unwrap();
    // A vertical cut can heap the broken cells directly below the
    // remaining column. The overhang, in contrast, has free space below.
    let aim = if overhang {
        b.session
            .command(Command::Edit {
                site,
                edit: Edit {
                    op: Op::Fill(rock),
                    shape: Shape::Box {
                        min: [x, y + 4, z],
                        max: [x + 1, y + 5, z + 7],
                    },
                },
                by: EditBy::Dev,
                to: MatterTo::Carver,
            })
            .unwrap();
        [x, y + 4, z + 3]
    } else {
        [x, y, z]
    };
    let other = b.player.subject.unwrap().0;
    let mut host = family(b);
    let mut ep = VttEndpoint::for_table(host.world(), dm, Seat::Dm).unwrap();
    click(&mut ep, SHEETS, &sheet, "vtt.sheet-create", json!(null));
    click(
        &mut ep,
        SHEETS,
        &format!("sheet:{other}"),
        "vtt.sheet-create",
        json!(null),
    );
    click(
        &mut ep,
        SHEETS,
        &casting,
        "vtt.grant-shatter",
        json!({"ability":"int"}),
    );
    click(
        &mut ep,
        SHEETS,
        &casting,
        "vtt.grant-fire-bolt",
        json!({"ability":"cha","attack_override":12}),
    );
    click(&mut ep, SHEETS, &sheet, "vtt.slot-9-1", json!(null));
    let cast = format!("vtt.shatter-{actor}-9");
    assert!(!card(&mut ep, TABLE, &board).unwrap().1.contains(&cast));
    click(&mut ep, SHEETS, &casting, "vtt.spell-focus", json!(null));
    let (_, choices, _) = card(&mut ep, TABLE, &board).unwrap();
    assert!(choices.contains(&format!("vtt.fire-bolt-body-{actor}-{other}")));
    if overhang {
        export(&host, "ISOCOSM_BOARD_READY");
    }
    let before = layer(&mut ep, &board);
    assert!(
        before.terrain.iter().any(|t| t.at == aim),
        "target not visible at {aim:?}"
    );
    let bad = request(&mut ep, TABLE, &board, &cast, json!({"to":[x,999999,z]}));
    let save = host.world().save().unwrap();
    assert!(matches!(
        ep.invoke(bad).unwrap(),
        IntentResult::Rejected { .. }
    ));
    assert_eq!(save, host.world().save().unwrap());
    let mut replica = FamilyReplica::install(
        host.checkpoint().unwrap(),
        &[],
        cosmograph::Execution::Individuals,
    )
    .unwrap();
    host.drain_records();
    let action = request(&mut ep, TABLE, &board, &cast, json!({"to":aim}));
    assert_eq!(ep.invoke(action.clone()).unwrap(), IntentResult::Accepted);
    assert!(matches!(
        ep.invoke(action).unwrap(),
        IntentResult::Stale { .. }
    ));
    let after = layer(&mut ep, &board);
    let state = host
        .read(|_, s| ruleset::State::read(s).unwrap().unwrap())
        .unwrap();
    assert_eq!(
        state.sheets[&ruleset::token(actor).unwrap()].int("slot:9"),
        Some(0)
    );
    if !overhang {
        assert!(!after.hunks.is_empty());
        assert!(after.hunks.iter().all(|c| c.from.is_none()));
        assert_eq!(after.revision, 0);
        return;
    }
    let note = &state.log.last().unwrap().note;
    assert!(note.contains("sections struck"), "{note}");
    assert!(!note.contains("0 world effects"), "{note}");
    let moved = after
        .hunks
        .iter()
        .find(|c| c.from.is_some())
        .unwrap_or_else(|| {
            panic!(
                "no admitted motion: {:?}, {:?}",
                state.log.last(),
                after.hunks
            )
        });
    assert_ne!(after.revision, 0);
    let records = host.drain_records();
    assert_eq!(records.len(), 1);
    replica.apply(records[0].clone()).unwrap();
    assert_eq!(
        replica.snapshot().unwrap().save,
        host.world().save().unwrap()
    );
    export(&host, "ISOCOSM_BOARD_FIXTURE");
    let bolt = format!("vtt.fire-bolt-object-{actor}");
    click(&mut ep, TABLE, &board, &bolt, json!({"to":moved.at}));
}

#[test]
fn only_the_current_eye_can_target_a_disclosed_surface() {
    let t = table::configured_table(4, true, furnished);
    let admitted::Admitted {
        world,
        dm,
        player,
        characters: [caster, _],
    } = admitted::place_characters(t, [true, false], Some(2));
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    let mut seat = VttEndpoint::open(&world, player, Seat::Player).unwrap();
    click(
        &mut gm,
        AUTHORING,
        "ruleset-scale",
        "vtt.ruleset-scale",
        json!({"cells_per_square":1}),
    );
    let game =
        isocosm_native::native::GameBindings::decode(&world.section("vtt").unwrap().unwrap())
            .unwrap();
    let p = &game.positions()["arden"].placement;
    let board = format!("5e-board:{}", p.site);
    click(
        &mut gm,
        SHEETS,
        &format!("sheet:{caster}"),
        "vtt.sheet-create",
        json!(null),
    );
    click(
        &mut gm,
        SHEETS,
        &format!("casting:{caster}"),
        "vtt.grant-fire-bolt",
        json!({"ability":"int"}),
    );
    assert!(card(&mut seat, TABLE, &board).is_none());
    click(
        &mut seat,
        TABLE,
        &format!("body:{caster}"),
        "vtt.view-as",
        json!(null),
    );
    let visible = layer(&mut seat, &board);
    assert!(!visible.terrain.is_empty());
    assert!(
        visible
            .terrain
            .iter()
            .all(|t| (0..3).all(|k| t.at[k].abs_diff(p.at[k]) <= 2))
    );
    let truth = layer(&mut gm, &board);
    let hidden = truth
        .terrain
        .iter()
        .find(|t| (0..3).any(|k| t.at[k].abs_diff(p.at[k]) > 2))
        .unwrap()
        .at;
    let bolt = format!("vtt.fire-bolt-object-{caster}");
    assert!(!card(&mut gm, TABLE, &board).unwrap().1.contains(&bolt));
    let guessed = request(&mut seat, TABLE, &board, &bolt, json!({"to":hidden}));
    let before = world.save().unwrap();
    assert!(matches!(
        seat.invoke(guessed).unwrap(),
        IntentResult::Rejected { .. }
    ));
    assert_eq!(world.save().unwrap(), before);
    let [x, y, z] = p.at;
    click(&mut seat, TABLE, &board, &bolt, json!({"to":[x,y-1,z]}));
}
