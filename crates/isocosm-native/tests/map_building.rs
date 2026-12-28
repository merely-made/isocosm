use chirograph::{IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest};
use cosmograph::Command;
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_map::{
    CATALOG_VALUE, CHUNK_VALUE, Cell, MAP_VALUE, MapChunk, MapObject, OBJECTS_VALUE,
    PieceKind, STRUCTURES_VALUE, Structure, TableMap,
};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::{MAP, VttEndpoint, vtt_payload};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Instant;

struct Shown {
    snapshot: ProjectionSnapshot,
    map: Option<TableMap>,
    cells: BTreeMap<Cell, u16>,
    objects: Vec<MapObject>,
    saved: Vec<Structure>,
    catalog: Vec<String>,
}

impl Shown {
    fn read(endpoint: &mut VttEndpoint) -> Self {
        let offers = endpoint.describe().projections;
        let offer = offers.into_iter().find(|o| o.request.session.0 == MAP).unwrap();
        let snapshot = endpoint.snapshot(offer.request).unwrap();
        let mut shown = Self {
            snapshot: snapshot.clone(),
            map: None,
            cells: BTreeMap::new(),
            objects: Vec::new(),
            saved: Vec::new(),
            catalog: Vec::new(),
        };
        for offer in snapshot.presentation.offers.values().flatten() {
            let request = ResourceRequest {
                session: snapshot.session.clone(),
                resource: offer.resource.clone(),
            };
            let resource = endpoint.resource(request).unwrap().bytes;
            let card: PortableCardV1 = serde_json::from_slice(&resource).unwrap();
            for value in card.values {
                let text = value.value.as_str();
                match value.label.as_str() {
                    MAP_VALUE => shown.map = Some(serde_json::from_str(text).unwrap()),
                    CHUNK_VALUE => {
                        let chunk: MapChunk = serde_json::from_str(text).unwrap();
                        shown.cells.extend(chunk.cells());
                    },
                    OBJECTS_VALUE => shown.objects = serde_json::from_str(text).unwrap(),
                    STRUCTURES_VALUE => shown.saved = serde_json::from_str(text).unwrap(),
                    CATALOG_VALUE => shown.catalog = serde_json::from_str(text).unwrap(),
                    _ => {},
                }
            }
        }
        shown
    }

    fn map(&self) -> &TableMap {
        self.map.as_ref().unwrap()
    }

    fn material(&self, key: &str) -> u16 {
        self.map().materials.iter().position(|held| held == key).unwrap() as u16
    }

    fn floor(&self) -> i64 {
        self.cells.keys().next().unwrap()[1]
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

struct Table {
    world: World,
    gm: VttEndpoint,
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
        let made = blank.found().unwrap();
        let host = made.host;
        let world = World::with_sections(made.session, made.sections);
        let gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
        Self { world, gm }
    }

    fn player(&self) -> (u64, VttEndpoint) {
        let joined = self.world.command(Command::Join).unwrap();
        let player: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
        let endpoint =
            VttEndpoint::for_table(&self.world, ParticipantHandle(player), Seat::Player).unwrap();
        (player, endpoint)
    }

    fn look(&mut self) -> Shown {
        Shown::read(&mut self.gm)
    }

    fn act(&mut self, intent: &str, payload: Value) -> Shown {
        let shown = self.look();
        assert_eq!(shown.invoke(&mut self.gm, intent, payload.clone()), IntentResult::Accepted, "{intent} {payload}");
        self.look()
    }
}

#[test]
fn a_piece_is_previewed_data_placed_in_one_step_and_undone_in_one() {
    let mut table = Table::new();
    let first = table.look();
    let (site, floor) = (first.map().site, first.floor());
    let [side, centre] = [first.map().side, first.map().side / 2];
    assert!(side >= 512, "{side}");
    let stone = first.material("build:stone-block");
    let plank = first.material("build:plank");
    for kind in [PieceKind::House, PieceKind::Tower, PieceKind::Oak, PieceKind::Well] {
        let piece = json!({"kind": kind, "size": kind.usual(), "main": stone, "trim": plank});
        let placed = json!({"site": site, "at": [centre, floor + 1, centre], "turns": 1,
            "what": {"Piece": piece}});
        let clock = Instant::now();
        let built = table.act("vtt.map-place", placed);
        eprintln!("{kind:?} placed and shown in {:?}", clock.elapsed());
        assert!(built.cells.keys().any(|at| at[1] > floor), "{kind:?}");
        let back = table.act("vtt.map-undo", Value::Null);
        assert_eq!(back.cells, first.cells, "{kind:?} leaves nothing behind");
        let again = table.act("vtt.map-redo", Value::Null);
        assert_eq!(again.cells, built.cells, "{kind:?}");
        table.act("vtt.map-undo", Value::Null);
    }
}

#[test]
fn a_loose_object_moves_turns_becomes_ground_and_is_removed_with_undo() {
    let mut table = Table::new();
    let first = table.look();
    let (site, floor, c) = (first.map().site, first.floor(), first.map().side / 2);
    let piece = json!({"kind": "Bed", "size": [4, 1, 1],
        "main": first.material("build:log"), "trim": first.material("build:cloth")});
    let placed = json!({"site": site, "at": [c, floor + 1, c], "loose": true,
        "what": {"Piece": piece}});
    let shown = table.act("vtt.map-place", placed);
    let bed = shown.objects[0].clone();
    let span = |object: &MapObject, k: usize| {
        let held: Vec<i64> = object.cells.iter().map(|(at, _)| at[k]).collect();
        held.iter().max().unwrap() - held.iter().min().unwrap() + 1
    };
    assert_eq!((span(&bed, 0), span(&bed, 2)), (4, 8));
    let turned = table.act("vtt.map-object", json!({"site": site, "object": bed.id, "change": {"Turn": 1}}));
    assert_eq!((span(&turned.objects[0], 0), span(&turned.objects[0], 2)), (8, 4));
    assert_eq!(turned.objects[0].id, bed.id);
    let moved = table.act("vtt.map-object",
        json!({"site": site, "object": bed.id, "change": {"Move": [c + 20, floor + 1, c]}}));
    assert!(moved.objects[0].cells.iter().all(|(at, _)| at[0] > c + 10));
    let back = table.act("vtt.map-undo", Value::Null);
    assert_eq!(back.objects[0].cells, turned.objects[0].cells);
    let removed = table.act("vtt.map-object", json!({"site": site, "object": bed.id, "change": "Remove"}));
    assert!(removed.objects.is_empty());
    assert_eq!(removed.cells, first.cells);
    let restored = table.act("vtt.map-undo", Value::Null);
    assert_eq!(restored.objects.len(), 1);
    let set = table.act("vtt.map-object", json!({"site": site, "object": restored.objects[0].id, "change": "Set"}));
    assert!(set.objects.is_empty());
    assert!(set.cells.keys().any(|at| at[1] > floor), "the bed is part of the ground now");
}

#[test]
fn a_kept_copy_is_placed_elsewhere_and_an_item_carries_its_name() {
    let mut table = Table::new();
    let first = table.look();
    let (site, floor, c) = (first.map().site, first.floor(), first.map().side / 2);
    let brick = first.material("build:brick");
    let wall = json!({"site": site, "act": {"Brush": {"edit": {"op": {"Fill": brick},
        "shape": {"Box": {"min": [c, floor + 1, c], "max": [c + 6, floor + 4, c + 1]}}}}}});
    table.act("vtt.map-build", wall);
    let kept = table.act("vtt.map-keep", json!({"site": site, "name": "Garden wall",
        "min": [c - 1, floor + 1, c - 1], "max": [c + 7, floor + 6, c + 3]}));
    assert_eq!((kept.saved[0].name.as_str(), kept.saved[0].size), ("Garden wall", [6, 3, 1]));
    let copy = table.act("vtt.map-place", json!({"site": site, "at": [c + 20, floor + 1, c],
        "turns": 1, "what": {"Structure": "Garden wall"}}));
    let added: Vec<Cell> = copy.cells.iter()
        .filter(|(at, m)| at[0] > c + 10 && **m == brick).map(|(at, _)| *at).collect();
    assert!(!added.is_empty() && added.iter().all(|at| at[0] == c + 20), "{added:?}");
    assert!(copy.catalog.iter().any(|name| name == "Longsword"));
    let item = table.act("vtt.map-place",
        json!({"site": site, "at": [c - 8, floor + 1, c], "what": {"Item": "Longsword"}}));
    assert_eq!(item.objects[0].name, "Longsword");
    let forgotten = table.act("vtt.map-forget", json!("Garden wall"));
    assert!(forgotten.saved.is_empty());
}

#[test]
fn ground_is_raised_lowered_smoothed_levelled_and_flooded() {
    let mut table = Table::new();
    let first = table.look();
    let (site, floor, c) = (first.map().site, first.floor(), first.map().side / 2);
    let top = |shown: &Shown, x: i64, z: i64| {
        shown.cells.keys().filter(|at| at[0] == x && at[2] == z).map(|at| at[1]).max().unwrap()
    };
    let land = |how: &str, at: Cell, step: u8| json!({"site": site, "at": at, "radius": 5, "how": how, "step": step});
    let raised = table.act("vtt.map-land", land("Raise", [c, floor, c], 4));
    assert_eq!(top(&raised, c, c), floor + 4);
    assert!(top(&raised, c + 5, c) > floor && top(&raised, c + 5, c) < floor + 4);
    let smoothed = table.act("vtt.map-land", land("Smooth", [c, floor + 4, c], 1));
    assert!(smoothed.cells != raised.cells);
    let undone = table.act("vtt.map-undo", Value::Null);
    assert_eq!(undone.cells, raised.cells);
    let levelled = table.act("vtt.map-land", land("Level", [c, floor + 2, c], 1));
    assert_eq!((top(&levelled, c, c), top(&levelled, c + 4, c)), (floor + 2, floor + 2));
    assert_eq!(table.act("vtt.map-undo", Value::Null).cells, raised.cells, "one undo");
    table.act("vtt.map-undo", Value::Null);
    let pit = table.act("vtt.map-land", land("Lower", [c, floor, c], 3));
    assert_eq!(top(&pit, c, c), floor - 3);
    let water = pit.material("world:water");
    let wet = table.act("vtt.map-water",
        json!({"site": site, "at": [c, floor - 2, c], "radius": 5, "depth": 2}));
    assert_eq!(wet.cells[&[c, floor - 1, c]], water);
    let dry = table.act("vtt.map-water",
        json!({"site": site, "at": [c, floor - 1, c], "radius": 5, "depth": 2, "remove": true}));
    assert!(dry.cells.values().all(|m| *m != water));
    assert_eq!(table.act("vtt.map-undo", Value::Null).cells, wet.cells);
}

#[test]
fn building_rights_can_be_kept_to_one_region() {
    let mut table = Table::new();
    let (player, mut guest) = table.player();
    let waiting = Shown::read(&mut guest);
    let join = json!({"name": "Bo", "look": "knight"});
    assert_eq!(waiting.invoke(&mut guest, "vtt.map-join", join), IntentResult::Accepted);
    let joined = Shown::read(&mut guest);
    let home = joined.map().site;
    assert!(!joined.map().build && joined.catalog.is_empty());
    let other = (home + 1) % 4;
    let gm = table.act("vtt.map-builder", json!({"player": player, "may": true, "site": other}));
    let held = gm.map().players.iter().find(|p| p.participant == player).unwrap();
    assert_eq!((held.builds, held.region), (true, Some(other)));
    assert!(!Shown::read(&mut guest).map().build, "the right is for another region");
    let elsewhere = Shown::read(&mut guest);
    let chest = json!({"site": home, "at": [10, 100, 10], "what": {"Item": "Torch"}});
    assert!(matches!(elsewhere.invoke(&mut guest, "vtt.map-place", chest), IntentResult::Rejected { .. }));
    table.act("vtt.map-builder", json!({"player": player, "may": true, "site": home}));
    let allowed = Shown::read(&mut guest);
    assert!(allowed.map().build && !allowed.catalog.is_empty());
    let floor = allowed.cells.keys().next().unwrap()[1];
    let [x, z] = allowed.map().focus;
    let torch = json!({"site": home, "at": [x + 6, floor + 1, z], "what": {"Item": "Torch"}});
    assert_eq!(allowed.invoke(&mut guest, "vtt.map-place", torch), IntentResult::Accepted);
    let gm = table.act("vtt.map-builder", json!({"player": player, "may": false}));
    assert!(!gm.map().players.iter().find(|p| p.participant == player).unwrap().builds);
}

#[test]
fn an_unchanged_view_is_not_lifted_again() {
    let mut table = Table::new();
    let clock = Instant::now();
    let first = table.look();
    let cold = clock.elapsed();
    let clock = Instant::now();
    let again = table.look();
    let warm = clock.elapsed();
    eprintln!("first view {cold:?}, unchanged view {warm:?}");
    assert_eq!(first.cells, again.cells);
    assert!(warm < cold / 2, "{warm:?} {cold:?}");
}

#[test]
fn founding_time_by_region_side() {
    for side in [128, 512, 2048, 8192] {
        let blank = Blank {
            living: false,
            name: "Harrow Vale".into(),
            seed: 7,
            edition: PackSet::bundled("ars5").unwrap(),
            regions: [2, 2],
            land: Land::Hills,
        };
        let clock = Instant::now();
        let made = blank.found_sized(side).unwrap();
        let founded = clock.elapsed();
        let host = made.host;
        let world = World::with_sections(made.session, made.sections);
        let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
        let clock = Instant::now();
        let shown = Shown::read(&mut gm);
        eprintln!("side {side}: founded in {founded:?}, first view in {:?}", clock.elapsed());
        assert_eq!(shown.map().side, side as i64);
    }
}
