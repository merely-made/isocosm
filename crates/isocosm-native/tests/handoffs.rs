use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest};
use cosmograph::Command;
use cosmograph_host::world::World;
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::TokenId;
use isocosm_core::table_files::{FILE_VALUE, FileNotice, unpack};
use isocosm_core::table_map::{CHUNK_VALUE, MAP_VALUE, MapChunk, MapPerson, TableMap};
use isocosm_core::table_story::{ENTRY_VALUE, EntryView};
use isocosm_native::founding::{Blank, Land, PackSet, REGION_SIDE};
use isocosm_native::native::{bind_shared_player, handoff::put_all_down};
use isocosm_native::portable::{Asset, CharacterFile, Envelope};
use isocosm_native::ruleset::{self, Action, Deed, State};
use isocosm_native::{MAP, SHEETS, STORY, VttEndpoint, vtt_payload};
use serde_json::{Value, json};

const O: i64 = REGION_SIDE as i64 / 2;

struct Shown {
    snapshot: ProjectionSnapshot,
    cards: Vec<(String, PortableCardV1)>,
}

fn read(endpoint: &mut VttEndpoint, session: &str) -> Shown {
    let offers = endpoint.describe().projections;
    let offer = offers.into_iter().find(|o| o.request.session.0 == session).unwrap();
    let snapshot = endpoint.snapshot(offer.request).unwrap();
    let mut cards = Vec::new();
    for (instance, item) in snapshot.scene.active_items_in_order() {
        let source = snapshot.scene.tables.sources[item.source.0 as usize].as_ref();
        let id = source.unwrap().id.clone();
        let offer = &snapshot.presentation.offers_for(instance).unwrap()[0];
        let session = snapshot.session.clone();
        let request = ResourceRequest { session, resource: offer.resource.clone() };
        let bytes = endpoint.resource(request).unwrap().bytes;
        cards.push((id, serde_json::from_slice(&bytes).unwrap()));
    }
    Shown { snapshot, cards }
}

impl Shown {
    fn values<'a>(&'a self, label: &'a str) -> impl Iterator<Item = &'a str> {
        let values = self.cards.iter().flat_map(|(_, card)| &card.values);
        values.filter(move |value| value.label == label).map(|value| value.value.as_str())
    }
}

fn on(endpoint: &mut VttEndpoint, session: &str, card: &str, intent: &str, payload: Value) -> IntentResult {
    let shown = read(endpoint, session);
    let scene = &shown.snapshot.scene;
    let source = |item: u32| scene.tables.sources[item as usize].as_ref().unwrap().id.clone();
    let found = scene.active_items_in_order().into_iter()
        .find(|(_, item)| card.is_empty() || source(item.source.0) == card);
    let Some((target, _)) = found else { panic!("no card {card}") };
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
    let result = on(endpoint, MAP, "", intent, payload.clone());
    assert_eq!(result, IntentResult::Accepted, "{intent} {payload}");
}

fn refused(endpoint: &mut VttEndpoint, intent: &str, payload: Value) -> String {
    match on(endpoint, MAP, "", intent, payload) {
        IntentResult::Rejected { reason, .. } => reason,
        other => panic!("{intent} was not refused: {other:?}"),
    }
}

fn sheets(endpoint: &mut VttEndpoint, card: &str, intent: &str, payload: Value) {
    let result = on(endpoint, SHEETS, card, intent, payload);
    assert_eq!(result, IntentResult::Accepted, "{card} {intent}");
}

fn map(endpoint: &mut VttEndpoint) -> TableMap {
    serde_json::from_str(read(endpoint, MAP).values(MAP_VALUE).next().unwrap()).unwrap()
}

fn entries(endpoint: &mut VttEndpoint) -> Vec<EntryView> {
    let shown = read(endpoint, STORY);
    shown.values(ENTRY_VALUE).map(|text| serde_json::from_str(text).unwrap()).collect()
}

fn token(body: u64) -> TokenId {
    TokenId(u32::try_from(body).unwrap())
}

struct Table {
    world: World,
    gm: VttEndpoint,
    bo: VttEndpoint,
    host: u64,
    player: u64,
    site: u64,
    floor: i64,
    ada: u64,
}

impl Table {
    fn new() -> Self {
        let blank = Blank {
            living: false,
            name: "Harrow Vale".into(),
            seed: 7,
            edition: PackSet::bundled("5e-srd").unwrap(),
            regions: [2, 2],
            land: Land::Flat,
        };
        let founded = blank.found().unwrap();
        let host = founded.host;
        let world = World::with_sections(founded.session, founded.sections);
        let joined = world.command(Command::Join).unwrap();
        let player: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
        let cut = world.cut().unwrap();
        let bound = world.product_sections(cut, |session, sections| {
            let mut next = sections.clone();
            next.insert("vtt".into(), bind_shared_player(session, sections["vtt"].clone(), player, true)?);
            Ok(((), next))
        });
        bound.unwrap();
        let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
        let mut bo = VttEndpoint::for_table(&world, ParticipantHandle(player), Seat::Player).unwrap();
        let shown = read(&mut gm, MAP);
        let chunk: MapChunk = serde_json::from_str(shown.values(CHUNK_VALUE).next().unwrap()).unwrap();
        let floor = chunk.cells().next().unwrap().0[1];
        let site = map(&mut gm).site;
        done(&mut gm, "vtt.map-add", json!({"name": "Ada", "site": site, "at": [O, floor + 1, O], "player": player}));
        let ada = map(&mut gm).people[0].body;
        let sheet = json!({"str": 16, "dex": 14, "armor_class": 15, "hit_points": 30, "speed": 30, "level": 3});
        sheets(&mut bo, &format!("sheet:{ada}"), "vtt.sheet-create", sheet);
        Self { world, gm, bo, host, player, site, floor, ada }
    }

    fn person(&mut self, body: u64) -> MapPerson {
        map(&mut self.gm).people.into_iter().find(|person| person.body == body).unwrap()
    }

    fn state(&self) -> State {
        self.world.read_sections(|_, sections| State::read(sections).unwrap().unwrap()).unwrap()
    }

    fn hp(&self, body: u64) -> i64 {
        self.state().sheets[&token(body)].int("hp_current").unwrap()
    }

    fn copy(&mut self) -> u64 {
        let body = self.ada;
        done(&mut self.gm, "vtt.map-copy", json!({"body": body}));
        self.person(body).copy.unwrap().body
    }

    fn walk(&mut self, body: u64, x: i64) {
        let at = [O + x, self.floor + 1, O];
        done(&mut self.gm, "vtt.map-move", json!({"body": body, "at": at}));
    }

    fn save(&mut self, body: u64) -> CharacterFile {
        done(&mut self.gm, "vtt.file-save", json!({"Character": {"body": body}}));
        let shown = read(&mut self.gm, MAP);
        let notice = serde_json::from_str(shown.values(FILE_VALUE).next().unwrap()).unwrap();
        let FileNotice::Ready { data, .. } = notice else { panic!("nothing was saved: {notice:?}") };
        match Envelope::read(&unpack(&data).unwrap()).unwrap().asset {
            Asset::Character(file) => *file,
            other => panic!("not a character: {other:?}"),
        }
    }

    fn wound(&mut self, body: u64, hp: i64) {
        let card = format!("sheet:{body}");
        sheets(&mut self.gm, &card, "vtt.sheet-edit", json!({"hit_points": hp}));
    }

    fn check(&mut self, body: u64) -> bool {
        let card = format!("sheet:{body}");
        on(&mut self.gm, SHEETS, &card, "vtt.check-stealth", Value::Null) == IntentResult::Accepted
    }

    fn seat(&self, player: u64, bound: bool) {
        let cut = self.world.cut().unwrap();
        let change = self.world.product_sections(cut, |session, sections| {
            let mut game = bind_shared_player(session, sections["vtt"].clone(), player, bound)?;
            if !bound {
                game = put_all_down(session, game, player)?;
            }
            let mut next = sections.clone();
            next.insert("vtt".into(), game);
            Ok(((), next))
        });
        change.unwrap();
    }

    fn act(&self, action: &Action) -> Result<(), String> {
        let cut = self.world.cut().unwrap();
        self.world.product_sections(cut, |session, sections| {
            let access = OrdinaryAccess {
                participant: ParticipantHandle(self.host),
                seat: Seat::Dm,
                subject: session.sim.observer(self.host, None)?.map(EntityHandle),
            };
            let mut next = sections.clone();
            ruleset::apply(session, &mut next, access, action, b"")?;
            Ok(((), next))
        })
    }

    fn fight(&mut self) {
        for (card, intent) in [
            ("encounter-site", "vtt.encounter-start"),
            ("encounter-roster", "vtt.encounter-confirm"),
        ] {
            let card = format!("{card}:{}", self.site);
            sheets(&mut self.gm, &card, intent, Value::Null);
        }
    }
}

#[test]
fn a_gm_plays_someones_character_only_while_their_player_lets_them() {
    let mut table = Table::new();
    let ada = table.ada;
    assert!(!table.check(ada));
    refused(&mut table.gm, "vtt.map-lend", json!({"body": ada, "lend": true}));
    done(&mut table.bo, "vtt.map-lend", json!({"body": ada, "lend": true}));
    assert!(table.person(ada).lent);
    assert!(table.check(ada));
    assert_eq!(table.person(ada).players, [table.player], "they are still the player's");
    refused(&mut table.gm, "vtt.map-copy", json!({"body": ada}));
    done(&mut table.bo, "vtt.map-lend", json!({"body": ada, "lend": false}));
    assert!(!table.check(ada));
}

#[test]
fn taking_a_character_over_waits_for_their_player() {
    let mut table = Table::new();
    let (ada, host, player) = (table.ada, table.host, table.player);
    done(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": host}));
    assert_eq!(table.person(ada).players, [player]);
    let ask = map(&mut table.bo).people[0].ask.clone().unwrap();
    assert_eq!(ask.to, Some(host));
    refused(&mut table.gm, "vtt.map-answer", json!({"body": ada, "to": host, "yes": true}));
    done(&mut table.bo, "vtt.map-answer", json!({"body": ada, "to": host, "yes": false}));
    assert_eq!(table.person(ada).ask, None);

    done(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": host}));
    done(&mut table.gm, "vtt.map-assign", json!({"body": ada}));
    let stale = refused(&mut table.bo, "vtt.map-answer", json!({"body": ada, "to": host, "yes": true}));
    assert!(stale.contains("changed"), "{stale}");
    done(&mut table.gm, "vtt.map-answer", json!({"body": ada, "yes": false}));
    refused(&mut table.bo, "vtt.map-answer", json!({"body": ada, "yes": true}));

    done(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": host}));
    done(&mut table.bo, "vtt.map-answer", json!({"body": ada, "to": host, "yes": true}));
    assert_eq!(table.person(ada).players, [host]);
    assert!(table.check(ada));
}

#[test]
fn a_copy_stands_in_for_an_absent_players_character_as_someone_new() {
    let mut table = Table::new();
    let ada = table.ada;
    refused(&mut table.bo, "vtt.map-copy", json!({"body": ada}));
    let before = table.save(ada);
    let copy = table.copy();
    let (own, theirs) = (table.person(ada), table.person(copy));
    assert_eq!((own.at, own.players), (None, vec![table.player]));
    assert_eq!((theirs.copy_of, theirs.name.as_str()), (Some(ada), "Ada"));
    assert_eq!(theirs.at, Some([O, table.floor + 1, O]));
    assert_eq!(table.hp(copy), 30);
    let file = table.save(copy);
    assert_ne!(file.id, before.id);
    let grown = |body: Option<isocosm_native::portable::BodyFile>| body.map(|body| (body.lineage, body.seed));
    assert_eq!(grown(file.body), grown(before.body));
    assert!(table.check(copy) && !table.check(ada));
    refused(&mut table.gm, "vtt.map-copy", json!({"body": ada}));
    refused(&mut table.gm, "vtt.map-copy", json!({"body": copy}));
    let at = [O + 4, table.floor + 1, O];
    refused(&mut table.bo, "vtt.map-move", json!({"body": ada, "at": at}));
    refused(&mut table.gm, "vtt.map-settle", json!({"copy": copy, "keep": true}));
}

#[test]
fn a_returning_player_takes_what_the_copy_lived_through() {
    let mut table = Table::new();
    let ada = table.ada;
    let id = table.save(ada).id;
    let copy = table.copy();
    table.wound(copy, 11);
    table.walk(copy, 6);
    sheets(&mut table.gm, &format!("sheet:{copy}"), "vtt.sheet-item", json!({"item": "longsword"}));
    let written = json!({"kind": "Note", "name": "The ford", "text": "Ada crossed first.", "body": copy});
    assert_eq!(on(&mut table.gm, STORY, "", "vtt.story-write", written), IntentResult::Accepted);

    done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": true}));
    let people = map(&mut table.gm).people;
    assert_eq!(people.len(), 1, "the copy is gone: {people:?}");
    assert_eq!((people[0].body, people[0].at), (ada, Some([O + 6, table.floor + 1, O])));
    assert_eq!(table.hp(ada), 11);
    assert_eq!(table.state().inventories[&token(ada)].items.len(), 1);
    assert!(!table.state().sheets.contains_key(&token(copy)));
    let ford = entries(&mut table.gm).into_iter().find(|entry| entry.text == "Ada crossed first.").unwrap();
    assert_eq!(ford.body, Some(ada));
    assert_eq!(table.save(ada).id, id);
    refused(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": false}));
    refused(&mut table.gm, "vtt.map-assign", json!({"body": copy, "player": table.host}));
}

#[test]
fn leaving_the_copy_out_gives_the_character_back_as_they_were() {
    let mut table = Table::new();
    let ada = table.ada;
    let copy = table.copy();
    table.wound(copy, 11);
    table.walk(copy, 6);
    sheets(&mut table.gm, &format!("sheet:{copy}"), "vtt.sheet-item", json!({"item": "longsword"}));
    done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": false}));
    assert_eq!(table.hp(ada), 30);
    let state = table.state();
    assert!(state.inventories.get(&token(ada)).is_none_or(|held| held.items.is_empty()));
    assert!(!state.sheets.contains_key(&token(copy)));
    assert_eq!(table.person(ada).at, Some([O + 6, table.floor + 1, O]));
    let second = table.copy();
    assert_ne!(second, copy, "they can be away again");
}

#[test]
fn a_copy_takes_a_turn_in_the_fight_and_hands_it_back() {
    for keep in [true, false] {
        let mut table = Table::new();
        let ada = table.ada;
        table.fight();
        let copy = table.copy();
        let turns = |table: &Table| -> Vec<u32> {
            table.state().encounter.unwrap().order.iter().map(|turn| turn.token).collect()
        };
        assert_eq!(turns(&table), [token(copy).0]);
        assert!(table.check(copy));
        done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": keep}));
        assert_eq!(turns(&table), [token(ada).0]);
        sheets(&mut table.gm, "fight-table", "vtt.end-turn", Value::Null);
    }
}

#[test]
fn an_absent_character_stays_out_of_a_fight_their_copy_is_in() {
    let mut table = Table::new();
    let ada = table.ada;
    let copy = table.copy();
    table.fight();
    let order = |table: &Table| -> Vec<u32> {
        table.state().encounter.unwrap().order.iter().map(|turn| turn.token).collect()
    };
    assert_eq!(order(&table), [token(copy).0]);
    let card = format!("sheet:{ada}");
    let edit = on(&mut table.gm, SHEETS, &card, "vtt.sheet-edit", json!({"hit_points": 3}));
    assert!(matches!(edit, IntentResult::Rejected { .. }), "the character waits as they were");
    let seen = map(&mut table.bo);
    assert!(seen.people.iter().any(|person| person.body == copy), "their player sees the copy");
    done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": false}));
    assert_eq!(order(&table), [token(ada).0]);
}

#[test]
fn a_secret_about_the_copy_stays_out_of_the_players_file() {
    let mut table = Table::new();
    let ada = table.ada;
    let copy = table.copy();
    let key = table.world.read_sections(|session, _| {
        let held = session.sim.state().population.get(copy).unwrap();
        held.authored.as_ref().unwrap().key.clone()
    });
    let line = |name: &str, tags: &[&str]| {
        Command::Assert(cosmograph::asserted::Assertion::History(cosmograph::asserted::HistoryLine {
            key: name.into(),
            time: 0,
            kind: "told".into(),
            text: name.into(),
            participants: vec![key.clone().unwrap()],
            place: None,
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        }))
    };
    table.world.command(line("the cursed coin", &["secret"])).unwrap();
    done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": true}));
    let mine = |endpoint: &mut VttEndpoint| {
        done(endpoint, "vtt.file-save", json!({"Character": {"body": ada}}));
        let shown = read(endpoint, MAP);
        let notice = serde_json::from_str(shown.values(FILE_VALUE).next().unwrap()).unwrap();
        let FileNotice::Ready { data, .. } = notice else { panic!("nothing was saved") };
        let Asset::Character(file) = Envelope::read(&unpack(&data).unwrap()).unwrap().asset else {
            panic!("not a character")
        };
        String::from_utf8_lossy(&unpack(&file.chronicle).unwrap()).into_owned()
    };
    assert!(mine(&mut table.gm).contains("cursed coin"));
    assert!(!mine(&mut table.bo).contains("cursed coin"));
}

#[test]
fn a_character_set_aside_comes_back_beside_the_others() {
    let mut table = Table::new();
    let ada = table.ada;
    let new = json!({"name": "Cass", "site": table.site, "at": [O + 12, table.floor + 1, O]});
    done(&mut table.gm, "vtt.map-add", new);
    done(&mut table.bo, "vtt.map-set-aside", json!(ada));
    assert_eq!(table.person(ada).at, None);
    done(&mut table.bo, "vtt.map-move", json!({"body": ada}));
    let [x, _, _] = table.person(ada).at.unwrap();
    assert!(x.abs_diff(O + 12) <= 24, "they stand near Cass, not at {x}");
}

#[test]
fn a_request_ends_when_the_character_is_put_down() {
    let mut table = Table::new();
    let (ada, host, player) = (table.ada, table.host, table.player);
    done(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": host}));
    done(&mut table.bo, "vtt.map-assign", json!({"body": ada}));
    done(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": player}));
    assert_eq!(table.person(ada).ask, None);
}

#[test]
fn a_character_comes_back_where_their_copy_travelled() {
    let mut table = Table::new();
    let ada = table.ada;
    let copy = table.copy();
    let away = map(&mut table.gm).neighbours.into_iter().flatten().next().unwrap();
    let at = [40, table.floor + 1, 60];
    done(&mut table.gm, "vtt.map-move", json!({"body": copy, "at": at, "site": away}));
    assert_eq!((map(&mut table.gm).site, table.person(copy).at), (away, Some(at)));
    done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": true}));
    let shown = map(&mut table.bo);
    assert_eq!(shown.site, away);
    let back = shown.people.iter().find(|person| person.body == ada).unwrap();
    assert_eq!((back.at, back.elsewhere), (Some(at), None));
}

#[test]
fn a_player_puts_their_character_back_only_in_their_own_region() {
    let mut table = Table::new();
    let (ada, home) = (table.ada, table.site);
    let away = map(&mut table.gm).neighbours.into_iter().flatten().next().unwrap();
    let far = json!({"name": "Bex", "site": away, "at": [O, table.floor + 1, O], "player": table.host});
    done(&mut table.gm, "vtt.map-add", far);
    let near = json!({"name": "Cy", "site": home, "at": [O + 40, table.floor + 1, O], "player": table.host});
    done(&mut table.gm, "vtt.map-add", near.clone());
    let crowded = refused(&mut table.gm, "vtt.map-add", near);
    assert!(crowded.contains("standing there"), "{crowded}");
    done(&mut table.bo, "vtt.map-set-aside", json!(ada));
    done(&mut table.bo, "vtt.map-move", json!({"body": ada}));
    let back = map(&mut table.bo);
    assert_eq!(back.site, home);
    let stood = back.people.iter().find(|person| person.body == ada).unwrap().at;
    assert_eq!(stood, Some([O, table.floor + 1, O]), "where they were, not beside Cy");
    done(&mut table.gm, "vtt.map-set-aside", json!(ada));
    done(&mut table.gm, "vtt.map-move", json!({"body": ada}));
    assert_eq!(map(&mut table.bo).site, away, "a GM brings them to the others");
}

#[test]
fn someone_who_left_the_table_gets_no_character_and_keeps_none() {
    let mut table = Table::new();
    let (ada, player) = (table.ada, table.player);
    let joined = table.world.command(Command::Join).unwrap();
    let cy: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
    table.seat(player, true);
    table.seat(cy, true);
    done(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": cy}));
    assert_eq!(table.person(ada).ask.unwrap().to, Some(cy));
    table.seat(cy, false);
    assert_eq!(table.person(ada).ask, None);
    let offered: Vec<u64> = map(&mut table.gm).players.iter().map(|held| held.participant).collect();
    assert!(offered.contains(&table.host) && offered.contains(&player) && !offered.contains(&cy));
    let gone = refused(&mut table.gm, "vtt.map-assign", json!({"body": ada, "player": cy}));
    assert!(gone.contains("left"), "{gone}");

    let cut = table.world.cut().unwrap();
    let left = table.world.product_sections(cut, |session, sections| {
        let mut next = sections.clone();
        next.insert("vtt".into(), bind_shared_player(session, sections["vtt"].clone(), player, false)?);
        Ok(((), next))
    });
    left.unwrap();
    done(&mut table.gm, "vtt.map-assign", json!({"body": ada}));
    assert!(table.person(ada).players.is_empty(), "nobody is left to ask");
}

#[test]
fn an_original_is_left_alone_while_their_copy_plays() {
    let mut table = Table::new();
    let ada = table.ada;
    let hurt = |target: u64| Action::Damage { target, amount: 3 };
    table.act(&hurt(ada)).unwrap();
    let before = table.hp(ada);
    let copy = table.copy();
    let sword = Action::GiveItem { actor: ada, item: "longsword".into(), count: 1 };
    let heal = Action::Heal { target: ada, amount: 1 };
    let (with, lean) = ("longsword".into(), Default::default());
    let strike = Action::Dnd(Deed::Strike { actor: copy, target: ada, with, lean });
    for action in [hurt(ada), heal, sword, strike, Action::OffGuard { target: ada, on: true }] {
        let refused = table.act(&action).unwrap_err();
        assert!(refused.contains("copy"), "{refused}");
    }
    table.act(&hurt(copy)).unwrap();
    assert_eq!((table.hp(ada), table.hp(copy)), (before, before - 3));
}

fn look(hair: &str, skin: [u8; 3]) -> Value {
    json!({"layers": {"hair": hair}, "palette": {"0": skin}})
}

#[test]
fn a_character_looks_as_whoever_plays_them_last_chose() {
    let mut table = Table::new();
    let (ada, site, floor) = (table.ada, table.site, table.floor);
    assert_eq!(table.person(ada).appearance, None);
    let hooded = look("hair:hood", [90, 58, 40]);
    done(&mut table.bo, "vtt.map-appearance", json!({"body": ada, "appearance": hooded}));
    let worn = table.person(ada).appearance.unwrap();
    assert_eq!((worn.layers["hair"].as_str(), worn.palette[&0]), ("hair:hood", [90, 58, 40]));
    assert_eq!(table.save(ada).appearance, Some(worn));

    let bram = json!({"name": "Bram", "site": site, "at": [O + 4, floor + 1, O],
        "appearance": look("hair:long", [1, 2, 3])});
    done(&mut table.gm, "vtt.map-add", bram);
    let bram = map(&mut table.gm).people.into_iter().find(|person| person.name == "Bram").unwrap();
    assert_eq!(bram.appearance.unwrap().layers["hair"], "hair:long");
    refused(&mut table.bo, "vtt.map-appearance", json!({"body": bram.body, "appearance": hooded}));
    let unreadable = json!({"layers": {"hair": "no such thing!"}});
    refused(&mut table.bo, "vtt.map-appearance", json!({"body": ada, "appearance": unreadable}));

    done(&mut table.gm, "vtt.map-appearance", json!({"body": ada, "appearance": {}}));
    assert_eq!(table.person(ada).appearance, None);
}

#[test]
fn a_copy_wears_what_the_character_wore_and_hands_back_what_changed() {
    let mut table = Table::new();
    let ada = table.ada;
    let hooded = look("hair:hood", [90, 58, 40]);
    done(&mut table.bo, "vtt.map-appearance", json!({"body": ada, "appearance": hooded}));
    let copy = table.copy();
    assert_eq!(table.person(copy).appearance, table.person(ada).appearance);
    let cropped = look("hair:crop", [90, 58, 40]);
    done(&mut table.gm, "vtt.map-appearance", json!({"body": copy, "appearance": cropped}));
    done(&mut table.bo, "vtt.map-settle", json!({"copy": copy, "keep": true}));
    assert_eq!(table.person(ada).appearance.unwrap().layers["hair"], "hair:crop");
}
