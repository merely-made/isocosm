use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest};
use cosmograph::Command;
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_map::{CHUNK_VALUE, Cell, MAP_VALUE, MapChunk, TableMap};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::{MAP, VttEndpoint, vtt_payload};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

struct Shown {
    snapshot: ProjectionSnapshot,
    map: Option<TableMap>,
    chunks: BTreeMap<[i64; 2], MapChunk>,
    bytes: usize,
}

impl Shown {
    fn read(endpoint: &mut VttEndpoint) -> Self {
        let offers = endpoint.describe().projections;
        let offer = offers.into_iter().find(|o| o.request.session.0 == MAP).unwrap();
        let snapshot = endpoint.snapshot(offer.request).unwrap();
        let (mut map, mut chunks, mut bytes) = (None, BTreeMap::new(), 0);
        for offer in snapshot.presentation.offers.values().flatten() {
            let request = ResourceRequest {
                session: snapshot.session.clone(),
                resource: offer.resource.clone(),
            };
            let resource = endpoint.resource(request).unwrap().bytes;
            bytes += resource.len();
            let card: PortableCardV1 = serde_json::from_slice(&resource).unwrap();
            for value in card.values {
                if value.label == MAP_VALUE {
                    map = Some(serde_json::from_str(&value.value).unwrap());
                } else if value.label == CHUNK_VALUE {
                    let chunk: MapChunk = serde_json::from_str(&value.value).unwrap();
                    assert!(chunk.fits());
                    chunks.insert(chunk.at, chunk);
                }
            }
        }
        Self { snapshot, map, chunks, bytes }
    }

    fn actions(&self) -> BTreeSet<String> {
        let offers = self.snapshot.presentation.offers.values().flatten();
        offers
            .flat_map(|o| o.semantics.actions.iter().map(|a| a.intent.0.clone()))
            .collect()
    }

    fn cells(&self) -> BTreeMap<Cell, u16> {
        self.chunks.values().flat_map(MapChunk::cells).collect()
    }

    fn invoke(&self, endpoint: &mut VttEndpoint, intent: &str, payload: Value) -> IntentResult {
        let (target, _) = self.snapshot.scene.active_items_in_order().into_iter().next().unwrap();
        let bytes = if payload.is_null() { Vec::new() } else { payload.to_string().into_bytes() };
        endpoint
            .invoke(IntentInvocation {
                session: self.snapshot.session.clone(),
                target,
                observed_epoch: self.snapshot.scene.epoch,
                observed_revision: self.snapshot.scene.revision,
                payload: vtt_payload(intent, &bytes).unwrap(),
                intent: intent.into(),
            })
            .unwrap()
    }
}

fn table() -> (World, u64) {
    let blank = Blank {
        living: false,
        name: "Harrow Vale".into(),
        seed: 7,
        edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: Land::Flat,
    };
    let table = blank.found().unwrap();
    (World::with_sections(table.session, table.sections), table.host)
}

const O: i64 = isocosm_native::founding::REGION_SIDE as i64 / 2 - 64;

fn at(x: i64, y: i64, z: i64) -> Cell {
    [x + O, y, z + O]
}

fn fill(site: u64, material: usize, min: Cell, max: Cell) -> Value {
    json!({"site": site, "act": {"Brush": {
        "edit": {"op": {"Fill": material}, "shape": {"Box": {"min": min, "max": max}}}}}})
}

#[test]
fn a_gm_builds_undoes_and_moves_people_from_the_map() {
    let (world, host) = table();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let clock = Instant::now();
    let first = Shown::read(&mut gm);
    eprintln!("first map in {:?}, {} bytes", clock.elapsed(), first.bytes);
    let map = first.map.as_ref().unwrap();
    assert_eq!(first.chunks.len(), 64);
    assert!(map.gm && map.build && map.people.is_empty());
    assert_eq!(map.regions.len(), 4);
    let addresses: std::collections::BTreeSet<_> = map.regions.iter().map(|r| r.address.as_deref().unwrap()).collect();
    assert_eq!(addresses.len(), 4);
    assert!(addresses.iter().all(|words| words.split_whitespace().count() == 3));
    assert_eq!(first.cells().len(), 128 * 128, "flat ground shows only its surface");
    let floor = first.cells().keys().next().unwrap()[1];
    let plank = map.materials.iter().position(|m| m == "build:plank").unwrap();
    let held = json!({"site": map.site, "at": [O + 64, O + 64]});
    assert_eq!(first.invoke(&mut gm, "vtt.map-look", held), IntentResult::Accepted);
    let first = Shown::read(&mut gm);
    let map = first.map.as_ref().unwrap();

    let act = fill(map.site, plank, at(60, floor + 1, 60), at(66, floor + 4, 61));
    assert_eq!(first.invoke(&mut gm, "vtt.map-build", act), IntentResult::Accepted);
    let clock = Instant::now();
    let built = Shown::read(&mut gm);
    eprintln!("map after an edit in {:?}", clock.elapsed());
    let cells = built.cells();
    assert_eq!(cells.get(&at(60, floor + 3, 60)), Some(&(plank as u16)));
    let changed = built.chunks.iter().filter(|(at, c)| first.chunks.get(*at) != Some(c)).count();
    assert_eq!(changed, 2, "only the chunks the wall crosses change");

    let place = json!({"name": "Ada Fen", "site": map.site, "at": at(56, floor + 1, 60)});
    assert_eq!(built.invoke(&mut gm, "vtt.map-add", place), IntentResult::Accepted);
    let peopled = Shown::read(&mut gm);
    let ada = peopled.map.as_ref().unwrap().people[0].clone();
    assert_eq!((ada.name.as_str(), ada.at), ("Ada Fen", Some(at(56, floor + 1, 60))));

    let stale = built.invoke(
        &mut gm,
        "vtt.map-move",
        json!({"body": ada.body, "at": at(56, floor + 1, 66)}),
    );
    assert_eq!(stale, IntentResult::Accepted, "a map act outlives another person's change");
    let moved = Shown::read(&mut gm);
    let person = &moved.map.as_ref().unwrap().people[0];
    assert_eq!((person.at, person.quarter), (Some(at(56, floor + 1, 66)), 0));

    assert!(moved.actions().contains("vtt.map-undo"));
    assert_eq!(moved.invoke(&mut gm, "vtt.map-undo", Value::Null), IntentResult::Accepted);
    let undone = Shown::read(&mut gm);
    assert_eq!(undone.cells(), first.cells());
    assert_eq!(undone.map.as_ref().unwrap().people[0].at, Some(at(56, floor + 1, 66)));
    assert_eq!(undone.invoke(&mut gm, "vtt.map-redo", Value::Null), IntentResult::Accepted);
    assert_eq!(Shown::read(&mut gm).cells(), cells);

    let aside = Shown::read(&mut gm);
    assert_eq!(aside.invoke(&mut gm, "vtt.map-set-aside", json!(ada.body)), IntentResult::Accepted);
    let without = Shown::read(&mut gm);
    assert_eq!(without.map.as_ref().unwrap().people[0].at, None);
    let back = json!({"body": ada.body, "at": at(58, floor + 1, 58)});
    assert_eq!(without.invoke(&mut gm, "vtt.map-move", back), IntentResult::Accepted);
    let look = json!({"site": 3, "at": [20, 20]});
    assert_eq!(without.invoke(&mut gm, "vtt.map-look", look), IntentResult::Accepted);
    assert_eq!(Shown::read(&mut gm).map.unwrap().site, 3);
}

#[test]
fn a_player_brings_a_character_sees_by_sight_and_builds_only_when_let() {
    let (world, host) = table();
    let joined = world.command(Command::Join).unwrap();
    let player: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let mut guest = VttEndpoint::for_table(&world, ParticipantHandle(player), Seat::Player).unwrap();
    let waiting = Shown::read(&mut guest);
    assert!(waiting.map.is_none() && waiting.actions().contains("vtt.map-join"));

    let ground = Shown::read(&mut gm);
    let map = ground.map.clone().unwrap();
    let floor = ground.cells().keys().next().unwrap()[1];
    let stone = map.materials.iter().position(|m| m == "build:stone-block").unwrap();
    let wall = fill(map.site, stone, at(40, floor + 1, 64), at(90, floor + 12, 65));
    assert_eq!(ground.invoke(&mut gm, "vtt.map-build", wall), IntentResult::Accepted);

    let other = json!({"name": "Bo", "site": map.site, "at": at(60, floor + 1, 58)});
    assert!(matches!(
        waiting.invoke(&mut guest, "vtt.map-add", other),
        IntentResult::Rejected { .. }
    ));
    let own = json!({"name": "Bo", "site": map.site, "at": at(60, floor + 1, 58), "player": player});
    let gm_view = Shown::read(&mut gm);
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-add", own), IntentResult::Accepted);
    let hidden = json!({"name": "Lurker", "site": map.site, "at": at(60, floor + 1, 80)});
    let gm_view = Shown::read(&mut gm);
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-add", hidden), IntentResult::Accepted);

    let clock = Instant::now();
    let seen = Shown::read(&mut guest);
    eprintln!("a player's map in {:?}, {} bytes", clock.elapsed(), seen.bytes);
    let view = seen.map.as_ref().unwrap();
    for region in &view.regions {
        let host = map.regions.iter().find(|r| r.site == region.site).unwrap();
        assert!(region.address.is_some());
        assert_eq!(region.address, host.address);
    }
    let reopened = World::resume(world.save().unwrap(), cosmograph::Execution::Grouped).unwrap();
    for (who, seat, before) in [(host, Seat::Dm, &map), (player, Seat::Player, view)] {
        let mut endpoint = VttEndpoint::for_table(&reopened, ParticipantHandle(who), seat).unwrap();
        let shown = Shown::read(&mut endpoint);
        let after = shown.map.as_ref().unwrap();
        assert_eq!(after.regions, before.regions);
        let current = after.regions.iter().find(|r| r.site == after.site).unwrap();
        let address = current.address.as_ref().unwrap();
        let found = after.regions.iter().find(|r| r.address.as_ref() == Some(address)).unwrap();
        let look = json!({"site": found.site, "at": after.focus});
        assert_eq!(shown.invoke(&mut endpoint, "vtt.map-look", look), IntentResult::Accepted);
    }
    let names: Vec<_> = view.people.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Bo"], "the wall hides whoever stands behind it");
    let cells = seen.cells();
    assert!(cells.contains_key(&at(60, floor, 50)) && cells.contains_key(&at(60, floor, 10)));
    assert!(!cells.contains_key(&at(60, floor, 80)), "ground behind the wall stays hidden");
    assert!(!view.build && !seen.actions().contains("vtt.map-build"));

    let body = view.people[0].body;
    let through = json!({"body": body, "at": at(60, floor + 1, 80)});
    assert!(matches!(
        seen.invoke(&mut guest, "vtt.map-move", through),
        IntentResult::Rejected { .. }
    ));
    let along = json!({"body": body, "at": at(50, floor + 1, 58)});
    assert_eq!(seen.invoke(&mut guest, "vtt.map-move", along), IntentResult::Accepted);

    let gm_view = Shown::read(&mut gm);
    let permit = json!({"player": player, "may": true});
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-builder", permit), IntentResult::Accepted);
    let allowed = Shown::read(&mut guest);
    assert!(allowed.map.as_ref().unwrap().build);
    let bench = fill(map.site, stone, at(46, floor + 1, 58), at(48, floor + 2, 59));
    assert_eq!(allowed.invoke(&mut guest, "vtt.map-build", bench), IntentResult::Accepted);
    let gm_view = Shown::read(&mut gm);
    let refuse = json!({"player": player, "may": false});
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-builder", refuse), IntentResult::Accepted);
    assert!(!Shown::read(&mut guest).map.unwrap().build);

    let gm_view = Shown::read(&mut gm);
    let intervene = json!({"body": body, "at": at(44, floor + 1, 50)});
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-move", intervene), IntentResult::Accepted);
    let take_back = json!({"body": body});
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-assign", take_back), IntentResult::Accepted);
    let asked = Shown::read(&mut guest);
    assert!(asked.map.as_ref().unwrap().people[0].ask.is_some(), "their player is asked first");
    let yes = json!({"body": body, "yes": true});
    assert_eq!(asked.invoke(&mut guest, "vtt.map-answer", yes), IntentResult::Accepted);
    assert!(Shown::read(&mut guest).map.is_none());
    let hand_over = json!({"body": body, "player": player});
    assert_eq!(gm_view.invoke(&mut gm, "vtt.map-assign", hand_over), IntentResult::Accepted);
    assert_eq!(Shown::read(&mut guest).map.unwrap().people[0].body, body);
}

#[test]
fn someone_with_no_character_joins_beside_the_others() {
    let (world, host) = table();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let mut guests = Vec::new();
    for name in ["Bo", "Cass"] {
        let joined = world.command(Command::Join).unwrap();
        let player: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
        let mut guest =
            VttEndpoint::for_table(&world, ParticipantHandle(player), Seat::Player).unwrap();
        let waiting = Shown::read(&mut guest);
        let join = json!({"name": name, "look": "knight"});
        assert_eq!(waiting.invoke(&mut guest, "vtt.map-join", join), IntentResult::Accepted);
        let shown = Shown::read(&mut guest);
        assert!(!shown.actions().contains("vtt.map-join"));
        guests.push((guest, shown.map.unwrap()));
    }
    let people = Shown::read(&mut gm).map.unwrap().people;
    assert_eq!(people.len(), 2);
    assert!(people.iter().all(|p| p.tags.contains(&"look:knight".to_owned())));
    let [a, b] = [0, 1].map(|n| people[n].at.unwrap());
    assert!((0..3).any(|k| (3..=6).contains(&a[k].abs_diff(b[k]))), "{a:?} {b:?}");
    assert_eq!(guests[1].1.people.len(), 2, "they arrive in sight of each other");
}

#[test]
fn paint_changes_the_surface_and_undoes_as_one_stroke() {
    let (world, host) = table();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let first = Shown::read(&mut gm);
    let map = first.map.clone().unwrap();
    let floor = first.cells().keys().next().unwrap()[1];
    let brick = map.materials.iter().position(|m| m == "build:brick").unwrap();
    let step = fill(map.site, brick - 1, at(62, floor + 1, 60), at(64, floor + 3, 64));
    assert_eq!(first.invoke(&mut gm, "vtt.map-build", step), IntentResult::Accepted);
    let before = Shown::read(&mut gm);
    let paint = json!({
        "site": map.site, "min": at(60, floor, 60), "max": at(64, floor + 1, 64),
        "normal": [0, 1, 0], "material": brick,
    });
    assert_eq!(before.invoke(&mut gm, "vtt.map-paint", paint), IntentResult::Accepted);
    let after = Shown::read(&mut gm);
    let cells = after.cells();
    assert_eq!(cells[&at(60, floor, 60)], brick as u16);
    assert_eq!(cells[&at(63, floor + 2, 63)], brick as u16, "paint climbs the step");
    assert!(!cells.contains_key(&at(60, floor + 1, 60)), "paint fills no air");
    assert_eq!(after.invoke(&mut gm, "vtt.map-undo", Value::Null), IntentResult::Accepted);
    assert_eq!(Shown::read(&mut gm).cells(), before.cells());

    let (x, z, y) = (80 + O, 80 + O, floor + 1);
    let (far_x, far_z) = (90 + O, 95 + O);
    let points = [
        [x, y, z + 1], [far_x, y, z + 1], [far_x - 1, y, z], [far_x - 1, y, far_z],
        [far_x, y, far_z - 1], [x, y, far_z - 1], [x + 1, y, far_z], [x + 1, y, z],
    ];
    let room = json!({"site": map.site, "act": {"Brush": {"edit": {
        "op": {"Fill": brick},
        "shape": {"Wall": {"points": points, "thickness": 1, "height": 10}}}}}});
    assert_eq!(before.invoke(&mut gm, "vtt.map-build", room), IntentResult::Accepted);
    let cells = Shown::read(&mut gm).cells();
    for cx in x - 2..far_x + 2 {
        for cz in z - 2..far_z + 2 {
            let ring = (x..far_x).contains(&cx) && (z..far_z).contains(&cz)
                && (cx < x + 2 || cx >= far_x - 2 || cz < z + 2 || cz >= far_z - 2);
            assert_eq!(cells.contains_key(&[cx, y + 9, cz]), ring, "{cx} {cz}");
        }
    }
}

#[test]
fn a_character_walks_over_an_edge_into_the_next_region() {
    let (world, host) = table();
    let joined = world.command(Command::Join).unwrap();
    let player: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let mut guest = VttEndpoint::for_table(&world, ParticipantHandle(player), Seat::Player).unwrap();
    let ground = Shown::read(&mut gm);
    let floor = ground.cells().keys().next().unwrap()[1];
    let map = ground.map.clone().unwrap();
    let (home, last) = (map.site, map.side - 1);
    let side = map.neighbours.iter().position(Option::is_some).unwrap();
    let next = map.neighbours[side].unwrap();
    let outside = map.neighbours.iter().position(Option::is_none).unwrap();
    let near = |side: usize, away: i64| match side {
        0 => [300, floor + 1, away],
        1 => [last - away, floor + 1, 300],
        2 => [300, floor + 1, last - away],
        _ => [away, floor + 1, 300],
    };
    for (name, at, played) in
        [("Bo", near(side, 3), Some(player)), ("Ada", near(outside, 1), None)]
    {
        let new = json!({"name": name, "site": home, "at": at, "player": played});
        let seen = Shown::read(&mut gm);
        assert_eq!(seen.invoke(&mut gm, "vtt.map-add", new), IntentResult::Accepted);
    }
    let named = |shown: &Shown, name: &str| {
        let people = &shown.map.as_ref().unwrap().people;
        people.iter().find(|person| person.name == name).unwrap().clone()
    };
    let refused = |endpoint: &mut VttEndpoint, payload: Value| {
        match Shown::read(endpoint).invoke(endpoint, "vtt.map-move", payload) {
            IntentResult::Rejected { reason, .. } => reason,
            other => panic!("the move was not refused: {other:?}"),
        }
    };
    let moved = |endpoint: &mut VttEndpoint, payload: Value| {
        let result = Shown::read(endpoint).invoke(endpoint, "vtt.map-move", payload.clone());
        assert_eq!(result, IntentResult::Accepted, "{payload}");
    };
    let seen = Shown::read(&mut gm);
    let (bo, ada) = (named(&seen, "Bo").body, named(&seen, "Ada").body);
    assert!(refused(&mut gm, json!({"body": ada, "over": outside})).contains("world ends"));
    assert!(refused(&mut gm, json!({"body": ada, "over": side})).contains("edge"));
    let straight = json!({"body": bo, "at": [500, floor + 1, 500], "site": next});
    assert!(refused(&mut guest, straight).contains("GM"));

    moved(&mut guest, json!({"body": bo, "over": side}));
    let across = Shown::read(&mut guest);
    assert_eq!(across.map.as_ref().unwrap().site, next, "their map follows them");
    assert!(!across.cells().is_empty());
    let landed = near((side + 2) % 4, 1);
    assert_eq!(named(&across, "Bo").at, Some(landed));

    let behind = Shown::read(&mut gm);
    assert_eq!(behind.map.as_ref().unwrap().site, home, "the GM keeps looking where they were");
    let spot = named(&behind, "Bo");
    assert_eq!((spot.at, spot.elsewhere), (None, Some((next, [landed[0], landed[2]]))));
    let onto = json!({"body": ada, "at": landed, "site": next});
    assert!(refused(&mut gm, onto).contains("standing there"));
    let beside = json!({"body": ada, "at": near(side, 1)});
    moved(&mut gm, beside);
    moved(&mut gm, json!({"body": ada, "over": side}));
    let followed = Shown::read(&mut gm);
    let after = named(&followed, "Ada").at.unwrap();
    assert_ne!(after, landed, "nobody lands on someone else");
    assert!((0..3).all(|k| after[k].abs_diff(landed[k]) <= 3), "{after:?} {landed:?}");
    let look = json!({"site": home, "at": [300, 300]});
    assert_eq!(followed.invoke(&mut gm, "vtt.map-look", look), IntentResult::Accepted);
    moved(&mut gm, json!({"body": ada, "at": [500, floor + 1, 500], "site": next}));
    assert_eq!(named(&Shown::read(&mut gm), "Ada").elsewhere, Some((next, [500, 500])));

    moved(&mut gm, json!({"body": bo, "over": (side + 2) % 4}));
    let returned = Shown::read(&mut gm);
    assert_eq!(returned.map.as_ref().unwrap().site, home);
    assert_eq!(named(&returned, "Bo").at, Some(near(side, 1)));
    assert_eq!(Shown::read(&mut guest).map.unwrap().site, home);
}

#[test]
fn a_wall_on_either_side_of_an_edge_stops_a_player() {
    let (world, host) = table();
    let joined = world.command(Command::Join).unwrap();
    let player: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let mut guest = VttEndpoint::for_table(&world, ParticipantHandle(player), Seat::Player).unwrap();
    let ground = Shown::read(&mut gm);
    let floor = ground.cells().keys().next().unwrap()[1];
    let map = ground.map.clone().unwrap();
    let (home, last) = (map.site, map.side - 1);
    let side = map.neighbours.iter().position(Option::is_some).unwrap();
    let next = map.neighbours[side].unwrap();
    let near = |side: usize, away: i64, along: i64, up: i64| match side {
        0 => [along, floor + up, away],
        1 => [last - away, floor + up, along],
        2 => [along, floor + up, last - away],
        _ => [away, floor + up, along],
    };
    let stone = map.materials.iter().position(|m| m == "build:stone-block").unwrap();
    let wall = |site: u64, side: usize, away: i64, along: i64| {
        let (a, b) = (near(side, away, along - 30, 1), near(side, away, along + 30, 12));
        fill(site, stone, [0, 1, 2].map(|k| a[k].min(b[k])), [0, 1, 2].map(|k| a[k].max(b[k]) + 1))
    };
    let accepted = |endpoint: &mut VttEndpoint, intent: &str, payload: Value| {
        let result = Shown::read(endpoint).invoke(endpoint, intent, payload.clone());
        assert_eq!(result, IntentResult::Accepted, "{intent} {payload}");
    };
    let refused = |endpoint: &mut VttEndpoint, payload: Value| {
        match Shown::read(endpoint).invoke(endpoint, "vtt.map-move", payload) {
            IntentResult::Rejected { reason, .. } => reason,
            other => panic!("the move was not refused: {other:?}"),
        }
    };
    let new = json!({"name": "Bo", "site": home, "at": near(side, 3, 300, 1), "player": player});
    accepted(&mut gm, "vtt.map-add", new);
    let bo = Shown::read(&mut gm).map.unwrap().people[0].body;
    accepted(&mut gm, "vtt.map-build", wall(home, side, 1, 300));
    let over = json!({"body": bo, "over": side});
    assert!(refused(&mut guest, over.clone()).contains("in the way"));
    accepted(&mut guest, "vtt.map-move", json!({"body": bo, "at": near(side, 3, 300, 9)}));
    assert!(refused(&mut guest, over.clone()).contains("in the way"), "a leap does not clear it");

    accepted(&mut gm, "vtt.map-move", json!({"body": bo, "at": near(side, 3, 600, 1)}));
    accepted(&mut gm, "vtt.map-look", json!({"site": next, "at": [600, 600]}));
    accepted(&mut gm, "vtt.map-build", wall(next, (side + 2) % 4, 0, 600));
    assert!(refused(&mut guest, over.clone()).contains("in the way"));

    accepted(&mut gm, "vtt.map-look", json!({"site": home, "at": [300, 300]}));
    accepted(&mut gm, "vtt.map-move", json!({"body": bo, "at": near(side, 3, 300, 1)}));
    accepted(&mut gm, "vtt.map-move", over.clone());
    assert_eq!(Shown::read(&mut guest).map.unwrap().site, next, "a GM may send them past a wall");

    let roof = |site: u64, side: usize| {
        let (a, b) = (near(side, 0, 880, 8), near(side, 15, 920, 8));
        let least = [0, 1, 2].map(|k| a[k].min(b[k]));
        fill(site, stone, least, [0, 1, 2].map(|k| a[k].max(b[k]) + 1))
    };
    accepted(&mut gm, "vtt.map-build", roof(next, (side + 2) % 4));
    let back = json!({"body": bo, "at": near(side, 3, 900, 1), "site": home});
    accepted(&mut gm, "vtt.map-move", back);
    accepted(&mut gm, "vtt.map-look", json!({"site": home, "at": [900, 900]}));
    accepted(&mut gm, "vtt.map-build", roof(home, side));
    accepted(&mut guest, "vtt.map-move", over);
    let map = Shown::read(&mut guest).map.unwrap();
    assert_eq!((map.site, map.people[0].at.unwrap()[1]), (next, floor + 1), "under the roof");
}
