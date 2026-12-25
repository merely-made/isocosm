#![cfg(feature = "endpoint")]

use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest};
use cosmograph::{Command, Execution};
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_campaign::{ItemId, ItemInstance};
use isocosm_core::table_files::{FILE_VALUE, FileNotice, pack, unpack};
use isocosm_core::table_map::{CHUNK_VALUE, MAP_VALUE, MapChunk, TableMap};
use isocosm_core::table_sheet::{FIGHT_VALUE, FightView, SHEET_VALUE, SheetView};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::portable::{Asset, CharacterFile, Envelope};
use isocosm_native::ruleset::{SECTION, State};
use isocosm_native::{MAP, SHEETS, VttEndpoint, vtt_payload};
use serde_json::{Value, json};

struct Card {
    id: String,
    card: PortableCardV1,
    actions: Vec<(String, String, String)>,
}

impl Card {
    fn value(&self, label: &str) -> Option<&str> {
        self.card.values.iter().find(|v| v.label == label).map(|v| v.value.as_str())
    }

    fn offers(&self, intent: &str) -> bool {
        self.actions.iter().any(|a| a.0 == intent)
    }

    fn labelled(&self, label: &str) -> Option<&str> {
        self.actions.iter().find(|a| a.1 == label).map(|a| a.0.as_str())
    }

    fn schema(&self, intent: &str) -> Value {
        let found = self.actions.iter().find(|a| a.0 == intent).unwrap_or_else(|| {
            panic!("no {intent} in {:?} {:?}", self.actions.iter().map(|a| &a.0).collect::<Vec<_>>(), self.card.values)
        });
        serde_json::from_str(&found.2).unwrap()
    }
}

struct Shown {
    snapshot: ProjectionSnapshot,
    cards: Vec<Card>,
}

impl Shown {
    fn read(endpoint: &mut VttEndpoint, session: &str) -> Self {
        let offers = endpoint.describe().projections;
        let offer = offers.into_iter().find(|o| o.request.session.0 == session).unwrap();
        let snapshot = endpoint.snapshot(offer.request).unwrap();
        let mut cards = Vec::new();
        for (instance, item) in snapshot.scene.active_items_in_order() {
            let id = snapshot.scene.tables.sources[item.source.0 as usize].as_ref().unwrap().id.clone();
            let offer = &snapshot.presentation.offers_for(instance).unwrap()[0];
            let request = ResourceRequest { session: snapshot.session.clone(), resource: offer.resource.clone() };
            let card = serde_json::from_slice(&endpoint.resource(request).unwrap().bytes).unwrap();
            let actions = offer.semantics.actions.iter()
                .map(|a| (a.intent.0.clone(), a.label.clone(), a.payload_schema.clone()))
                .collect();
            cards.push(Card { id, card, actions });
        }
        Self { snapshot, cards }
    }

    fn card(&self, id: &str) -> &Card {
        self.cards.iter().find(|c| c.id == id).unwrap_or_else(|| {
            panic!("no card {id} in {:?}", self.cards.iter().map(|c| &c.id).collect::<Vec<_>>())
        })
    }
}

fn invoke(endpoint: &mut VttEndpoint, session: &str, card: &str, intent: &str, payload: Value) -> IntentResult {
    let shown = Shown::read(endpoint, session);
    let target = shown.snapshot.scene.active_items_in_order().into_iter()
        .find(|(_, item)| {
            session == MAP
                || shown.snapshot.scene.tables.sources[item.source.0 as usize].as_ref().unwrap().id == card
        })
        .unwrap_or_else(|| panic!("no card {card}"))
        .0;
    let bytes = if payload.is_null() { Vec::new() } else { payload.to_string().into_bytes() };
    endpoint
        .invoke(IntentInvocation {
            session: shown.snapshot.session.clone(),
            target,
            observed_epoch: shown.snapshot.scene.epoch,
            observed_revision: shown.snapshot.scene.revision,
            payload: vtt_payload(intent, &bytes).unwrap(),
            intent: intent.into(),
        })
        .unwrap()
}

fn done(endpoint: &mut VttEndpoint, session: &str, card: &str, intent: &str, payload: Value) {
    let result = invoke(endpoint, session, card, intent, payload);
    assert_eq!(result, IntentResult::Accepted, "{card} {intent}");
}

struct Table {
    world: World,
    gm: VttEndpoint,
    player: VttEndpoint,
    host: u64,
    guest: u64,
    site: u64,
    floor: i64,
    hero: u64,
}

impl Table {
    fn blank(edition: &str) -> Self {
        Self::founded(PackSet::bundled(edition).unwrap())
    }

    fn founded(edition: PackSet) -> Self {
        let blank = Blank {
            name: "Harrow Vale".into(),
            seed: 11,
            edition,
            regions: [2, 2],
            land: Land::Flat,
        };
        let founded = blank.found().unwrap();
        let host = founded.host;
        let world = World::with_sections(founded.session, founded.sections);
        let joined = world.command(Command::Join).unwrap();
        let guest: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
        let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
        let player = VttEndpoint::for_table(&world, ParticipantHandle(guest), Seat::Player).unwrap();
        let (map, floor) = ground(&mut gm);
        let hero = json!({"name": "Ada Fen", "site": map.site, "at": [O + 61, floor + 1, O + 61], "player": guest});
        done(&mut gm, MAP, "", "vtt.map-add", hero);
        let mut table = Self { world, gm, player, host, guest, site: map.site, floor, hero: 0 };
        table.hero = table.body("Ada Fen");
        table
    }

    fn body(&mut self, name: &str) -> u64 {
        ground(&mut self.gm).0.people.iter().find(|p| p.name == name).unwrap().body
    }

    fn add(&mut self, name: &str, x: i64, z: i64) -> u64 {
        let new = json!({"name": name, "site": self.site, "at": [O + x, self.floor + 1, O + z]});
        done(&mut self.gm, MAP, "", "vtt.map-add", new);
        self.body(name)
    }

    fn wall(&mut self) {
        let stone = ground(&mut self.gm).0.materials.iter().position(|m| m == "build:stone-block").unwrap();
        let floor = self.floor;
        let wall = json!({"site": self.site, "act": {"Brush": {"edit": {"op": {"Fill": stone},
            "shape": {"Box": {"min": [O + 65, floor + 1, O + 30], "max": [O + 66, floor + 14, O + 100]}}}}}});
        done(&mut self.gm, MAP, "", "vtt.map-build", wall);
    }

    fn state(&self) -> State {
        self.world.read_sections(|_, sections| State::read(sections).unwrap().unwrap()).unwrap()
    }

    fn sheet(&self, body: u64) -> isocosm_core::SheetData {
        self.state().sheets[&isocosm_core::TokenId(u32::try_from(body).unwrap())].clone()
    }

    fn things(&self, body: u64) -> usize {
        self.state().inventories.get(&isocosm_core::TokenId(u32::try_from(body).unwrap()))
            .map_or(0, |inventory| inventory.items.len())
    }

    fn player_card(&mut self, id: &str) -> Card {
        let mut shown = Shown::read(&mut self.player, SHEETS);
        let at = shown.cards.iter().position(|card| card.id == id).unwrap();
        shown.cards.swap_remove(at)
    }

    fn gm_card(&mut self, id: &str) -> Card {
        let mut shown = Shown::read(&mut self.gm, SHEETS);
        let at = shown.cards.iter().position(|card| card.id == id).unwrap();
        shown.cards.swap_remove(at)
    }

    fn results(&mut self) -> Vec<String> {
        Shown::read(&mut self.player, SHEETS).cards.iter()
            .filter_map(|card| card.value("Result").map(str::to_owned)).collect()
    }

    fn save(&mut self) -> CharacterFile {
        done(&mut self.player, MAP, "", "vtt.file-save", json!({"Character": {"body": self.hero}}));
        let Some(FileNotice::Ready { data, .. }) = notice(&mut self.player) else { panic!("nothing was saved") };
        match Envelope::read(&unpack(&data).unwrap()).unwrap().asset {
            Asset::Character(file) => *file,
            other => panic!("not a character: {other:?}"),
        }
    }

    fn bring(&mut self, file: CharacterFile) -> IntentResult {
        let bytes = Envelope::new(Asset::Character(Box::new(file))).write().unwrap();
        let bring = json!({"name": "Ada Fen.isocosm", "data": pack(&bytes), "existing": "Update"});
        invoke(&mut self.player, MAP, "", "vtt.file-bring", bring)
    }
}

const O: i64 = isocosm_native::founding::REGION_SIDE as i64 / 2 - 64;

fn notice(endpoint: &mut VttEndpoint) -> Option<FileNotice> {
    Shown::read(endpoint, MAP).cards.iter().find_map(|card| card.value(FILE_VALUE))
        .map(|text| serde_json::from_str(text).unwrap())
}

fn refusal(result: IntentResult) -> String {
    match result {
        IntentResult::Rejected { reason, .. } => reason,
        other => panic!("not refused: {other:?}"),
    }
}

fn targets(card: &Card, intent: &str, field: &str) -> Vec<String> {
    card.schema(intent)["properties"][field]["x-labels"].as_array().unwrap().iter()
        .map(|label| label.as_str().unwrap().to_owned()).collect()
}

fn ground(gm: &mut VttEndpoint) -> (TableMap, i64) {
    let shown = Shown::read(gm, MAP);
    let mut map = None;
    let mut floor = None;
    for card in &shown.cards {
        for value in &card.card.values {
            if value.label == MAP_VALUE {
                map = Some(serde_json::from_str::<TableMap>(&value.value).unwrap());
            } else if value.label == CHUNK_VALUE {
                let chunk: MapChunk = serde_json::from_str(&value.value).unwrap();
                floor = floor.or_else(|| chunk.cells().next().map(|(at, _)| at[1]));
            }
        }
    }
    (map.unwrap(), floor.unwrap())
}

fn skirmish() -> (Table, u64, u64) {
    let mut table = Table::blank("5e-srd");
    let near = table.add("Moss", 61, 66);
    let hidden = table.add("Grub", 70, 61);
    table.wall();
    let hero = format!("sheet:{}", table.hero);
    done(&mut table.player, SHEETS, &hero, "vtt.sheet-create", json!({"str": 14, "hit_points": 20}));
    for body in [near, hidden] {
        done(&mut table.gm, SHEETS, &format!("sheet:{body}"), "vtt.sheet-creature", json!({"creature": "goblin"}));
    }
    (table, near, hidden)
}

#[test]
fn a_dnd_player_is_offered_only_those_their_character_can_see() {
    let (mut table, _, hidden) = skirmish();
    let hero = table.hero;
    let id = format!("sheet:{hero}");
    let card = table.player_card(&id);
    let strike = card.labelled("Attack with Unarmed strike").unwrap_or_else(|| {
        panic!("no strike in {:?} {:?}", card.actions.iter().map(|a| &a.1).collect::<Vec<_>>(), card.card.values)
    }).to_owned();
    assert_eq!(targets(&card, &strike, "target"), ["Moss"]);

    let choose = format!("pf2e-encounter-site:{}", table.site);
    done(&mut table.gm, SHEETS, &choose, "vtt.pf2e-start-encounter", Value::Null);
    let roster = format!("pf2e-encounter-roster:{}", table.site);
    done(&mut table.gm, SHEETS, &roster, "vtt.pf2e-confirm-encounter", Value::Null);
    for _ in 0..4 {
        if table.state().encounter.unwrap().current().unwrap().token == u32::try_from(hero).unwrap() {
            break;
        }
        done(&mut table.gm, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
    }

    let fight_card = table.player_card("fight-table");
    let fight: FightView = serde_json::from_str(fight_card.value(FIGHT_VALUE).unwrap()).unwrap();
    assert_eq!(fight.order.len(), 3);
    let unseen = fight.order.iter().find(|turn| turn.name == "Someone unseen").unwrap();
    assert_eq!((unseen.score, unseen.left.as_str(), unseen.down), (0, "", false));
    assert!(unseen.body != hidden);
    assert!(fight_card.card.values.iter().all(|v| !v.label.contains("Grub") && !v.value.contains("Grub")));
    assert!(table.gm_card("fight-table").card.values.iter().any(|v| v.label.contains("Grub")));

    let card = table.player_card(&id);
    assert_eq!(targets(&card, "vtt.turn-help", "ally"), ["Moss"]);
    let strike = card.labelled("Attack with Unarmed strike").unwrap().to_owned();
    let forged = invoke(&mut table.player, SHEETS, &id, &strike, json!({"target": hidden.to_string()}));
    assert_eq!(refusal(forged), "you cannot see them");
    let forged = invoke(&mut table.player, SHEETS, &id, "vtt.turn-help", json!({"ally": hidden.to_string()}));
    assert_eq!(refusal(forged), "you cannot see them");
}

#[test]
fn a_gm_check_for_a_hidden_creature_stays_out_of_the_player_log() {
    let (mut table, near, hidden) = skirmish();
    done(&mut table.gm, SHEETS, &format!("sheet:{hidden}"), "vtt.check-stealth", Value::Null);
    done(&mut table.gm, SHEETS, &format!("sheet:{hidden}"), "vtt.lean-roll",
        json!({"check": "perception", "roll": "advantage"}));
    done(&mut table.gm, SHEETS, &format!("sheet:{near}"), "vtt.check-stealth", Value::Null);
    done(&mut table.gm, SHEETS, "dice", "vtt.roll-dice", json!({"dice": "1d6"}));
    let results = table.results();
    assert!(results.iter().all(|note| !note.contains("Grub")), "{results:?}");
    assert!(results.iter().any(|note| note.starts_with("Moss rolls a Stealth check")), "{results:?}");
    assert!(results.iter().any(|note| note.contains("rolls 1d6")), "{results:?}");
}

#[test]
fn an_ars_player_is_offered_only_those_their_character_can_see() {
    let supplements = std::collections::BTreeSet::from(["ars5-open-catalog".to_owned()]);
    let mut table = Table::founded(PackSet::with_supplements("ars5", &supplements).unwrap());
    let near = table.add("Moss", 61, 66);
    let hidden = table.add("Grub", 70, 61);
    table.wall();
    let id = format!("sheet:{}", table.hero);
    let ready = table.player_card(&id).schema("vtt.ars-template")["properties"]["template"]["enum"][0].clone();
    done(&mut table.player, SHEETS, &id, "vtt.ars-template", json!({"template": ready}));
    for body in [near, hidden] {
        let other = format!("sheet:{body}");
        let beast = table.gm_card(&other).schema("vtt.ars-creature")["properties"]["creature"]["enum"][0].clone();
        done(&mut table.gm, SHEETS, &other, "vtt.ars-creature", json!({"creature": beast}));
    }
    let card = table.player_card(&id);
    let names = targets(&card, "vtt.ars-attack", "target");
    assert_eq!(names.len(), 1, "{names:?}");
    let weapon = card.schema("vtt.ars-attack")["properties"]["weapon"]["enum"][0].clone();
    let forged = invoke(&mut table.player, SHEETS, &id, "vtt.ars-attack",
        json!({"weapon": weapon, "target": hidden.to_string()}));
    assert_eq!(refusal(forged), "you cannot see them");
}

#[test]
fn a_teachers_season_is_theirs_to_give() {
    let supplements = std::collections::BTreeSet::from(["ars5-open-catalog".to_owned()]);
    let mut table = Table::founded(PackSet::with_supplements("ars5", &supplements).unwrap());
    let (pupil, other, master) = (table.add("Moss", 63, 63), table.add("Grub", 59, 63), table.hero);
    let [pupil_card, other_card, master_card] = [pupil, other, master].map(|body| format!("sheet:{body}"));
    let ready = table.player_card(&master_card).schema("vtt.ars-template")["properties"]["template"]["enum"].clone();
    done(&mut table.player, SHEETS, &master_card, "vtt.ars-template", json!({"template": ready[0]}));
    for card in [&pupil_card, &other_card] {
        done(&mut table.gm, SHEETS, card, "vtt.ars-template", json!({"template": ready[1]}));
    }
    let train = table.gm_card(&pupil_card);
    assert_eq!(targets(&train, "vtt.ars-train", "teacher"), ["Grub"]);
    let (taught, learning) = (table.sheet(master), table.sheet(pupil));
    let score = |sheet: &isocosm_core::SheetData, id: &str| sheet.int(&format!("ars:{id}")).unwrap_or(0);
    let known = train.schema("vtt.ars-train")["properties"]["subject"]["enum"].clone();
    let subject = known.as_array().unwrap().iter().map(|id| id.as_str().unwrap())
        .find(|id| score(&taught, id) >= 2 && score(&taught, id) > score(&learning, id)).unwrap();
    let ask = json!({"subject": subject, "teacher": master.to_string()});

    let unasked = invoke(&mut table.gm, SHEETS, &pupil_card, "vtt.ars-train", ask.clone());
    assert_eq!(refusal(unasked), "their player has not offered to teach this season");
    assert!(table.player_card(&master_card).offers("vtt.ars-practice"), "their season is still their own");

    done(&mut table.player, SHEETS, &master_card, "vtt.ars-teach", Value::Null);
    assert!(!table.player_card(&master_card).offers("vtt.ars-practice"));
    done(&mut table.player, SHEETS, &master_card, "vtt.ars-teach", Value::Null);
    assert!(table.player_card(&master_card).offers("vtt.ars-practice"), "an offer can be taken back");

    done(&mut table.player, SHEETS, &master_card, "vtt.ars-teach", Value::Null);
    done(&mut table.gm, SHEETS, &pupil_card, "vtt.ars-train", ask);
    assert!(!table.player_card(&master_card).offers("vtt.ars-teach"), "a teacher with a pupil is busy");
    assert!(!table.gm_card(&other_card).offers("vtt.ars-train"), "nobody is left to teach a second pupil");
}

fn played() -> Table {
    let mut table = Table::blank("5e-srd");
    let id = format!("sheet:{}", table.hero);
    done(&mut table.player, SHEETS, &id, "vtt.sheet-create", json!({"hit_points": 20}));
    done(&mut table.gm, SHEETS, &id, "vtt.sheet-item", json!({"item": "longsword"}));
    table
}

fn inflated(table: &mut Table) -> CharacterFile {
    let mut file = table.save();
    let sheet = &mut file.sheet.as_mut().unwrap().sheet;
    sheet.set_int("hp_max", 500);
    sheet.set_int("hp_current", 500);
    let items = &mut file.inventory.as_mut().unwrap().inventory.items;
    let mut extra: ItemInstance = items.values().next().unwrap().clone();
    extra.id = ItemId("another".into());
    extra.quantity = 7;
    items.insert(extra.id.clone(), extra);
    file
}

const ACCEPT: &str = "vtt.file-accept";
const TURN_DOWN: &str = "vtt.file-turn-down";

#[test]
fn a_players_changed_sheet_waits_for_the_gm_and_survives_a_restart() {
    let mut table = played();
    let (hero, id) = (table.hero, format!("sheet:{}", table.hero));

    let same = table.save();
    assert_eq!(table.bring(same), IntentResult::Accepted);
    assert!(!table.gm_card(&id).offers(ACCEPT), "an unchanged file has nothing to ask");

    let file = inflated(&mut table);
    assert_eq!(table.bring(file.clone()), IntentResult::Accepted);
    assert_eq!((table.sheet(hero).int("hp_max"), table.things(hero)), (Some(20), 1));
    let Some(FileNotice::Done { words, .. }) = notice(&mut table.player) else { panic!("no notice") };
    assert!(words.contains("waiting for the GM"), "{words}");
    let mine = table.player_card(&id);
    assert!(!mine.offers(ACCEPT) && !mine.offers(TURN_DOWN));
    assert_eq!(mine.value("From their file"), Some("waiting for the GM"));
    let view: SheetView = serde_json::from_str(mine.value(SHEET_VALUE).unwrap()).unwrap();
    assert!(view.notes.iter().any(|note| note.contains("waiting for the GM")));
    let forced = invoke(&mut table.player, SHEETS, &id, ACCEPT, Value::Null);
    assert!(matches!(forced, IntentResult::Rejected { .. }));

    done(&mut table.gm, SHEETS, &id, TURN_DOWN, Value::Null);
    assert_eq!((table.sheet(hero).int("hp_max"), table.things(hero)), (Some(20), 1));
    assert!(!table.gm_card(&id).offers(ACCEPT));

    assert_eq!(table.bring(file), IntentResult::Accepted);
    let saved = table.world.save().unwrap();
    let world = World::resume(saved, Execution::Grouped).unwrap();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(table.host), Seat::Dm).unwrap();
    table.player = VttEndpoint::for_table(&world, ParticipantHandle(table.guest), Seat::Player).unwrap();
    done(&mut gm, SHEETS, &id, ACCEPT, Value::Null);
    table.world = world;
    table.gm = gm;
    assert_eq!((table.sheet(hero).int("hp_max"), table.things(hero)), (Some(500), 2));
    assert!(!table.gm_card(&id).offers(ACCEPT));
}

#[test]
fn items_a_player_brings_onto_their_own_character_wait_for_the_gm() {
    let mut table = played();
    let (hero, id) = (table.hero, format!("sheet:{}", table.hero));
    done(&mut table.player, MAP, "", "vtt.file-save", json!({"Items": {"body": hero}}));
    let Some(FileNotice::Ready { data, .. }) = notice(&mut table.player) else { panic!("nothing was saved") };
    let bring = json!({"name": "i.isocosm", "data": data, "onto": hero});
    done(&mut table.player, MAP, "", "vtt.file-bring", bring.clone());
    assert_eq!(table.things(hero), 1);
    done(&mut table.gm, SHEETS, &id, ACCEPT, Value::Null);
    assert_eq!(table.things(hero), 2);
    done(&mut table.gm, MAP, "", "vtt.file-bring", bring);
    assert_eq!(table.things(hero), 3);
}

#[test]
fn a_file_with_absurd_numbers_is_refused() {
    let mut table = played();
    let file = table.save();
    let before = table.state();
    for (key, value) in [("prof", i64::MAX), ("speed", i64::MAX), ("str", 31), ("hp_max", 2001), ("new", i64::MIN)] {
        let mut bad = file.clone();
        bad.sheet.as_mut().unwrap().sheet.set_int(key, value);
        assert_eq!(refusal(table.bring(bad)), "a number in that file is out of range", "{key}");
    }
    let mut bad = file.clone();
    bad.inventory.as_mut().unwrap().inventory.items.values_mut().next().unwrap().quantity = u32::MAX;
    assert_eq!(refusal(table.bring(bad)), "a number in that file is out of range");
    let mut bad = file;
    let items = bad.inventory.as_mut().unwrap();
    let held = items.inventory.items.keys().next().unwrap().clone();
    items.weapon_damage.insert(held, "2000000000+2000000000".into());
    assert_eq!(refusal(table.bring(bad)), "the dice on a weapon in that file cannot be rolled");
    assert_eq!(table.state(), before);
}

#[test]
fn a_campaign_already_holding_absurd_numbers_opens() {
    let mut table = played();
    let hero = table.hero;
    let mut state = table.state();
    let sheet = state.sheets.get_mut(&isocosm_core::TokenId(u32::try_from(hero).unwrap())).unwrap();
    for key in ["prof", "speed", "str", "dex", "ac", "con_save_bonus", "hp_current", "hp_max"] {
        sheet.set_int(key, i64::MAX);
    }
    table.world.put_section(SECTION, serde_json::to_vec(&state).unwrap()).unwrap();
    let card = table.gm_card(&format!("sheet:{hero}"));
    assert!(card.value(SHEET_VALUE).is_some());
}
