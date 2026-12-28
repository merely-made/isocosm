#![cfg(feature = "endpoint")]

use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest};
use cosmograph::Command;
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_map::{CHUNK_VALUE, Cell, MAP_VALUE, MapChunk, TableMap};
use isocosm_core::table_sheet::{FIGHT_VALUE, FightView, SHEET_VALUE, SheetView};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::ruleset::{Action, Log, SECTION, State, apply, ars::every_book};
use isocosm_native::{MAP, SHEETS, TABLE, VttEndpoint, vtt_payload};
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

    fn action(&self, prefix: &str) -> Option<&str> {
        self.actions.iter().find(|a| a.0.starts_with(prefix)).map(|a| a.0.as_str())
    }

    fn labelled(&self, label: &str) -> Option<&str> {
        self.actions.iter().find(|a| a.1 == label).map(|a| a.0.as_str())
    }

    fn schema(&self, intent: &str) -> Value {
        let found = self.actions.iter().find(|a| a.0 == intent).unwrap_or_else(|| panic!("no {intent}"));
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

    fn starting(&self, prefix: &str) -> Option<&Card> {
        self.cards.iter().find(|c| c.id.starts_with(prefix))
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
    site: u64,
    hero: u64,
    foe: u64,
}

impl Table {
    fn blank(edition: &str) -> Self {
        Self::campaign(edition, false)
    }

    fn campaign(edition: &str, living: bool) -> Self {
        let blank = Blank {
            living,
            name: "Harrow Vale".into(),
            seed: if living { 3 } else { 11 },
            edition: if edition == "ars5" { every_book().unwrap() } else { PackSet::bundled(edition).unwrap() },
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
        let hero = json!({"name": "Ada Fen", "site": map.site, "at": [61, floor + 1, 61], "player": guest});
        done(&mut gm, MAP, "", "vtt.map-add", hero);
        let foe = json!({"name": "Grub", "site": map.site, "at": [66, floor + 1, 61]});
        done(&mut gm, MAP, "", "vtt.map-add", foe);
        let (map, _) = ground(&mut gm);
        let body = |name: &str| map.people.iter().find(|p| p.name == name).unwrap().body;
        let (hero, foe) = (body("Ada Fen"), body("Grub"));
        Self { world, gm, player, site: map.site, hero, foe }
    }

    fn state(&self) -> State {
        self.world.read_sections(|_, sections| State::read(sections).unwrap().unwrap()).unwrap()
    }

    fn position(&mut self, body: u64) -> Cell {
        let (map, _) = ground(&mut self.gm);
        map.people.iter().find(|p| p.body == body).unwrap().at.unwrap()
    }

    fn current(&self) -> u64 {
        u64::from(self.state().encounter.unwrap().current().unwrap().token)
    }

    fn note(&self) -> String {
        self.state().log.last().unwrap().note.clone()
    }

    fn sheet_view(&mut self, body: u64) -> SheetView {
        let shown = Shown::read(&mut self.gm, SHEETS);
        let card = shown.card(&format!("sheet:{body}"));
        serde_json::from_str(card.value(SHEET_VALUE).unwrap()).unwrap()
    }

    fn fight_view(&mut self, card: &str) -> FightView {
        let shown = Shown::read(&mut self.player, SHEETS);
        serde_json::from_str(shown.card(card).value(FIGHT_VALUE).unwrap()).unwrap()
    }

    fn start_fight(&mut self) {
        let site = self.site;
        let choose = format!("encounter-site:{site}");
        done(&mut self.gm, SHEETS, &choose, "vtt.encounter-start", Value::Null);
        let roster = format!("encounter-roster:{site}");
        done(&mut self.gm, SHEETS, &roster, "vtt.encounter-confirm", Value::Null);
    }

    fn gm_cannot_stride(&mut self) {
        let prefix = format!("vtt.board-move-{}-", self.current());
        let shown = Shown::read(&mut self.gm, TABLE);
        let board = shown.cards.iter().find(|c| c.id.contains("-board:")).expect("an encounter board");
        assert!(board.actions.iter().all(|a| !a.0.starts_with(&prefix)), "the GM moves a player's character");
        assert!(board.actions.iter().any(|a| a.0.ends_with("end-turn")));
    }

    fn board_stride(&mut self) -> (String, Cell) {
        let body = self.current();
        let from = self.position(body);
        let endpoint = &mut self.player;
        let shown = Shown::read(endpoint, TABLE);
        let board = shown.cards.iter().find(|c| c.id.contains("-board:")).expect("an encounter board");
        let prefix = format!("vtt.board-move-{body}-");
        let (intent, to) = board.actions.iter().filter_map(|a| {
            let rest = a.0.strip_prefix(&prefix)?;
            let parts: Vec<i64> = rest.split('-').map(|n| n.parse().unwrap()).collect();
            Some((a.0.clone(), [parts[0], parts[1], parts[2]]))
        }).find(|(_, to)| to[0] == from[0] && to[2] == from[2] + 5).expect("a stride one square south");
        let card = board.id.clone();
        done(endpoint, TABLE, &card, &intent, Value::Null);
        (intent, to)
    }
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

#[test]
fn a_gm_and_a_player_run_a_dnd_fight_on_a_blank_table() {
    let mut table = Table::blank("5e-srd");
    let (hero, foe) = (table.hero, table.foe);
    let hero_card = format!("sheet:{hero}");
    let foe_card = format!("sheet:{foe}");

    let made = json!({"str": 16, "dex": 14, "armor_class": 15, "hit_points": 30, "speed": 30, "level": 3});
    done(&mut table.player, SHEETS, &hero_card, "vtt.sheet-create", made);
    let shown = Shown::read(&mut table.gm, SHEETS);
    let creature = shown.card(&foe_card);
    assert_eq!(creature.card.title, "Grub");
    let known = creature.schema("vtt.sheet-creature");
    assert!(known["properties"]["creature"]["enum"].as_array().unwrap().len() > 300);
    done(&mut table.gm, SHEETS, &foe_card, "vtt.sheet-creature", json!({"creature": "goblin"}));
    let goblin = table.sheet_view(foe);
    assert_eq!(goblin.name, "Grub");
    assert!(goblin.groups.iter().any(|g| g.title == "Attacks" && g.lines.iter().any(|l| l.label == "Scimitar")));

    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-item", json!({"item": "longsword"}));
    done(&mut table.player, SHEETS, &hero_card, "vtt.equip-0", Value::Null);
    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-teach", json!({"spell": "fire-bolt"}));
    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-edit",
        json!({"wis": 12, "skill_perception": true, "slot_2": 1}));
    assert!(matches!(
        invoke(&mut table.player, SHEETS, &hero_card, "vtt.hurt", json!({"amount": 1})),
        IntentResult::Rejected { .. }
    ));
    done(&mut table.player, SHEETS, &hero_card, "vtt.check-perception", Value::Null);
    let note = table.note();
    assert!(note.starts_with("Ada Fen rolls a Perception check"), "{note}");

    done(&mut table.player, SHEETS, "dice", "vtt.roll-dice", json!({"dice": "2d6+3"}));
    let roll = table.state().log.last().unwrap().rolls[0].clone();
    assert_eq!((roll.dice.len(), roll.by.as_str()), (2, "Ada Fen"));
    assert_eq!(roll.total, i32::from(roll.dice[0]) + i32::from(roll.dice[1]) + 3);
    let seen = Shown::read(&mut table.gm, SHEETS);
    assert!(seen.cards.iter().any(|c| c.value("Result").is_some_and(|r| r.starts_with("Ada Fen rolls 2d6+3"))));

    table.start_fight();
    let fight = table.fight_view("fight-table");
    assert_eq!((fight.round, fight.order.len()), (1, 2));
    let mut names: Vec<_> = fight.order.iter().map(|t| t.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Ada Fen", "Grub"]);

    if table.current() != hero {
        done(&mut table.gm, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
    }
    assert_eq!(table.current(), hero);
    let (_, to) = table.board_stride();
    assert_eq!(table.position(hero), to);
    let turn = table.state().encounter.unwrap().current().unwrap().clone();
    assert_eq!(turn.moved, 5);

    let shown = Shown::read(&mut table.player, SHEETS);
    let attack = shown.card(&hero_card).labelled("Attack with Longsword").unwrap().to_owned();
    done(&mut table.player, SHEETS, &hero_card, &attack, json!({"target": foe.to_string()}));
    let entry = table.state().log.last().unwrap().clone();
    assert!(matches!(entry.action, Action::Strike { .. }));
    assert!(entry.note.starts_with("Ada Fen attacks Grub with Longsword"), "{}", entry.note);
    assert_eq!(entry.rolls[0].total, i32::from(entry.rolls[0].dice[0]) + 5);

    done(&mut table.player, SHEETS, &hero_card, "vtt.end-turn", Value::Null);
    assert_eq!(table.current(), foe);
    done(&mut table.gm, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
    assert_eq!(table.state().encounter.unwrap().round, 2);
    assert_eq!(table.current(), hero);

    table.gm_cannot_stride();
    table.board_stride();
    assert_eq!(table.current(), hero);
    done(&mut table.gm, SHEETS, &hero_card, "vtt.end-turn", Value::Null);
    let mine = Shown::read(&mut table.player, MAP);
    assert!(!mine.cards.is_empty());
    done(&mut table.player, SHEETS, &hero_card, "vtt.check-str", Value::Null);

    let health = table.sheet_view(hero).health.unwrap().now;
    done(&mut table.gm, SHEETS, &hero_card, "vtt.hurt", json!({"amount": 7}));
    assert_eq!(table.sheet_view(hero).health.unwrap().now, health - 7);
    done(&mut table.gm, SHEETS, &hero_card, "vtt.heal", json!({"amount": 100}));
    assert_eq!(table.sheet_view(hero).health.unwrap().now, 30);

    done(&mut table.gm, SHEETS, "fight-table", "vtt.encounter-end", Value::Null);
    assert!(table.state().encounter.is_none());
    assert!(table.world.read_sections(|_, sections| sections.contains_key(SECTION)).unwrap());
}

fn finish_pathfinder(endpoint: &mut VttEndpoint, card: &str) {
    done(endpoint, SHEETS, card, "vtt.sheet-create", Value::Null);
    for _ in 0..80 {
        let shown = Shown::read(endpoint, SHEETS);
        let sheet = shown.card(card);
        if sheet.action("vtt.draft-finish").is_some() {
            done(endpoint, SHEETS, card, "vtt.draft-finish", Value::Null);
            return;
        }
        let next = sheet.actions.iter()
            .find(|a| a.0 == "vtt.draft-done")
            .or_else(|| sheet.actions.iter()
                .find(|a| a.0.starts_with("vtt.draft-") && a.0 != "vtt.draft-undo" && a.0 != "vtt.draft-discard"))
            .expect("a choice")
            .0.clone();
        done(endpoint, SHEETS, card, &next, Value::Null);
    }
    panic!("the character never finished");
}

#[test]
fn a_gm_and_a_player_run_a_pathfinder_fight_on_a_blank_table() {
    let mut table = Table::blank("pf2e-srd");
    let (hero, foe) = (table.hero, table.foe);
    let hero_card = format!("sheet:{hero}");
    let foe_card = format!("sheet:{foe}");
    finish_pathfinder(&mut table.player, &hero_card);
    finish_pathfinder(&mut table.gm, &foe_card);
    assert_eq!(table.sheet_view(hero).name, "Ada Fen");

    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-item", json!({"item": "longsword"}));
    let longsword = table.state().inventories.values().flat_map(|i| i.items.values())
        .find(|item| item.template == "pf2e:longsword").unwrap().id.0.clone();
    done(&mut table.player, SHEETS, &hero_card, &format!("vtt.pf2e-equip-{longsword}"), Value::Null);

    table.start_fight();
    let fight = table.fight_view("pf2e-table");
    assert_eq!((fight.round, fight.order.len()), (1, 2));
    if table.current() != hero {
        done(&mut table.gm, SHEETS, &foe_card, "vtt.end-turn", Value::Null);
    }
    assert_eq!(table.current(), hero);
    let (_, to) = table.board_stride();
    assert_eq!(table.position(hero), to);

    let shown = Shown::read(&mut table.player, SHEETS);
    let strike = shown.card(&hero_card).labelled("Strike with Longsword").unwrap().to_owned();
    done(&mut table.player, SHEETS, &hero_card, &strike, json!({"target": foe.to_string()}));
    let note = table.note();
    assert!(note.starts_with("Ada Fen Strikes"), "{note}");
    if table.state().pending.is_some() {
        done(&mut table.gm, SHEETS, &foe_card, "vtt.pf2e-take-hit", Value::Null);
    }

    done(&mut table.gm, SHEETS, &hero_card, "vtt.end-turn", Value::Null);
    assert_eq!(table.current(), foe);
    done(&mut table.gm, SHEETS, &foe_card, "vtt.end-turn", Value::Null);
    assert_eq!((table.current(), table.state().encounter.unwrap().round), (hero, 2));
    table.gm_cannot_stride();
    table.board_stride();

    done(&mut table.gm, SHEETS, &foe_card, "vtt.hurt", json!({"amount": 3}));
    let hurt = table.sheet_view(foe).health.unwrap();
    assert_eq!(hurt.now, hurt.most - 3);
    done(&mut table.gm, SHEETS, &foe_card, "vtt.heal", json!({"amount": 3}));
    done(&mut table.player, SHEETS, "dice", "vtt.roll-dice", json!({"dice": "1d20"}));
    done(&mut table.gm, SHEETS, "pf2e-table", "vtt.encounter-end", Value::Null);
    assert!(table.state().encounter.is_none());
    assert!(Shown::read(&mut table.gm, SHEETS).starting("encounter-site:").is_some());
}

#[test]
fn a_long_campaign_keeps_rolling() {
    let blank = Blank {
        living: false,
        name: "Harrow Vale".into(),
        seed: 11,
        edition: PackSet::bundled("5e-srd").unwrap(),
        regions: [2, 2],
        land: Land::Flat,
    };
    let founded = blank.found().unwrap();
    let (mut session, mut sections) = (founded.session, founded.sections);
    let access = cosmograph_overlay::OrdinaryAccess {
        participant: ParticipantHandle(founded.host),
        seat: Seat::Dm,
        subject: None,
    };
    let mut state = State::read(&sections).unwrap().unwrap();
    state.log = vec![
        Log { by: 0, tick: 0, action: Action::Roll { dice: "1d4".into() }, note: "old".into(), rolls: vec![] };
        4096
    ];
    sections.insert(SECTION.into(), serde_json::to_vec(&state).unwrap());
    apply(&mut session, &mut sections, access, &Action::Roll { dice: "1d4".into() }, &[]).unwrap();
    let folded = State::read(&sections).unwrap().unwrap();
    assert!(folded.log.len() < 4096);
    assert_eq!(folded.entries_made(), 4097);
}

impl Table {
    fn pass_to(&mut self, body: u64) {
        for _ in 0..4 {
            if self.current() == body {
                return;
            }
            done(&mut self.gm, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
        }
        panic!("{body} never had a turn");
    }

    fn attack(&mut self, player: bool, body: u64, label: &str, target: u64) -> IntentResult {
        let card = format!("sheet:{body}");
        let endpoint = if player { &mut self.player } else { &mut self.gm };
        let intent = Shown::read(endpoint, SHEETS).card(&card).labelled(label)
            .unwrap_or_else(|| panic!("no {label}")).to_owned();
        invoke(endpoint, SHEETS, &card, &intent, json!({"target": target.to_string()}))
    }

    fn left(&mut self, body: u64) -> String {
        self.fight_view("fight-table").order.into_iter().find(|turn| turn.body == body).unwrap().left
    }
}

#[test]
fn a_dnd_fight_keeps_turns_conditions_death_saves_and_spells() {
    let mut table = Table::blank("5e-srd");
    let (hero, foe) = (table.hero, table.foe);
    let hero_card = format!("sheet:{hero}");
    let foe_card = format!("sheet:{foe}");
    let made = json!({"str": 16, "int": 14, "armor_class": 15, "hit_points": 200, "level": 3, "save_str": true});
    done(&mut table.player, SHEETS, &hero_card, "vtt.sheet-create", made);
    done(&mut table.gm, SHEETS, &foe_card, "vtt.sheet-creature", json!({"creature": "troll"}));
    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-item", json!({"item": "longsword"}));
    done(&mut table.player, SHEETS, &hero_card, "vtt.equip-0", Value::Null);
    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-teach", json!({"spell": "magic-missile"}));
    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-edit", json!({"slot_1": 2}));

    table.start_fight();
    table.pass_to(hero);
    assert!(table.left(hero).starts_with("action ready, bonus action ready, reaction ready"));
    assert_eq!(table.attack(true, hero, "Attack with Longsword", foe), IntentResult::Accepted);
    assert!(table.left(hero).starts_with("action used"));
    let before = table.state();
    assert!(matches!(table.attack(true, hero, "Attack with Longsword", foe), IntentResult::Rejected { .. }));
    assert_eq!(table.state(), before);

    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-extra-action", Value::Null);
    done(&mut table.player, SHEETS, &hero_card, "vtt.turn-dodge", Value::Null);
    assert!(table.left(hero).contains("dodging"));
    done(&mut table.player, SHEETS, &hero_card, "vtt.end-turn", Value::Null);

    table.pass_to(foe);
    assert_eq!(table.attack(false, foe, "Attack with Bite", hero), IntentResult::Accepted);
    let bite = table.state().log.last().unwrap().clone();
    assert!(bite.note.contains("(disadvantage:"), "{}", bite.note);
    assert_eq!(bite.rolls[0].dice.len(), 2);
    assert!(table.left(foe).starts_with("2 attacks left"), "{}", table.left(foe));

    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-condition", json!({"condition": "poisoned"}));
    assert!(table.sheet_view(hero).notes.iter().any(|note| note == "Conditions: Poisoned"));
    done(&mut table.player, SHEETS, &hero_card, "vtt.check-str", Value::Null);
    assert!(table.note().contains("(disadvantage:"), "{}", table.note());
    done(&mut table.player, SHEETS, &hero_card, "vtt.lean-roll",
        json!({"check": "str", "roll": "advantage"}));
    assert_eq!(table.state().log.last().unwrap().rolls[0].dice.len(), 1, "one of each cancels out");
    done(&mut table.gm, SHEETS, &hero_card, "vtt.sheet-condition",
        json!({"condition": "poisoned", "on": false}));
    done(&mut table.player, SHEETS, &hero_card, "vtt.check-str", Value::Null);
    assert!(!table.note().contains("disadvantage"), "{}", table.note());
    done(&mut table.player, SHEETS, &hero_card, "vtt.save-str", Value::Null);
    let save = table.state().log.last().unwrap().rolls[0].clone();
    assert_eq!(save.total, i32::from(save.dice[0]) + 5);

    let health = table.sheet_view(hero).health.unwrap().now;
    done(&mut table.gm, SHEETS, &hero_card, "vtt.hurt", json!({"amount": health}));
    assert!(table.note().contains("falls unconscious"), "{}", table.note());
    let fallen = table.sheet_view(hero);
    assert!(fallen.notes.iter().any(|note| note.starts_with("Unconscious at 0 Hit Points")));
    assert!(fallen.notes.iter().any(|note| note == "Conditions: Prone, Unconscious"));
    table.pass_to(hero);
    done(&mut table.player, SHEETS, &hero_card, "vtt.death-save", Value::Null);
    assert!(table.note().starts_with("Ada Fen rolls a death saving throw"), "{}", table.note());
    let shown = Shown::read(&mut table.player, SHEETS);
    assert!(shown.card(&hero_card).action("vtt.death-save").is_none());

    done(&mut table.gm, SHEETS, &hero_card, "vtt.heal", json!({"amount": 10}));
    assert_eq!(table.sheet_view(hero).health.unwrap().now, 10);
    assert!(table.sheet_view(hero).notes.iter().any(|note| note == "Conditions: Prone"));
    done(&mut table.player, SHEETS, &hero_card, "vtt.turn-stand", Value::Null);
    assert!(!table.sheet_view(hero).notes.iter().any(|note| note.starts_with("Conditions")));
    done(&mut table.player, SHEETS, &hero_card, "vtt.end-turn", Value::Null);

    table.pass_to(hero);
    done(&mut table.player, SHEETS, &hero_card, "vtt.spell-cast", json!({"spell": "magic-missile"}));
    assert!(table.note().starts_with("Ada Fen casts Magic Missile with a level 1 slot"), "{}", table.note());
    let slot = table.state().sheets.values()
        .find_map(|sheet| sheet.int("slot:1").filter(|left| *left > 0));
    assert_eq!(slot, Some(1));
    assert!(matches!(table.attack(true, hero, "Attack with Longsword", foe), IntentResult::Rejected { .. }));

    done(&mut table.gm, SHEETS, "fight-table", "vtt.encounter-end", Value::Null);
    for _ in 0..2 {
        assert_eq!(table.attack(true, hero, "Attack with Longsword", foe), IntentResult::Accepted);
    }
}

#[test]
fn an_ars_fight_gives_a_player_ground_to_cover_and_leaves_bystanders_free() {
    let mut table = Table::blank("ars5");
    let (hero, foe, site) = (table.hero, table.foe, table.site);
    let joined = table.world.command(Command::Join).unwrap();
    let other: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
    let mut bystander =
        VttEndpoint::for_table(&table.world, ParticipantHandle(other), Seat::Player).unwrap();
    let (_, floor) = ground(&mut table.gm);
    let cy = json!({"name": "Cy", "site": site, "at": [80, floor + 1, 80], "player": other});
    done(&mut table.gm, MAP, "", "vtt.map-add", cy);
    let (map, _) = ground(&mut table.gm);
    let cy = map.people.iter().find(|person| person.name == "Cy").unwrap().body;
    let (hero_card, foe_card) = (format!("sheet:{hero}"), format!("sheet:{foe}"));
    let magus = json!({"template": "magus-flambeau", "name": "Ada Fen"});
    done(&mut table.player, SHEETS, &hero_card, "vtt.ars-template", magus);
    done(&mut table.gm, SHEETS, &foe_card, "vtt.ars-creature", json!({"creature": "wolf-lupus"}));

    table.start_fight();
    table.pass_to(hero);
    let (_, to) = table.board_stride();
    assert_eq!(table.position(hero), to);
    let far = json!({"body": hero, "at": [61, floor + 1, 90]});
    let refused = invoke(&mut table.player, MAP, "", "vtt.map-move", far);
    assert!(matches!(refused, IntentResult::Rejected { .. }), "a fighter moves by their turn");

    let (map, _) = ground(&mut bystander);
    let held = |body: u64| map.people.iter().find(|person| person.body == body).unwrap().fighting;
    assert!(held(hero) && !held(cy));
    let aside = json!({"body": cy, "at": [85, floor + 1, 80]});
    done(&mut bystander, MAP, "", "vtt.map-move", aside);
    assert_eq!(table.position(cy), [85, floor + 1, 80]);
    done(&mut bystander, MAP, "", "vtt.map-set-aside", json!(cy));
    done(&mut table.player, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
    assert_eq!(table.current(), foe);
}

#[test]
fn a_living_campaign_runs_ten_six_second_rounds_in_a_minute() {
    let mut table = Table::campaign("5e-srd", true);
    let hero = format!("sheet:{}", table.hero);
    let foe = format!("sheet:{}", table.foe);
    done(&mut table.player, SHEETS, &hero, "vtt.sheet-create",
        json!({"str":16,"dex":14,"armor_class":15,"hit_points":30,"speed":30,"level":3}));
    done(&mut table.gm, SHEETS, &foe, "vtt.sheet-creature", json!({"creature":"goblin"}));
    let (map, _) = ground(&mut table.gm);
    assert!(map.wildlife.iter().any(|life| life.site == map.site));
    let before = table.world.cut().unwrap().tick;
    table.start_fight();
    for round in 1..=10 {
        let start = std::time::Instant::now();
        for _ in 0..2 {
            done(&mut table.gm, SHEETS, "fight-table", "vtt.end-turn", Value::Null);
        }
        eprintln!("living round {round}: {:?}", start.elapsed());
        assert_eq!(table.world.cut().unwrap().tick, before + round / 10);
    }
}
