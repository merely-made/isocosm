#![cfg(feature = "endpoint")]
use chirograph::{IntentInvocation, IntentResult, ResourceRequest};
use cosmograph::Execution;
use cosmograph_host::world::World;
use cosmograph_overlay::Seat;
use graphshell_endpoint::{IntentSink, ProjectionCatalog, ProjectionSource, PresentationSource};
use isocosm_native::{
    AUTHORING, SHEETS, TABLE, VttEndpoint,
    founding::{Content, PackSet, TableMetadata},
    ruleset::{State, token},
};
use isocosm_system::ars::sample::BONISAGUS_MAGUS;
use isonetry::family::{FamilyHost, FamilyReplica, SessionId};
#[path = "native_founding/fixture.rs"]
mod content_fixture;
#[path = "support/table.rs"]
mod table;
#[path = "support/admitted.rs"]
mod admitted;

fn founded(world: &World, edition: PackSet) {
    let draft = content_fixture::draft();
    let content = Content {
        id: "ars-bench".into(), name: "Ars Bench".into(), maps: draft.maps, storylets: draft.world.storylets,
        rewards: vec![], starting_map: draft.starting_map, final_storylet: draft.final_storylet,
        table: TableMetadata::default(), edition,
    };
    content.validate().unwrap();
    let bytes = serde_json::to_vec(&serde_json::json!({"content": content, "origin": null})).unwrap();
    world.put_section(isocosm_native::founding::CAMPAIGN_SECTION, bytes).unwrap();
}

fn click(endpoint: &mut VttEndpoint, projection: &str, card: impl Fn(&str) -> bool, intent: &str, payload: &[u8]) -> IntentResult {
    let offer = endpoint.describe().projections.into_iter().find(|o| o.request.session.0 == projection).unwrap();
    let snap = endpoint.snapshot(offer.request).unwrap();
    let target = snap.scene.active_items_in_order().into_iter()
        .find(|(_, item)| card(&snap.scene.tables.sources[item.source.0 as usize].as_ref().unwrap().id))
        .unwrap_or_else(|| panic!("no card for {intent}")).0;
    endpoint.invoke(IntentInvocation { session: snap.session, target, observed_epoch: snap.scene.epoch,
        observed_revision: snap.scene.revision, intent: intent.into(), payload: payload_cbor(payload) }).unwrap()
}

fn state(host: &FamilyHost) -> State {
    host.read(|_, sections| State::read(sections).unwrap().unwrap()).unwrap()
}

#[test]
fn a_magus_is_drafted_studies_a_season_casts_and_is_wounded() {
    let admitted::Admitted { world, dm, characters, .. } = admitted::admitted_table();
    founded(&world, PackSet::bundled("ars5").unwrap());
    let mut host = FamilyHost::new(SessionId([84; 16]), world).unwrap();
    let checkpoint = host.checkpoint().unwrap();
    host.drain_records();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let body = characters[1];
    let card = format!("sheet:{body}");
    let on = |id: &str| id == card;
    let ok = IntentResult::Accepted;
    assert_eq!(click(&mut gm, SHEETS, on, "vtt.sheet-create", &[]), ok);
    for (_, value) in BONISAGUS_MAGUS {
        assert_eq!(click(&mut gm, SHEETS, on, &format!("vtt.draft-{value}"), &[]), ok, "{value}");
    }
    assert_eq!(click(&mut gm, SHEETS, on, "vtt.draft-finish", &[]), ok);
    let id = token(body).unwrap();
    let sheet = state(&host).sheets[&id].clone();
    assert_eq!(sheet.system, "ars5");
    assert_eq!(sheet.int("ars:muto"), Some(10));
    let corpus_xp = sheet.int("ars:xp:corpus").unwrap();
    let (time, subject, year) = host.read(|session, _| {
        let event = &session.sim.state().events[&format!("line:ars-birth-{body}")];
        (event.authored.as_ref().unwrap().time, event.subject,
            cosmograph::rules::year_ticks(session.sim.genesis().rules.tick_microseconds()))
    }).unwrap();
    assert_eq!(subject, body);
    assert_eq!(time, -25 * i64::try_from(year).unwrap(), "born 25 native years before tick 0");

    let summa = br#"{"subject":"corpus","level":12,"quality":10}"#;
    assert_eq!(click(&mut gm, SHEETS, |c| c == "ars-covenant", "vtt.ars-add-summa", summa), ok);
    assert_eq!(click(&mut gm, SHEETS, on, "vtt.ars-study-0", &[]), ok);
    assert_ne!(click(&mut gm, SHEETS, on, "vtt.ars-complete", &[]), ok, "the season has not passed");
    assert_eq!(click(&mut gm, TABLE, |c| c == "roster", "vtt.roster-empty", &[]), ok);
    assert_eq!(click(&mut gm, SHEETS, on, "vtt.ars-propose-season", &[]), ok);
    let mut split = host.read(|session, _| session.clone()).unwrap();
    let season = isocosm_native::ruleset::ars::season_ticks(&split);
    assert_eq!(click(&mut gm, TABLE, |c| c.starts_with("proposal:"), "vtt.advance", &[]), ok);
    let (commands, whole) = host.read(|session, _| {
        assert_eq!(session.sim.state().tick, season);
        (session.entries[split.entries.len()..].to_vec(), session.sim.witness())
    }).unwrap();
    assert!(!commands.is_empty());
    for entry in commands {
        assert_eq!(entry.tick, split.sim.state().tick);
        split.command(entry.command).unwrap();
    }
    split.advance(1).unwrap();
    split.advance(season - 1).unwrap();
    assert_eq!(whole, split.sim.witness(), "one season vs 1 + remainder");
    assert_eq!(click(&mut gm, SHEETS, on, "vtt.ars-complete", &[]), ok);
    let studied = state(&host);
    assert_eq!(studied.sheets[&id].int("ars:xp:corpus"), Some(corpus_xp + 10));
    assert!(studied.log.last().unwrap().note.contains("completes a season of study"));

    assert_eq!(click(&mut gm, SHEETS, on, "vtt.ars-cast-eyes-of-the-cat", &[]), ok);
    assert!(state(&host).log.last().unwrap().note.contains("casting total"));

    let lost = |host: &FamilyHost| host.read(|session, _| session.sim.state().population.get(body)
        .map_or(0, |b| b.parts.values().map(|p| p.lost.len()).sum::<usize>())).unwrap();
    let before = lost(&host);
    assert_eq!(click(&mut gm, SHEETS, on, "vtt.sheet-damage-15", &[]), ok);
    let wounded = state(&host);
    assert_eq!(wounded.sheets[&id].int("ars:wounds:heavy"), Some(1), "15 against Soak 1 is a Heavy Wound");
    assert_eq!(lost(&host), before + 3, "a Heavy Wound takes a quarter of the typical part: 314 cells over 38 parts gives 3");

    let mut replica = FamilyReplica::install(checkpoint, &[], Execution::Individuals).unwrap();
    for record in host.drain_records() {
        replica.apply(record).unwrap();
    }
    assert_eq!(replica.snapshot().unwrap().save, host.world().save().unwrap());
}

#[test]
fn a_supplement_spell_is_offered_and_learned_only_at_the_table_that_selected_it() {
    use isocosm_system::ars::draft::{Choice, Draft};
    use isocosm_native::ruleset;

    fn table(set: PackSet, session_id: u8) -> (FamilyHost, VttEndpoint, u64) {
        let admitted::Admitted { world, dm, characters, .. } = admitted::admitted_table();
        founded(&world, set);
        let body = characters[1];
        let mut state = State::new(17);
        let choices = BONISAGUS_MAGUS.iter().take_while(|(slot, _)| *slot != "spell")
            .map(|(slot, value)| Choice { slot: (*slot).into(), value: (*value).into() }).collect();
        state.drafts.insert(token(body).unwrap(), Draft { choices });
        world.put_section(ruleset::SECTION, serde_json::to_vec(&state).unwrap()).unwrap();
        let host = FamilyHost::new(SessionId([session_id; 16]), world).unwrap();
        let endpoint = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
        (host, endpoint, body)
    }

    let (core_host, mut core, _) = table(PackSet::from("ars5"), 85);
    let selected = PackSet::with_supplements("ars5", &["ars5-covenants".to_string()].into()).unwrap();
    let (mut host, mut gm, body) = table(selected, 86);
    let intent = "vtt.draft-the-invisible-glass-worker";
    let offers = |endpoint: &mut VttEndpoint| {
        let request = endpoint.describe().projections.into_iter().find(|p| p.request.session.0 == SHEETS).unwrap().request;
        let snapshot = endpoint.snapshot(request).unwrap();
        snapshot.scene.active_items_in_order().into_iter().any(|(item, _)| {
            snapshot.presentation.offers_for(item).unwrap_or_default().iter()
                .any(|offer| offer.semantics.actions.iter().any(|action| action.intent.0 == intent))
        })
    };
    assert!(offers(&mut gm));
    assert!(!offers(&mut core));
    let unchanged = core_host.world().save().unwrap();
    let card = format!("sheet:{body}");
    for action in [intent, "vtt.draft-done", "vtt.draft-finish"] {
        assert_eq!(click(&mut gm, SHEETS, |id| id == card, action, &[]), IntentResult::Accepted, "{action}");
    }
    let sheet = &state(&host).sheets[&token(body).unwrap()];
    assert_eq!(sheet.fields["ars:spell:the-invisible-glass-worker"], isocosm_core::FieldValue::Bool(true));
    assert!(!offers(&mut core));
    assert_eq!(core_host.world().save().unwrap(), unchanged);
    let restored = FamilyReplica::install(host.checkpoint().unwrap(), &[], Execution::Individuals).unwrap();
    let save = restored.snapshot().unwrap().save;
    assert_eq!(save, host.world().save().unwrap());
    assert!(State::read(&save.sections).unwrap().is_some());
}

#[test]
fn the_gm_browses_selected_source_sections_without_editing_the_world() {
    let a = admitted::admitted_table();
    let set = PackSet::with_supplements("ars5", &["ars5-covenants".into()].into()).unwrap();
    founded(&a.world, set);
    let host = FamilyHost::new(SessionId([87; 16]), a.world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), a.dm, Seat::Dm).unwrap();
    let mut player = VttEndpoint::open(host.world(), a.player, Seat::Player).unwrap();
    let book = "book:ars5-covenants:references.toml";
    let chapter = format!("{book}:chapter-four-covenfolk");
    let section = format!("{chapter}/magical-alternatives-to-covenfolk");

    fn ids(endpoint: &mut VttEndpoint) -> Vec<String> {
        let offer = endpoint.describe().projections.into_iter().find(|p| p.request.session.0 == AUTHORING).unwrap();
        let snap = endpoint.snapshot(offer.request).unwrap();
        snap.scene.active_items_in_order().into_iter()
            .map(|(_, i)| snap.scene.tables.sources[i.source.0 as usize].as_ref().unwrap().id.clone()).collect()
    }

    let before = host.world().save().unwrap();
    assert!(!ids(&mut player).iter().any(|id| id.starts_with("book:")));
    assert!(ids(&mut gm).iter().any(|id| id == book));
    assert_eq!(click(&mut gm, AUTHORING, |id| id == book, "vtt.book-open", &[]), IntentResult::Accepted);
    assert!(ids(&mut gm).contains(&chapter));
    assert!(!ids(&mut gm).contains(&section));
    assert_eq!(click(&mut gm, AUTHORING, |id| id == chapter, "vtt.book-section", &[]), IntentResult::Accepted);
    assert!(ids(&mut gm).contains(&section));
    assert_eq!(click(&mut gm, AUTHORING, |id| id.starts_with("book-current:"), "vtt.book-parent", &[]), IntentResult::Accepted);
    assert!(!ids(&mut gm).contains(&section));
    assert_eq!(host.world().save().unwrap(), before);
}

fn payload_cbor(json: &[u8]) -> Vec<u8> {
    if json.is_empty() {
        return Vec::new();
    }
    let value: serde_json::Value = serde_json::from_slice(json).expect("test payloads are JSON");
    chirograph::wire::encode(&value).expect("a JSON value encodes")
}

#[test]
fn ars_window_keeps_the_same_foragers_across_clock_cuts() {
    let admitted::Admitted { world, dm, .. } = admitted::admitted_table();
    founded(&world, PackSet::bundled("ars5").unwrap());
    let host = FamilyHost::new(SessionId([87; 16]), world).unwrap();
    let _gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let start = host.read(|session, _| session.clone()).unwrap();
    let mut ticks = start.clone();
    assert_eq!(ticks.sim.state().spatial_poses.len(), 6);
    ticks.advance(1).unwrap();
    assert_eq!(ticks.sim.state().spatial_poses.len(), 1);
    for _ in 1..10 {
        ticks.advance(1).unwrap();
    }
    for cut in [0, 1, 2, 3, 5, 9] {
        let mut span = start.clone();
        if cut > 0 {
            span.advance(cut).unwrap();
        }
        span.advance(10 - cut).unwrap();
        assert_eq!(span.sim.witness(), ticks.sim.witness(), "cut at {cut}");
    }
    let replay = cosmograph::Session::load(ticks.save(), Execution::Individuals).unwrap();
    assert_eq!(replay.sim.witness(), ticks.sim.witness());
}

#[test]
fn one_unreadable_character_is_reported_on_its_sheet_and_the_campaign_still_loads() {
    use isocosm_system::ars::{self, draft, records};
    use isocosm_native::ruleset;

    let admitted::Admitted { world, dm, characters, .. } = admitted::admitted_table();
    founded(&world, PackSet::bundled("ars5").unwrap());
    let r = records::builtin();
    let mut saved = draft::Draft {
        choices: BONISAGUS_MAGUS.iter()
            .map(|(slot, value)| draft::Choice { slot: (*slot).into(), value: (*value).into() }).collect(),
    };
    let build = draft::finished(r, &saved).unwrap();
    let stray = draft::Choice { slot: "forgotten".into(), value: "forgotten".into() };
    saved.choices.push(stray.clone());
    let finished_body = characters[1];
    let unfinished_body = characters[0];
    let mut state = State::new(17);
    state.sheets.insert(token(finished_body).unwrap(), ars::sheet(r, &build, "Magus"));
    state.drafts.insert(token(finished_body).unwrap(), saved);
    state.drafts.insert(token(unfinished_body).unwrap(), draft::Draft { choices: vec![stray] });
    world.put_section(ruleset::SECTION, serde_json::to_vec(&state).unwrap()).unwrap();
    let host = FamilyHost::new(SessionId([88; 16]), world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    assert_eq!(self::state(&host).sheets.len(), 1);

    let offer = gm.describe().projections.into_iter().find(|o| o.request.session.0 == SHEETS).unwrap();
    let snapshot = gm.snapshot(offer.request).unwrap();
    let shown: String = snapshot.scene.active_items_in_order().into_iter().map(|(instance, _)| {
        let offer = &snapshot.presentation.offers_for(instance).unwrap()[0];
        let request = ResourceRequest { session: snapshot.session.clone(), resource: offer.resource };
        String::from_utf8(gm.resource(request).unwrap().bytes).unwrap()
    }).collect();
    assert!(shown.contains("The sheet still works."), "{shown}");
    assert!(shown.contains("Discard the draft and start again."), "{shown}");

    let card = format!("sheet:{unfinished_body}");
    assert_eq!(click(&mut gm, SHEETS, |c| c == card, "vtt.draft-discard", &[]), IntentResult::Accepted);
    let after = self::state(&host);
    assert!(!after.drafts.contains_key(&token(unfinished_body).unwrap()));
    assert!(after.sheets.contains_key(&token(finished_body).unwrap()));
}
