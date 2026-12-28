use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest};
use cosmograph::Command;
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_files::{FILE_VALUE, FileNotice, pack, unpack};
use isocosm_core::table_map::{
    CHUNK_VALUE, Cell, MAP_VALUE, MapChunk, STRUCTURES_VALUE, Structure, TableMap,
};
use isocosm_core::table_story::{self as story, ENTRY_VALUE, EntryView};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::{MAP, STORY, VttEndpoint, vtt_payload};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const SHEETS: &str = "vtt:sheets";

struct Shown {
    snapshot: ProjectionSnapshot,
    cards: Vec<(String, PortableCardV1)>,
}

impl Shown {
    fn read(endpoint: &mut VttEndpoint, session: &str) -> Self {
        let offers = endpoint.describe().projections;
        let offer = offers.into_iter().find(|o| o.request.session.0 == session).unwrap();
        let snapshot = endpoint.snapshot(offer.request).unwrap();
        let mut cards = Vec::new();
        for (instance, item) in snapshot.scene.active_items_in_order() {
            let source = snapshot.scene.tables.sources[item.source.0 as usize].as_ref();
            let id = source.unwrap().id.clone();
            let offer = &snapshot.presentation.offers_for(instance).unwrap()[0];
            let request = ResourceRequest {
                session: snapshot.session.clone(),
                resource: offer.resource.clone(),
            };
            let bytes = endpoint.resource(request).unwrap().bytes;
            cards.push((id, serde_json::from_slice(&bytes).unwrap()));
        }
        Self { snapshot, cards }
    }

    fn values<'a>(&'a self, label: &'a str) -> impl Iterator<Item = &'a str> {
        self.cards
            .iter()
            .flat_map(|(_, card)| &card.values)
            .filter(move |value| value.label == label)
            .map(|value| value.value.as_str())
    }
}

fn act(endpoint: &mut VttEndpoint, session: &str, card: &str, intent: &str, payload: Value) -> IntentResult {
    let shown = Shown::read(endpoint, session);
    let scene = &shown.snapshot.scene;
    let target = scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, item)| {
            card.is_empty()
                || scene.tables.sources[item.source.0 as usize].as_ref().unwrap().id == card
        })
        .unwrap()
        .0;
    let bytes = if payload.is_null() { Vec::new() } else { payload.to_string().into_bytes() };
    endpoint
        .invoke(IntentInvocation {
            session: shown.snapshot.session.clone(),
            target,
            observed_epoch: scene.epoch,
            observed_revision: scene.revision,
            payload: vtt_payload(intent, &bytes).unwrap(),
            intent: intent.into(),
        })
        .unwrap()
}

fn done(endpoint: &mut VttEndpoint, intent: &str, payload: Value) {
    let result = act(endpoint, MAP, "", intent, payload.clone());
    assert_eq!(result, IntentResult::Accepted, "{intent} {payload}");
}

fn refused(endpoint: &mut VttEndpoint, intent: &str, payload: Value) {
    let result = act(endpoint, MAP, "", intent, payload.clone());
    assert!(matches!(result, IntentResult::Rejected { .. }), "{intent} {payload} {result:?}");
}

fn map_of(endpoint: &mut VttEndpoint) -> (TableMap, BTreeMap<Cell, u16>) {
    let shown = Shown::read(endpoint, MAP);
    let map = serde_json::from_str(shown.values(MAP_VALUE).next().unwrap()).unwrap();
    let mut cells = BTreeMap::new();
    for chunk in shown.values(CHUNK_VALUE) {
        let chunk: MapChunk = serde_json::from_str(chunk).unwrap();
        cells.extend(chunk.cells());
    }
    (map, cells)
}

fn saved(endpoint: &mut VttEndpoint) -> Vec<String> {
    let shown = Shown::read(endpoint, MAP);
    shown
        .values(STRUCTURES_VALUE)
        .flat_map(|text| serde_json::from_str::<Vec<Structure>>(text).unwrap())
        .map(|structure| structure.name)
        .collect()
}

fn seated(world: &World, player: u64) {
    let cut = world.cut().unwrap();
    let change = world.product_sections(cut, |session, sections| {
        let game = isocosm_native::native::bind_shared_player(session, sections["vtt"].clone(), player, true)?;
        let mut next = sections.clone();
        next.insert("vtt".into(), game);
        Ok(((), next))
    });
    change.unwrap();
}

struct Table {
    world: World,
    gm: VttEndpoint,
    site: u64,
    side: i64,
    floor: i64,
    stone: u16,
}

impl Table {
    fn new(edition: &str) -> Self {
        let blank = Blank {
            living: false,
            name: "Harrow Vale".into(),
            seed: 7,
            edition: PackSet::bundled(edition).unwrap(),
            regions: [2, 2],
            land: Land::Flat,
        };
        let founded = blank.found().unwrap();
        let host = founded.host;
        let world = World::with_sections(founded.session, founded.sections);
        let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
        let (map, cells) = map_of(&mut gm);
        let floor = cells.keys().next().unwrap()[1];
        let stone = map.materials.iter().position(|m| m == "build:stone-block").unwrap() as u16;
        Self { world, gm, site: map.site, side: map.side, floor, stone }
    }

    fn player(&self) -> (VttEndpoint, u64) {
        let joined = self.world.command(Command::Join).unwrap();
        let id: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
        seated(&self.world, id);
        let endpoint =
            VttEndpoint::for_table(&self.world, ParticipantHandle(id), Seat::Player).unwrap();
        (endpoint, id)
    }

    fn joined(&self, name: &str) -> (VttEndpoint, u64) {
        let (mut player, id) = self.player();
        done(&mut player, "vtt.map-join", json!({"name": name, "look": "knight"}));
        (player, id)
    }

    fn body(&mut self, name: &str) -> (u64, Cell) {
        let (map, _) = map_of(&mut self.gm);
        let person = map.people.iter().find(|p| p.name == name).unwrap();
        (person.body, person.at.unwrap())
    }

    fn fill(&self, site: u64, min: Cell, max: Cell) -> Value {
        json!({"site": site, "act": {"Brush": {
            "edit": {"op": {"Fill": self.stone}, "shape": {"Box": {"min": min, "max": max}}}}}})
    }
}

#[test]
fn a_player_adds_characters_only_where_their_own_can_see() {
    let mut table = Table::new("ars5");
    let (mut bo, bo_id) = table.joined("Bo");
    let (_, [x, y, z]) = table.body("Bo");
    let new = |name: &str, site: u64, at: Cell, tags: Value| {
        json!({"name": name, "site": site, "at": at, "tags": tags, "player": bo_id})
    };
    let site = table.site;
    let near = [x + 8, y, z];
    let ordinary = json!(["look:knight", "player-character"]);

    let elsewhere = (site + 1) % 4;
    refused(&mut bo, "vtt.map-add", new("Far", elsewhere, near, ordinary.clone()));
    let wall = table.fill(site, [x + 20, y, z - 20], [x + 21, y + 12, z + 20]);
    done(&mut table.gm, "vtt.map-build", wall);
    refused(&mut bo, "vtt.map-add", new("Hidden", site, [x + 30, y, z], ordinary.clone()));
    refused(&mut bo, "vtt.map-add", new("Boss", site, near, json!(["gm-only"])));
    let long = "n".repeat(65);
    refused(&mut bo, "vtt.map-add", new(&long, site, near, ordinary.clone()));
    refused(&mut table.gm, "vtt.map-add", json!({"name": long, "site": site, "at": near}));
    refused(&mut bo, "vtt.map-join", json!({"name": "Second"}));
    refused(&mut table.gm, "vtt.map-add", json!({"name": "Lost", "site": site, "at": [x, 90000, z]}));

    for n in 0..7 {
        let at = [x + 4, y, z - 14 + 4 * n];
        done(&mut bo, "vtt.map-add", new(&format!("Hound {n}"), site, at, ordinary.clone()));
    }
    refused(&mut bo, "vtt.map-add", new("Ninth", site, [x + 8, y, z + 8], ordinary));
    done(&mut table.gm, "vtt.map-add", json!({"name": "Extra", "site": site,
        "at": [x + 12, y, z], "player": bo_id}));
}

#[test]
fn a_player_with_no_character_arrives_with_the_others_wherever_they_ask_to_be() {
    let mut table = Table::new("ars5");
    let _ = table.joined("Bo");
    let (_, there) = table.body("Bo");
    let (mut cass, cass_id) = table.player();
    let asked = json!({"name": "Cass", "site": (table.site + 3) % 4, "at": [7, table.floor + 1, 7],
        "tags": ["player-character"], "player": cass_id});
    done(&mut cass, "vtt.map-add", asked);
    let (_, at) = table.body("Cass");
    assert!((0..3).all(|k| at[k].abs_diff(there[k]) <= 24), "{at:?} {there:?}");
}

#[test]
fn an_enormous_shape_is_refused_before_it_is_built() {
    let mut table = Table::new("ars5");
    let (mut bo, bo_id) = table.joined("Bo");
    let site = table.site;
    done(&mut table.gm, "vtt.map-builder", json!({"player": bo_id, "may": true, "site": site}));
    let tall = table.fill(site, [0, -9_000_000_000_000, 0], [1, 9_000_000_000_000, 1]);
    refused(&mut bo, "vtt.map-build", tall.clone());
    refused(&mut table.gm, "vtt.map-build", tall);
    let wide = table.fill(site, [0, 0, 0], [2047, 2047, 2047]);
    refused(&mut bo, "vtt.map-build", wide);
    let ball = json!({"site": site, "act": {"Lift": {"shape":
        {"Sphere": {"centre": [100, table.floor, 100], "radius": 900}}}}});
    refused(&mut table.gm, "vtt.map-build", ball);
    let prefab = json!({"site": site, "act": {"Spawn": {
        "content": {"size": [4_000_000_000u32, 4_000_000_000u32, 1], "bricks": []},
        "rotation": 0, "at": [10, table.floor + 1, 10]}}});
    let result = act(&mut table.gm, MAP, "", "vtt.map-build", prefab);
    assert!(!matches!(result, IntentResult::Accepted));
}

#[test]
fn building_into_a_neighbouring_region_needs_the_right_there_too() {
    let mut table = Table::new("ars5");
    let (mut bo, bo_id) = table.joined("Bo");
    let (site, side, y) = (table.site, table.side, table.floor + 1);
    let (map, _) = map_of(&mut table.gm);
    let slot = map.neighbours.iter().position(Option::is_some).unwrap();
    let across = match slot {
        0 => table.fill(site, [100, y, -3], [102, y + 2, 3]),
        1 => table.fill(site, [side - 3, y, 100], [side + 3, y + 2, 102]),
        2 => table.fill(site, [100, y, side - 3], [102, y + 2, side + 3]),
        _ => table.fill(site, [-3, y, 100], [3, y + 2, 102]),
    };
    let beyond = match slot {
        0 => table.fill(site, [100, y, -30], [102, y + 2, -20]),
        1 => table.fill(site, [side + 20, y, 100], [side + 30, y + 2, 102]),
        2 => table.fill(site, [100, y, side + 20], [102, y + 2, side + 30]),
        _ => table.fill(site, [-30, y, 100], [-20, y + 2, 102]),
    };
    done(&mut table.gm, "vtt.map-builder", json!({"player": bo_id, "may": true, "site": site}));
    refused(&mut bo, "vtt.map-build", across.clone());
    refused(&mut bo, "vtt.map-build", beyond);
    done(&mut table.gm, "vtt.map-builder", json!({"player": bo_id, "may": true}));
    done(&mut bo, "vtt.map-build", across);
}

#[test]
fn positions_far_outside_a_region_are_refused() {
    let mut table = Table::new("ars5");
    let (site, floor) = (table.site, table.floor);
    let huge = 9_000_000_000_000_i64;
    for at in [[10, huge, 10], [i64::MAX, floor, 10], [10, floor, i64::MIN]] {
        let gm = &mut table.gm;
        refused(gm, "vtt.map-land", json!({"site": site, "at": at, "radius": 12, "how": "Level", "step": 1}));
        refused(gm, "vtt.map-water", json!({"site": site, "at": at, "radius": 5, "depth": 2}));
        refused(gm, "vtt.map-place", json!({"site": site, "at": at, "what": {"Item": "Torch"}}));
    }
    done(&mut table.gm, "vtt.map-place",
        json!({"site": site, "at": [20, floor + 1, 20], "what": {"Item": "Torch"}}));
    let shown = Shown::read(&mut table.gm, MAP);
    let objects = shown.values(isocosm_core::table_map::OBJECTS_VALUE).next();
    let objects: Value = serde_json::from_str(objects.unwrap_or("[]")).unwrap();
    if let Some(id) = objects[0]["id"].as_u64() {
        refused(&mut table.gm, "vtt.map-object",
            json!({"site": site, "object": id, "change": {"Move": [i64::MAX, floor, 1]}}));
    }
}

#[test]
fn a_saved_copy_stays_with_the_gm_until_shared() {
    let mut table = Table::new("ars5");
    let (mut bo, bo_id) = table.joined("Bo");
    let (site, floor) = (table.site, table.floor);
    let (_, [x, _, z]) = table.body("Bo");
    let (min, max) = ([x + 6, floor + 1, z], [x + 9, floor + 3, z + 1]);
    let wall = table.fill(site, min, max);
    done(&mut table.gm, "vtt.map-build", wall);
    done(&mut table.gm, "vtt.map-keep", json!({"site": site, "name": "Vault", "min": min, "max": max}));
    done(&mut table.gm, "vtt.map-builder", json!({"player": bo_id, "may": true}));
    assert!(saved(&mut bo).is_empty());
    let put = json!({"site": site, "at": [x - 8, floor + 1, z], "what": {"Structure": "Vault"}});
    refused(&mut bo, "vtt.map-place", put.clone());
    refused(&mut bo, "vtt.map-forget", json!("Vault"));
    refused(&mut bo, "vtt.map-share-copy", json!({"name": "Vault", "shared": true}));
    done(&mut table.gm, "vtt.map-share-copy", json!({"name": "Vault", "shared": true}));
    assert_eq!(saved(&mut bo), ["Vault"]);
    done(&mut bo, "vtt.map-place", put);
    refused(&mut bo, "vtt.map-forget", json!("Vault"));
}

fn fighting() -> (Table, VttEndpoint, u64) {
    let mut table = Table::new("5e-srd");
    let (mut bo, _) = table.joined("Bo");
    let (body, _) = table.body("Bo");
    let site = table.site;
    let made = json!({"str": 16, "dex": 14, "armor_class": 15, "hit_points": 30, "speed": 30, "level": 3});
    let sheet = format!("sheet:{body}");
    let created = act(&mut bo, SHEETS, &sheet, "vtt.sheet-create", made);
    assert_eq!(created, IntentResult::Accepted);
    for (card, intent) in [
        (format!("encounter-site:{site}"), "vtt.encounter-start"),
        (format!("encounter-roster:{site}"), "vtt.encounter-confirm"),
    ] {
        let result = act(&mut table.gm, SHEETS, &card, intent, Value::Null);
        assert_eq!(result, IntentResult::Accepted, "{intent}");
    }
    (table, bo, body)
}

#[test]
fn a_player_cannot_set_their_character_aside_in_a_fight() {
    let (mut table, mut bo, body) = fighting();
    refused(&mut bo, "vtt.map-set-aside", json!(body));
    done(&mut table.gm, "vtt.map-set-aside", json!(body));
}

#[test]
fn a_gm_ends_a_players_turn_but_acts_for_them_only_with_their_yes() {
    let (mut table, mut bo, body) = fighting();
    let sheet = format!("sheet:{body}");
    let check = |endpoint: &mut VttEndpoint| {
        act(endpoint, SHEETS, &sheet, "vtt.check-stealth", Value::Null)
    };
    assert!(matches!(check(&mut table.gm), IntentResult::Rejected { .. }));
    assert_eq!(check(&mut bo), IntentResult::Accepted);
    let ended = act(&mut table.gm, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
    assert_eq!(ended, IntentResult::Accepted);
    let gm = map_of(&mut table.gm).0.me;
    done(&mut table.gm, "vtt.map-assign", json!({"body": body, "player": gm}));
    assert!(matches!(check(&mut table.gm), IntentResult::Rejected { .. }));
    done(&mut bo, "vtt.map-answer", json!({"body": body, "to": gm, "yes": true}));
    assert_eq!(check(&mut table.gm), IntentResult::Accepted);
    let left = Shown::read(&mut bo, SHEETS).snapshot.scene.tables.sources;
    assert!(left.iter().flatten().all(|source| source.id != sheet));
}

fn entries(endpoint: &mut VttEndpoint) -> Vec<EntryView> {
    let shown = Shown::read(endpoint, STORY);
    shown.values(ENTRY_VALUE).map(|text| serde_json::from_str(text).unwrap()).collect()
}

fn write(endpoint: &mut VttEndpoint, payload: Value) -> IntentResult {
    act(endpoint, STORY, "story", story::WRITE, payload)
}

#[test]
fn a_players_journal_is_bounded_and_keeps_its_text() {
    let mut table = Table::new("ars5");
    let (mut bo, _) = table.joined("Bo");
    for n in 0..100 {
        let entry = json!({"kind": "Note", "name": format!("n{n}")});
        assert_eq!(write(&mut bo, entry), IntentResult::Accepted, "{n}");
    }
    let extra = json!({"kind": "Note", "name": "one more"});
    assert!(matches!(write(&mut bo, extra.clone()), IntentResult::Rejected { .. }));
    assert_eq!(write(&mut table.gm, extra), IntentResult::Accepted);
    let first = entries(&mut bo).iter().find(|e| e.name == "n0").unwrap().id;
    let full = |letter: &str| json!({"id": first, "kind": "Note", "name": "n0", "text": letter.repeat(4000)});
    let mut kept = String::new();
    let mut stopped = false;
    for n in 0..700 {
        let letter = if n % 2 == 0 { "a" } else { "b" };
        match write(&mut bo, full(letter)) {
            IntentResult::Accepted => kept = letter.repeat(4000),
            _ => {
                stopped = true;
                break;
            },
        }
    }
    assert!(stopped, "rewriting one entry does not grow the campaign for ever");
    let held = entries(&mut bo);
    assert_eq!(held.iter().find(|e| e.id == first).unwrap().text, kept);
}

#[test]
fn a_file_brings_a_player_no_more_journal_than_they_may_write() {
    let mut table = Table::new("ars5");
    let (mut bo, _) = table.joined("Bo");
    let (body, _) = table.body("Bo");
    done(&mut bo, "vtt.file-save", json!({"Character": {"body": body}}));
    let shown = Shown::read(&mut bo, MAP);
    let notice = shown.values(FILE_VALUE).map(|text| serde_json::from_str(text).unwrap()).next();
    let Some(FileNotice::Ready { data, .. }) = notice else {
        panic!("no file was offered: {notice:?}");
    };
    let own: Value = serde_json::from_slice(&unpack(&data).unwrap()).unwrap();
    let with = |count: usize| {
        let mut file = own.clone();
        let entries: Vec<Value> =
            (0..count).map(|n| json!({"kind": "Note", "name": format!("n{n}")})).collect();
        file["asset"]["journal"] = json!({"entries": entries});
        let data = pack(&serde_json::to_vec(&file).unwrap());
        json!({"name": "Bo.isocosm", "data": data, "existing": "Update"})
    };
    let over = act(&mut bo, MAP, "", "vtt.file-bring", with(101));
    assert!(matches!(over, IntentResult::Rejected { .. }), "{over:?}");
    assert!(entries(&mut bo).is_empty(), "a refused file leaves nothing behind");
    done(&mut bo, "vtt.file-bring", with(100));
    assert_eq!(entries(&mut bo).len(), 100);
}
