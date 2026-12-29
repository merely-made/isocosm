#[path = "portable/month.rs"]
mod month;

use chirograph::{
    IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest,
};
use cosmograph::Command;
use cosmograph::lineage::chronicle::{Chronicle, Deed, PartOrigin};
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_files::{FILE_VALUE, FileNotice, pack, unpack};
use isocosm_core::table_map::{CHUNK_VALUE, Cell, MAP_VALUE, MapChunk, TableMap};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::portable::{Asset, Envelope};
use isocosm_native::{MAP, STORY, VttEndpoint, vtt_payload};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const O: i64 = isocosm_native::founding::REGION_SIDE as i64 / 2 - 64;

struct Shown {
    snapshot: ProjectionSnapshot,
    map: Option<TableMap>,
    cells: BTreeMap<Cell, u16>,
    notice: Option<FileNotice>,
}

fn shown(endpoint: &mut VttEndpoint, session: &str) -> Shown {
    let offers = endpoint.describe().projections;
    let offer = offers
        .into_iter()
        .find(|o| o.request.session.0 == session)
        .unwrap();
    let snapshot = endpoint.snapshot(offer.request).unwrap();
    let (mut map, mut cells, mut notice) = (None, BTreeMap::new(), None);
    for offer in snapshot.presentation.offers.values().flatten() {
        let request = ResourceRequest {
            session: snapshot.session.clone(),
            resource: offer.resource.clone(),
        };
        let resource = endpoint.resource(request).unwrap().bytes;
        let card: PortableCardV1 = serde_json::from_slice(&resource).unwrap();
        for value in card.values {
            if value.label == MAP_VALUE {
                map = Some(serde_json::from_str(&value.value).unwrap());
            } else if value.label == CHUNK_VALUE {
                let chunk: MapChunk = serde_json::from_str(&value.value).unwrap();
                cells.extend(chunk.cells());
            } else if value.label == FILE_VALUE {
                notice = Some(serde_json::from_str(&value.value).unwrap());
            }
        }
    }
    Shown {
        snapshot,
        map,
        cells,
        notice,
    }
}

fn act(endpoint: &mut VttEndpoint, session: &str, intent: &str, payload: Value) -> IntentResult {
    let snapshot = shown(endpoint, session).snapshot;
    let items = snapshot.scene.active_items_in_order();
    let (target, _) = items.iter().find(|(id, _)| {
        snapshot.presentation.offers_for(*id).into_iter().flatten().any(|offer|
            offer.semantics.actions.iter().any(|a| a.intent.0 == intent))
    }).unwrap_or(&items[0]);
    let target = *target;
    let bytes = if payload.is_null() {
        Vec::new()
    } else {
        payload.to_string().into_bytes()
    };
    endpoint
        .invoke(IntentInvocation {
            session: snapshot.session.clone(),
            target,
            observed_epoch: snapshot.scene.epoch,
            observed_revision: snapshot.scene.revision,
            payload: vtt_payload(intent, &bytes).unwrap(),
            intent: intent.into(),
        })
        .unwrap()
}

fn done(endpoint: &mut VttEndpoint, intent: &str, payload: Value) {
    let result = act(endpoint, MAP, intent, payload.clone());
    assert_eq!(result, IntentResult::Accepted, "{intent} {payload:.200}");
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
}

impl Table {
    fn new(name: &str, seed: u64) -> Self {
        let blank = Blank {
            living: false,
            name: name.into(),
            seed,
            edition: PackSet::bundled("ars5").unwrap(),
            regions: [2, 2],
            land: Land::Flat,
        };
        let made = blank.found().unwrap();
        let world = World::with_sections(made.session, made.sections);
        let gm = VttEndpoint::for_table(&world, ParticipantHandle(made.host), Seat::Dm).unwrap();
        Self { world, gm }
    }

    fn guest(&self) -> (u64, VttEndpoint) {
        let joined = self.world.command(Command::Join).unwrap();
        let player: u64 = joined
            .strip_prefix("participant:")
            .unwrap()
            .parse()
            .unwrap();
        seated(&self.world, player);
        let guest =
            VttEndpoint::for_table(&self.world, ParticipantHandle(player), Seat::Player).unwrap();
        (player, guest)
    }

    fn map(&mut self) -> TableMap {
        shown(&mut self.gm, MAP).map.unwrap()
    }

    fn floor(&mut self) -> i64 {
        shown(&mut self.gm, MAP).cells.keys().next().unwrap()[1]
    }

    fn add(&mut self, name: &str, x: i64, z: i64) -> u64 {
        let (site, floor) = (self.map().site, self.floor());
        let new = json!({"name": name, "site": site, "at": [x, floor + 1, z]});
        done(&mut self.gm, "vtt.map-add", new);
        self.body(name)
    }

    fn body(&mut self, name: &str) -> u64 {
        self.map()
            .people
            .iter()
            .find(|p| p.name == name)
            .unwrap()
            .body
    }

    fn names(&mut self) -> Vec<String> {
        self.map().people.into_iter().map(|p| p.name).collect()
    }
}

fn saved(endpoint: &mut VttEndpoint, what: Value) -> Vec<u8> {
    done(endpoint, "vtt.file-save", what);
    match shown(endpoint, MAP).notice {
        Some(FileNotice::Ready { data, .. }) => unpack(&data).unwrap(),
        other => panic!("nothing was saved: {other:?}"),
    }
}

fn brought(endpoint: &mut VttEndpoint, name: &str, bytes: &[u8], more: Value) -> FileNotice {
    let mut bring = json!({"name": name, "data": pack(bytes)});
    for (key, value) in more.as_object().into_iter().flatten() {
        bring[key] = value.clone();
    }
    done(endpoint, "vtt.file-bring", bring);
    shown(endpoint, MAP).notice.unwrap()
}

fn refused(endpoint: &mut VttEndpoint, intent: &str, payload: Value) -> String {
    match act(endpoint, MAP, intent, payload) {
        IntentResult::Rejected { reason, .. } => reason,
        other => panic!("{intent} was not refused: {other:?}"),
    }
}

fn character(bytes: &[u8]) -> isocosm_native::portable::CharacterFile {
    match Envelope::read(bytes).unwrap().asset {
        Asset::Character(file) => *file,
        other => panic!("not a character: {other:?}"),
    }
}

fn history(file: &isocosm_native::portable::CharacterFile) -> Chronicle {
    Chronicle::from_bytes(&unpack(&file.chronicle).unwrap()).unwrap()
}

#[test]
fn a_character_who_changed_hands_keeps_identity_and_history_in_another_campaign() {
    let mut home = Table::new("Harrow Vale", 7);
    let mut away = Table::new("Far Fen", 11);
    let ada = home.add("Ada Fen", O + 60, O + 60);
    let (first, mut before) = home.guest();
    let (second, _) = home.guest();
    done(
        &mut home.gm,
        "vtt.map-assign",
        json!({"body": ada, "player": first}),
    );
    done(
        &mut home.gm,
        "vtt.map-assign",
        json!({"body": ada, "player": second}),
    );
    done(&mut before, "vtt.map-answer", json!({"body": ada, "to": second, "yes": true}));
    let written = json!({"kind": "Person", "name": "Ada's youth", "text": "Born by the ford.",
        "body": ada});
    assert_eq!(
        act(&mut home.gm, STORY, "vtt.story-write", written),
        IntentResult::Accepted
    );

    let bytes = saved(&mut home.gm, json!({"Character": {"body": ada}}));
    let file = character(&bytes);
    assert_eq!(file.name, "Ada Fen");
    assert_eq!(file.journal.entries.len(), 1);
    let told = history(&file);
    assert!(told.deeds.iter().any(|deed| deed.verb == "changed-hands"));
    assert!(!told.parts.is_empty());

    let notice = brought(&mut away.gm, "Ada Fen.isocosm", &bytes, json!({}));
    assert!(matches!(notice, FileNotice::Done { .. }), "{notice:?}");
    let there = away.body("Ada Fen");
    let back = character(&saved(&mut away.gm, json!({"Character": {"body": there}})));
    assert_eq!(back.id, file.id);
    assert_eq!(back.journal, file.journal);
    let kept = history(&back);
    for deed in &told.deeds {
        assert!(kept.deeds.contains(deed), "lost {}", deed.verb);
    }
    assert_eq!(kept.deeds.len(), told.deeds.len());
    let grown = |file: &isocosm_native::portable::CharacterFile| {
        let body = file.body.clone().unwrap();
        (body.lineage, body.seed)
    };
    assert_eq!(grown(&back), grown(&file));

    let again = brought(&mut away.gm, "Ada Fen.isocosm", &bytes, json!({}));
    assert!(matches!(again, FileNotice::Already { .. }), "{again:?}");
    assert_eq!(away.names(), ["Ada Fen"]);
    brought(
        &mut away.gm,
        "Ada Fen.isocosm",
        &bytes,
        json!({"existing": "Update"}),
    );
    assert_eq!(away.names(), ["Ada Fen"]);
    brought(
        &mut away.gm,
        "Ada Fen.isocosm",
        &bytes,
        json!({"existing": "Copy"}),
    );
    assert_eq!(away.names().len(), 2);
    let twin = away
        .map()
        .people
        .iter()
        .find(|p| p.body != there)
        .unwrap()
        .body;
    let copied = character(&saved(&mut away.gm, json!({"Character": {"body": twin}})));
    assert_ne!(copied.id, file.id);
}

#[test]
fn a_creature_from_the_shared_chronicle_arrives_and_leaves_with_its_deeds() {
    let mut chronicle = Chronicle::default();
    chronicle.species = 12;
    chronicle.parts = vec![
        PartOrigin::default(),
        PartOrigin {
            from_species: Some(4),
            from_part: Some(2),
            epoch: 9,
        },
    ];
    chronicle.append(Deed::detailed(
        "mesocosm",
        "outlived-its-kind",
        40,
        vec![1, 2, 3],
    ));
    let bytes = chronicle.to_bytes().unwrap();

    let mut table = Table::new("Harrow Vale", 7);
    brought(&mut table.gm, "Mire.chronicle", &bytes, json!({}));
    let mire = table.body("Mire");
    let out = saved(&mut table.gm, json!({"Creature": {"body": mire}}));
    let read = Chronicle::from_bytes(&out).unwrap();
    assert_eq!((read.species, &read.parts), (12, &chronicle.parts));
    assert!(read.deeds.contains(&chronicle.deeds[0]));
    let again = brought(&mut table.gm, "Mire.chronicle", &out, json!({}));
    assert!(matches!(again, FileNotice::Already { .. }), "{again:?}");
    let original = brought(&mut table.gm, "Mire.chronicle", &bytes, json!({}));
    assert!(matches!(
        original,
        FileNotice::Done { .. } | FileNotice::Already { .. }
    ));
}

#[test]
fn a_player_saves_only_what_they_may_and_brings_only_their_own() {
    let mut table = Table::new("Harrow Vale", 7);
    let (site, floor) = (table.map().site, table.floor());
    let stone = table
        .map()
        .materials
        .iter()
        .position(|m| m == "build:stone-block")
        .unwrap();
    let wall = json!({"site": site, "act": {"Brush": {"edit": {"op": {"Fill": stone},
        "shape": {"Box": {"min": [O + 40, floor + 1, O + 64], "max": [O + 90, floor + 12, O + 65]}}}}}});
    done(&mut table.gm, "vtt.map-build", wall);
    let lurker = table.add("Lurker", O + 60, O + 80);
    let (player, mut guest) = table.guest();
    let own =
        json!({"name": "Bo", "site": site, "at": [O + 60, floor + 1, O + 58], "player": player});
    assert_eq!(
        act(&mut guest, MAP, "vtt.map-add", own),
        IntentResult::Accepted
    );
    let bo = table.body("Bo");
    let apart = json!({"body": bo, "at": [O + 60, floor + 1, O + 58]});
    done(&mut table.gm, "vtt.map-move", apart);

    let mine = saved(&mut guest, json!({"Character": {"body": bo}}));
    assert!(character(&mine).body.is_some());
    refused(
        &mut guest,
        "vtt.file-save",
        json!({"Character": {"body": lurker}}),
    );

    let area = json!({"Map": {"area": {"site": site, "min": [O + 56, floor, O + 60], "max": [O + 68, floor + 1, O + 90]}}});
    let seen = saved(&mut guest, area.clone());
    let all = saved(&mut table.gm, area);
    let filled = |bytes: &[u8]| match Envelope::read(bytes).unwrap().asset {
        Asset::Map(map) => {
            let held: u32 = map
                .runs
                .iter()
                .filter(|run| run.1 > 0)
                .map(|run| run.0)
                .sum();
            (map.size, held)
        },
        other => panic!("not a map: {other:?}"),
    };
    assert_eq!(filled(&all).0[2], 30);
    assert!(
        filled(&seen).0[2] <= 5,
        "nothing behind the wall: {:?}",
        filled(&seen)
    );

    let before = table.names();
    let journal = serde_json::to_vec(&json!({"format": "isocosm.asset", "version": 1,
        "kind": "journal", "asset": {"entries": [{"kind": "Note", "name": "Forged"}]}}))
    .unwrap();
    let bring = json!({"name": "j.isocosm", "data": pack(&journal)});
    refused(&mut guest, "vtt.file-bring", bring);
    let place = json!({"name": "m.isocosm", "data": pack(&all), "site": site, "at": [O + 20, floor + 1, O + 20]});
    refused(&mut guest, "vtt.file-bring", place);
    assert_eq!(table.names(), before);

    let mut away = Table::new("Far Fen", 11);
    let (_, mut visitor) = away.guest();
    let notice = brought(&mut visitor, "Bo.isocosm", &mine, json!({}));
    assert!(matches!(notice, FileNotice::Done { .. }), "{notice:?}");
    assert_eq!(away.names(), ["Bo"]);
    let update = brought(
        &mut visitor,
        "Bo.isocosm",
        &mine,
        json!({"existing": "Update"}),
    );
    assert!(matches!(update, FileNotice::Done { .. }), "{update:?}");
    let (_, mut stranger) = away.guest();
    let steal = json!({"name": "Bo.isocosm", "data": pack(&mine), "existing": "Update"});
    refused(&mut stranger, "vtt.file-bring", steal);
}

#[test]
fn damaged_and_oversized_files_change_nothing() {
    let mut table = Table::new("Harrow Vale", 7);
    let cut = table.world.cut();
    let huge = "A".repeat(isocosm_core::table_files::FILE_LIMIT / 3 * 4 + 8);
    let cases = [
        json!({"name": "a.isocosm", "data": pack(b"not json")}),
        json!({"name": "a.isocosm", "data": "!!!!"}),
        json!({"name": "a.chronicle", "data": pack(b"MESOCHRN\x02\x00garbage")}),
        json!({"name": "a.vox", "data": pack(b"VOX \x96\x00\x00\x00MAIN"), "site": 1, "at": [9, 9, 9]}),
        json!({"name": "a.isocosm", "data": huge}),
        json!({"name": "a.isocosm", "data": pack(br#"{"format":"isocosm.asset","version":9}"#)}),
    ];
    for case in cases {
        let reason = refused(&mut table.gm, "vtt.file-bring", case);
        assert!(!reason.is_empty());
    }
    assert_eq!(table.world.cut(), cut);
}

#[test]
fn a_structure_crosses_campaigns_in_both_forms_and_one_undo_takes_it_back() {
    let mut home = Table::new("Harrow Vale", 7);
    let mut away = Table::new("Far Fen", 11);
    let (site, floor) = (home.map().site, home.floor());
    let plank = home
        .map()
        .materials
        .iter()
        .position(|m| m == "build:plank")
        .unwrap();
    let block = json!({"site": site, "act": {"Brush": {"edit": {"op": {"Fill": plank},
        "shape": {"Box": {"min": [O + 10, floor + 1, O + 10], "max": [O + 80, floor + 4, O + 13]}}}}}});
    done(&mut home.gm, "vtt.map-build", block);
    let area = json!({"site": site, "min": [O + 10, floor + 1, O + 10],
        "max": [O + 80, floor + 4, O + 13]});
    let lossless = saved(&mut home.gm, json!({"Map": {"area": area}}));
    let voxels = saved(&mut home.gm, json!({"Vox": {"area": area}}));
    assert!(voxels.starts_with(b"VOX "));

    let (there, ground) = (away.map().site, away.floor());
    let flat = shown(&mut away.gm, MAP).cells;
    for (name, bytes) in [("wall.isocosm", &lossless), ("wall.vox", &voxels)] {
        let place = json!({"site": there, "at": [O + 50, ground + 1, O + 40]});
        brought(&mut away.gm, name, bytes, place);
        let placed = shown(&mut away.gm, MAP).cells;
        assert_eq!(
            placed.get(&[O + 15, ground + 3, O + 39]),
            Some(&(plank as u16)),
            "{name}"
        );
        assert_eq!(
            placed.get(&[O + 84, ground + 3, O + 41]),
            Some(&(plank as u16)),
            "{name}"
        );
        done(&mut away.gm, "vtt.map-undo", Value::Null);
        assert_eq!(shown(&mut away.gm, MAP).cells, flat, "{name}");
    }
    let outside = json!({"name": "wall.vox", "data": pack(&voxels), "site": there,
        "at": [2, ground + 1, 40]});
    refused(&mut away.gm, "vtt.file-bring", outside);

    let whole = saved(&mut home.gm, json!({"RegionVox": {"site": site}}));
    let models = whole.windows(4).filter(|held| *held == b"XYZI").count();
    let side = isocosm_native::founding::REGION_SIDE as usize;
    assert_eq!(models, (side / 256).pow(2), "one model for each 256 square");
}

#[test]
fn a_living_world_follows_seats_not_camera_motion_and_obeys_the_time_vote() {
    use cosmograph::Execution;
    use std::time::Instant;
    let made = Blank {
        living: true, name: "Vale".into(), seed: 3, edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2], land: Land::Flat,
    }.found().unwrap();
    use isonetry::family::{FamilyHost, FamilyReplica, SessionId};
    let mut authority = FamilyHost::new(SessionId([77; 16]), World::with_sections(made.session, made.sections)).unwrap();
    let mut replica = FamilyReplica::install(authority.checkpoint().unwrap(), &[], Execution::Grouped).unwrap();
    let world = authority.world().share();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(made.host), Seat::Dm).unwrap();
    let first = shown(&mut gm, MAP);
    let map = first.map.unwrap();
    let here = map.site;
    let there = map.neighbours.into_iter().flatten().next().unwrap();
    let entries = world.session().unwrap().entries.len();
    done(&mut gm, "vtt.map-look", json!({"site":here,"at":[O,O]}));
    assert_eq!(world.session().unwrap().entries.len(), entries);
    let mut table = Table { world, gm };
    let (player, mut guest) = table.guest();
    let floor = first.cells.keys().next().unwrap()[1];
    done(&mut guest, "vtt.map-add", json!({
        "name":"Bo", "site":here, "at":[O+60,floor+1,O+58], "player":player
    }));
    done(&mut table.gm, "vtt.map-look", json!({"site":there,"at":[O,O]}));
    let host = table.map();
    let guest_map = shown(&mut guest, MAP).map.unwrap();
    assert_eq!((host.site, guest_map.site), (there, here));
    let sim = table.world.session().unwrap();
    assert!(!sim.sim.settled_places().contains(&here));
    assert!(!sim.sim.settled_places().contains(&there));
    assert_eq!(sim.sim.settled_places().len(), 2);
    assert!(guest_map.wildlife.iter().all(|e| e.site == here));
    assert!(host.wildlife.iter().any(|e| e.site == there));
    assert!(host.wildlife.iter().any(|e| e.site != there));
    assert!(host.people.iter().all(|p| p.name == "Bo"));
    drop(sim);
    assert_ne!(act(&mut guest, MAP, "vtt.sim-off", Value::Null), IntentResult::Accepted);
    done(&mut table.gm, "vtt.sim-off", Value::Null);
    assert_eq!(table.world.session().unwrap().sim.daily_running(), Some(false));
    assert!(table.map().wildlife.is_empty());
    let before = table.world.read(|s| cosmograph::digest(&s.sim.state().population)).unwrap();
    done(&mut table.gm, "vtt.propose-month", Value::Null);
    assert_ne!(act(&mut table.gm, MAP, "vtt.advance", Value::Null), IntentResult::Accepted);
    done(&mut guest, "vtt.consent", Value::Null);
    done(&mut table.gm, "vtt.advance", Value::Null);
    assert_eq!(before, table.world.read(|s| cosmograph::digest(&s.sim.state().population)).unwrap());
    let paused = table.world.save().unwrap();
    let frozen = World::resume(cosmograph_host::save::WorldSave::decode(&paused.encode().unwrap()).unwrap(), Execution::Grouped).unwrap();
    assert_eq!(frozen.session().unwrap().sim.daily_running(), Some(false));
    assert_eq!(frozen.cut().unwrap(), table.world.cut().unwrap());
    for accepted in authority.drain_records() { replica.apply(accepted).unwrap(); }
    assert_eq!(replica.snapshot().unwrap().save, paused);
    done(&mut table.gm, "vtt.sim-on", Value::Null);
    assert_eq!(table.world.session().unwrap().sim.settled_places().len(), 2);
    done(&mut table.gm, "vtt.propose-month", Value::Null);
    done(&mut guest, "vtt.consent", Value::Null);
    let mut last = std::collections::BTreeMap::from_iter(cosmograph::profile_totals());
    let mut report = |stage: &str| {
        for (label, totals) in cosmograph::profile_totals() {
            let prior = last.insert(label.clone(), totals).unwrap_or_default();
            let ns = totals[0] - prior[0];
            if ns != 0 {
                eprintln!("month {stage} {label} {} {ns}ns", totals[1] - prior[1]);
            }
        }
    };
    let start = Instant::now();
    done(&mut table.gm, "vtt.advance", Value::Null);
    eprintln!("host month {:?}", start.elapsed());
    report("host");
    let start = Instant::now();
    let changes = authority.drain_records();
    assert!(!changes.is_empty());
    for accepted in changes { replica.apply(accepted).unwrap(); }
    eprintln!("guest records {:?}", start.elapsed());
    report("guest");
    let hosted = table.world.save().unwrap();
    assert_eq!(replica.snapshot().unwrap().save, hosted);
    assert_eq!(hosted.native.tick - paused.native.tick, 43_830);
    assert_eq!(table.world.session().unwrap().sim.biological_tick(), hosted.native.genesis.started + 43_830);
    eprintln!("living month hash: {}", hosted.native.state_hash);
    let copy = table.world.save().unwrap().encode().unwrap();
    report("snapshot");
    let start = Instant::now();
    let restored = World::resume(cosmograph_host::save::WorldSave::decode(&copy).unwrap(), Execution::Grouped).unwrap();
    eprintln!("guest snapshot restore {:?}", start.elapsed());
    report("restore");
    assert_eq!(restored.cut().unwrap(), table.world.cut().unwrap());
    let mut seat = VttEndpoint::for_table(&restored, ParticipantHandle(player), Seat::Player).unwrap();
    assert_eq!(shown(&mut seat, MAP).map, shown(&mut guest, MAP).map);
    month::reopen(&table.world, &hosted);
}

#[test]
fn a_guest_sees_nearby_wildlife_but_not_the_gms_distant_figures() {
    let made = Blank {
        living: true, name: "Vale".into(), seed: 3, edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2], land: Land::Flat,
    }.found().unwrap();
    let world = World::with_sections(made.session, made.sections);
    let gm = VttEndpoint::for_table(&world, ParticipantHandle(made.host), Seat::Dm).unwrap();
    let mut table = Table { world, gm };
    let first = shown(&mut table.gm, MAP);
    let floor = first.cells.keys().next().unwrap()[1];
    let map = first.map.unwrap();
    let here = map.site;
    let residents: Vec<_> = map.wildlife.iter().filter(|w| w.site == here).collect();
    let near = residents.iter().min_by_key(|w| w.at[1].abs_diff(floor + 1)).unwrap();
    let [x, _, z] = near.at;
    let (player, mut guest) = table.guest();
    done(&mut table.gm, "vtt.map-add", json!({
        "name":"Bo", "site":here, "at":[x + 4, floor + 1, z], "player":player
    }));
    let there = map.neighbours.iter().flatten().copied().next().unwrap();
    done(&mut table.gm, "vtt.map-look", json!({"site":there, "at":[O,O]}));
    assert!(table.map().wildlife.iter().any(|e| e.site == there));
    let seen = shown(&mut guest, MAP).map.unwrap().wildlife;
    eprintln!("guest sees {} of {} local wild lives at {:?}, floor {floor}", seen.len(), residents.len(), near.at);
    assert!(residents.len() > 1);
    assert_eq!(seen.as_slice(), std::slice::from_ref(*near));
}
