#![cfg(feature = "endpoint")]
use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ResourceRequest};
use cosmograph_host::world::World;
use cosmograph_overlay::Seat;
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_sheet::{SHEET_VALUE, SheetView};
use isocosm_native::{
    AUTHORING, SHEETS, TABLE, VttEndpoint,
    founding::{Content, PackSet, TableMetadata},
    ruleset::{State, ars::every_book, token},
};
use isonetry::family::{FamilyHost, SessionId};
#[path = "native_founding/fixture.rs"]
mod content_fixture;
#[path = "support/table.rs"]
mod table;
#[path = "support/admitted.rs"]
mod admitted;

fn founded(world: &World, edition: PackSet) {
    let draft = content_fixture::draft();
    let content = Content {
        id: "ars-catalog".into(), name: "Ars Catalog".into(), maps: draft.maps, storylets: draft.world.storylets,
        rewards: vec![], starting_map: draft.starting_map, final_storylet: draft.final_storylet,
        table: TableMetadata::default(), edition,
    };
    content.validate().unwrap();
    let bytes = serde_json::to_vec(&serde_json::json!({"content": content, "origin": null})).unwrap();
    world.put_section(isocosm_native::founding::CAMPAIGN_SECTION, bytes).unwrap();
}

struct Seen {
    id: String,
    values: Vec<(String, String)>,
    intents: Vec<String>,
}

fn cards(endpoint: &mut VttEndpoint, projection: &str) -> Vec<Seen> {
    let offer = endpoint.describe().projections.into_iter().find(|o| o.request.session.0 == projection).unwrap();
    let snap = endpoint.snapshot(offer.request).unwrap();
    snap.scene.active_items_in_order().into_iter().map(|(item, held)| {
        let id = snap.scene.tables.sources[held.source.0 as usize].as_ref().unwrap().id.clone();
        let offers = snap.presentation.offers_for(item).unwrap_or_default();
        let intents = offers.iter().flat_map(|o| o.semantics.actions.iter().map(|a| a.intent.0.clone())).collect();
        let values = offers.iter().flat_map(|o| o.semantics.actions.iter().map(|a| (a.intent.0.clone(), a.payload_schema.clone())))
            .collect();
        Seen { id, values, intents }
    }).collect()
}

fn sheet_view(endpoint: &mut VttEndpoint, card: &str) -> SheetView {
    let offer = endpoint.describe().projections.into_iter().find(|o| o.request.session.0 == SHEETS).unwrap();
    let snap = endpoint.snapshot(offer.request).unwrap();
    let (item, _) = snap.scene.active_items_in_order().into_iter()
        .find(|(_, held)| snap.scene.tables.sources[held.source.0 as usize].as_ref().unwrap().id == card).unwrap();
    let resource = snap.presentation.offers_for(item).unwrap()[0].resource;
    let bytes = endpoint.resource(ResourceRequest { session: snap.session.clone(), resource }).unwrap().bytes;
    let held: PortableCardV1 = serde_json::from_slice(&bytes).unwrap();
    let value = held.values.iter().find(|v| v.label == SHEET_VALUE).expect("a sheet view");
    serde_json::from_str(&value.value).unwrap()
}

fn click(endpoint: &mut VttEndpoint, projection: &str, card: &str, intent: &str, payload: serde_json::Value) -> IntentResult {
    let offer = endpoint.describe().projections.into_iter().find(|o| o.request.session.0 == projection).unwrap();
    let snap = endpoint.snapshot(offer.request).unwrap();
    let target = snap.scene.active_items_in_order().into_iter()
        .find(|(_, item)| snap.scene.tables.sources[item.source.0 as usize].as_ref().unwrap().id == card)
        .unwrap_or_else(|| panic!("no card {card} for {intent}")).0;
    let payload = if payload.is_null() { Vec::new() } else { chirograph::wire::encode(&payload).unwrap() };
    endpoint.invoke(IntentInvocation { session: snap.session, target, observed_epoch: snap.scene.epoch,
        observed_revision: snap.scene.revision, intent: intent.into(), payload }).unwrap()
}

fn done(endpoint: &mut VttEndpoint, projection: &str, card: &str, intent: &str, payload: serde_json::Value) {
    assert_eq!(click(endpoint, projection, card, intent, payload), IntentResult::Accepted, "{intent}");
}

fn state(host: &FamilyHost) -> State {
    host.read(|_, sections| State::read(sections).unwrap().unwrap()).unwrap()
}

fn note(host: &FamilyHost) -> String {
    state(host).log.last().unwrap().note.clone()
}

#[test]
fn a_ready_magus_and_a_creature_play_a_scene_and_a_season() {
    let a = admitted::admitted_table();
    founded(&a.world, every_book().unwrap());
    let (magus, beast) = (a.characters[1], a.characters[0]);
    let host = FamilyHost::new(SessionId([90; 16]), a.world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), a.dm, Seat::Dm).unwrap();
    let (card, other) = (format!("sheet:{magus}"), format!("sheet:{beast}"));
    done(&mut gm, SHEETS, &card, "vtt.ars-template", serde_json::json!({"template": "magus-flambeau", "name": "Ignatia"}));
    done(&mut gm, SHEETS, &other, "vtt.ars-creature", serde_json::json!({"creature": "wolf-lupus"}));
    let id = token(magus).unwrap();
    let foe = token(beast).unwrap();
    let sheet = state(&host).sheets[&id].clone();
    let spell = sheet.fields.keys().find_map(|k| k.strip_prefix("ars:spell:")).unwrap().to_owned();

    done(&mut gm, SHEETS, &card, &format!("vtt.ars-cast-{spell}"),
        serde_json::json!({"target": beast.to_string(), "aura": 10, "modifier": 40}));
    assert!(note(&host).contains("casts"), "{}", note(&host));
    done(&mut gm, SHEETS, &card, "vtt.ars-spontaneous", serde_json::json!({
        "technique": "creo", "form": "ignem", "effect": "light a candle", "fatiguing": true, "modifier": 20}));
    assert_eq!(state(&host).sheets[&id].int("ars:fatigue_lost"), Some(1), "{}", note(&host));
    done(&mut gm, SHEETS, &card, "vtt.ars-rest", serde_json::Value::Null);
    assert_eq!(state(&host).sheets[&id].int("ars:fatigue_lost"), Some(0));
    done(&mut gm, SHEETS, &card, "vtt.ars-roll",
        serde_json::json!({"characteristic": "per", "ability": "awareness", "ease": 6, "stressed": true}));
    assert!(note(&host).contains("rolls"), "{}", note(&host));
    done(&mut gm, SHEETS, &card, "vtt.ars-arm", serde_json::json!({"weapon": "staff"}));
    done(&mut gm, SHEETS, &card, "vtt.ars-attack",
        serde_json::json!({"weapon": "staff", "target": beast.to_string(), "modifier": 30}));
    let struck = state(&host);
    assert!(note(&host).contains("hits"), "{}", note(&host));
    assert!(struck.sheets[&foe].fields.keys().any(|k| k.starts_with("ars:wounds:") || k == "ars:dead"), "{}", note(&host));
    done(&mut gm, SHEETS, &card, "vtt.ars-note", serde_json::json!({"kind": "reputation", "name": "Hot-headed", "score": 2}));

    done(&mut gm, SHEETS, "ars-covenant", "vtt.ars-covenant-name",
        serde_json::json!({"name": "Semita", "year": 1220, "season": "Winter"}));
    done(&mut gm, SHEETS, "ars-covenant", "vtt.ars-member", serde_json::json!({"member": magus.to_string()}));
    done(&mut gm, SHEETS, "ars-covenant", "vtt.ars-vis", serde_json::json!({"art": "ignem", "pawns": 4}));
    let before = state(&host).sheets[&id].int("ars:xp:brawl").unwrap_or(0);
    done(&mut gm, SHEETS, &card, "vtt.ars-practice", serde_json::json!({"subject": "brawl"}));
    assert_ne!(click(&mut gm, SHEETS, &card, "vtt.ars-exposure", serde_json::json!({"subject": "brawl"})),
        IntentResult::Accepted, "one activity a season");
    done(&mut gm, TABLE, "roster", "vtt.roster-empty", serde_json::Value::Null);
    done(&mut gm, SHEETS, &card, "vtt.ars-propose-season", serde_json::Value::Null);
    let proposal = cards(&mut gm, TABLE).into_iter().find(|c| c.id.starts_with("proposal:")).unwrap().id;
    done(&mut gm, TABLE, &proposal, "vtt.advance", serde_json::Value::Null);
    done(&mut gm, SHEETS, &card, "vtt.ars-complete", serde_json::Value::Null);
    assert_eq!(state(&host).sheets[&id].int("ars:xp:brawl"), Some(before + 4));

    let shown = sheet_view(&mut gm, &card);
    assert!(shown.summary.starts_with("Magus of House Flambeau"), "{}", shown.summary);
    for title in ["Arts", "Abilities", "Spells", "Virtues and Flaws", "Personality and Reputation", "Arms and equipment"] {
        assert!(shown.groups.iter().any(|g| g.title == title), "{title}");
    }
    assert!(shown.groups.iter().flat_map(|g| &g.lines).any(|l| l.action.as_deref() == Some(&format!("vtt.ars-cast-{spell}"))));
    assert!(State::read(&host.world().save().unwrap().sections).unwrap().is_some());
}

#[test]
fn a_companion_is_drafted_from_the_whole_catalog() {
    let a = admitted::admitted_table();
    founded(&a.world, every_book().unwrap());
    let body = a.characters[1];
    let host = FamilyHost::new(SessionId([91; 16]), a.world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), a.dm, Seat::Dm).unwrap();
    let card = format!("sheet:{body}");
    done(&mut gm, SHEETS, &card, "vtt.sheet-create", serde_json::Value::Null);
    done(&mut gm, SHEETS, &card, "vtt.draft-companion", serde_json::Value::Null);
    let offered = cards(&mut gm, SHEETS).into_iter().find(|c| c.id == card).unwrap();
    assert!(offered.intents.iter().any(|i| i == "vtt.ars-pick"), "{:?}", offered.intents);
    assert!(offered.values.iter().any(|(intent, schema)| intent == "vtt.ars-pick" && schema.contains("Improved Characteristics")));
    done(&mut gm, SHEETS, &card, "vtt.ars-pick", serde_json::json!({"value": "wanderer"}));
    done(&mut gm, SHEETS, &card, "vtt.draft-done", serde_json::Value::Null);
    assert_eq!(state(&host).drafts[&token(body).unwrap()].choices.len(), 3);
}

#[test]
fn the_gm_searches_the_books_and_adds_them_after_founding() {
    let a = admitted::admitted_table();
    founded(&a.world, PackSet::bundled("ars5").unwrap());
    let host = FamilyHost::new(SessionId([92; 16]), a.world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), a.dm, Seat::Dm).unwrap();
    done(&mut gm, AUTHORING, "book-shelf", "vtt.ars-book-add", serde_json::json!({"book": "ars5-covenants"}));
    done(&mut gm, AUTHORING, "book-shelf", "vtt.ars-book-add", serde_json::json!({"book": "all"}));
    let set = host.read(|_, sections| isocosm_native::ruleset::pack_set(sections).unwrap()).unwrap();
    assert_eq!(set.packs.len(), every_book().unwrap().packs.len());
    done(&mut gm, AUTHORING, "book-shelf", "vtt.ars-book-search", serde_json::json!({"words": "covenfolk"}));
    let found = cards(&mut gm, AUTHORING);
    let hit = found.iter().find(|c| c.id.starts_with("book-hit:")).expect("a matching section").id.clone();
    done(&mut gm, AUTHORING, &hit, "vtt.book-keep", serde_json::Value::Null);
    assert!(cards(&mut gm, AUTHORING).iter().any(|c| c.id.starts_with("book-kept:")));
}
