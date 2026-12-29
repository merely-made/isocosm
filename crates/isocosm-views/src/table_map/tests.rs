use super::*;
use crate::{VttActionView, VttCardValue};
use isocosm_core::table_map::MapRegion;

mod finer;
mod looks;
mod walking;

const FLOOR: i64 = 40;

fn action(id: &str) -> VttActionView {
    VttActionView {
        id: id.into(),
        label: id.into(),
        explanation: String::new(),
        payload_schema: r#"{"type":"object"}"#.into(),
    }
}

fn person(body: u64, at: Cell, players: Vec<u64>) -> MapPerson {
    MapPerson {
        body,
        key: format!("person-{body}"),
        name: format!("Person {body}"),
        at: Some(at),
        quarter: 0,
        players,
        tags: vec!["look:knight".into()],
        movable: true,
        ..MapPerson::default()
    }
}

fn card(id: &str, label: &str, value: String, actions: Vec<VttActionView>) -> VttCardView {
    VttCardView {
        id: id.into(),
        title: "Harrow Vale".into(),
        values: vec![VttCardValue { label: label.into(), value }],
        badges: vec![],
        actions,
    }
}

fn view(revision: u64, blocks: &[(Cell, u16)]) -> VttProjectionView {
    let map = TableMap {
        site: 2,
        side: 512,
        min: [128, 128],
        max: [256, 256],
        datum: 30,
        ceiling: 80,
        focus: [192, 192],
        chart: Vec::new(),
        regions: vec![MapRegion { site: 2, name: "Mill".into(), address: Some("salt ash lake".into()) }],
        cells_per_square: 5,
        materials: ["air", "world:water", "world:soil", "world:rock", "build:brick"]
            .map(str::to_owned)
            .to_vec(),
        people: vec![person(9, [192, FLOOR + 1, 192], vec![]), person(11, [200, FLOOR + 1, 192], vec![1])],
        wildlife: vec![],
        players: vec![],
        me: 1,
        gm: true,
        build: true,
        turn: None,
        neighbours: Default::default(),
    };
    let edits = [
        "build", "paint", "undo", "add", "move", "look", "object", "place", "keep", "land",
        "water", "appearance",
    ];
    let actions = edits.iter().map(|edit| action(&format!("vtt.map-{edit}"))).collect();
    let mut cards = vec![card("0", MAP_VALUE, serde_json::to_string(&map).unwrap(), actions)];
    for x in 0..8 {
        for z in 0..8 {
            let at = [128 + x * 16, 128 + z * 16];
            let ground = (0..16)
                .flat_map(|a| (0..16).map(move |b| ([at[0] + a, FLOOR, at[1] + b], 2)));
            let here = |cell: &&(Cell, u16)| {
                cell.0[0].div_euclid(16) * 16 == at[0] && cell.0[2].div_euclid(16) * 16 == at[1]
            };
            let blocks = blocks.iter().filter(here).copied();
            let chunk = MapChunk::pack(2, at, ground.chain(blocks));
            let text = serde_json::to_string(&chunk).unwrap();
            cards.push(card(&format!("{x}:{z}"), CHUNK_VALUE, text, vec![]));
        }
    }
    VttProjectionView { id: MAP.into(), label: "Map".into(), epoch: 1, revision, cards }
}

fn ui(blocks: &[(Cell, u16)]) -> UiState {
    let mut ui = UiState::default();
    ui.viewport = (1328., 800.);
    ui.set_vtt_projections(vec![view(1, blocks)]);
    ui
}

fn over(ui: &UiState, at: Cell, height: f32) -> (f32, f32) {
    let shown = ui.table_map.shown.as_ref().unwrap();
    let [x, y, z] = shown.local(at).map(|v| v as f32 + 0.5);
    ui.map_pixel([x, y - 0.5 + height, z]).unwrap()
}

fn payload(ui: &mut UiState) -> (String, serde_json::Value) {
    let request = ui.vtt_action_request.take().expect("an action was asked for");
    assert_eq!((request.projection.as_str(), request.epoch, request.revision), (MAP, 1, 1));
    (request.action, serde_json::from_slice(&request.payload).unwrap())
}

#[test]
fn every_quarter_turn_picks_the_block_under_the_pointer() {
    let wall = [([190, FLOOR + 1, 190], 4), ([190, FLOOR + 2, 190], 4)];
    let mut ui = ui(&wall);
    for quarter in 0..4 {
        ui.table_map.camera.quarter = quarter;
        for at in [[192, FLOOR, 200], [184, FLOOR, 192], [190, FLOOR + 2, 190]] {
            let hit = ui.map_hit(over(&ui, at, 1.)).unwrap();
            assert_eq!((hit.at, hit.normal), (at, [0, 1, 0]), "quarter {quarter}");
        }
    }
    ui.table_map.camera.quarter = 0;
    let shown = ui.table_map.shown.clone().unwrap();
    let side = ui.map_hit(over(&ui, [190, FLOOR + 1, 190], 0.4)).unwrap();
    assert_eq!(side.at, [190, FLOOR + 1, 190]);
    assert_eq!(side.normal[1], 0, "the lower block shows only its sides");
    assert_eq!(shown.material(side.open()), 0);
}

#[test]
fn a_drag_builds_one_snapped_block_and_leaves_the_floor_whole() {
    let mut ui = ui(&[]);
    ui.table_map.side = Side::Build;
    let (from, to) = (over(&ui, [191, FLOOR, 191], 1.), over(&ui, [198, FLOOR, 191], 1.));
    ui.map_press(from);
    ui.map_drag(to);
    let shown = ui.table_map.shown.clone().unwrap();
    let ghost = ui.map_stroke().unwrap().cells(&shown).unwrap();
    assert_eq!(ghost.len(), 10 * 5 * 5);
    ui.map_release(to);
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-build");
    assert_eq!(sent["site"], 2);
    let edit = &sent["act"]["Brush"]["edit"];
    assert_eq!(edit["op"]["Fill"], 3);
    let corners = serde_json::json!({
        "min": [190, FLOOR + 1, 190], "max": [200, FLOOR + 6, 195]
    });
    assert_eq!(edit["shape"]["Box"], corners);
}

#[test]
fn a_room_is_one_wall_and_paint_keeps_to_the_surface() {
    let mut ui = ui(&[]);
    ui.table_map.side = Side::Build;
    ui.table_map.tool.shape = ToolShape::Walls;
    let (from, to) = (over(&ui, [181, FLOOR, 181], 1.), over(&ui, [198, FLOOR, 198], 1.));
    ui.map_press(from);
    ui.map_drag(to);
    let shown = ui.table_map.shown.clone().unwrap();
    let ghost = ui.map_stroke().unwrap().cells(&shown).unwrap();
    assert_eq!(ghost.len(), (20 * 20 - 16 * 16) * 10);
    ui.map_release(to);
    let (_, sent) = payload(&mut ui);
    assert_eq!(sent["act"]["Brush"]["edit"]["shape"]["Wall"]["points"].as_array().unwrap().len(), 8);

    ui.table_map.tool.tool = Tool::Paint;
    ui.map_press(from);
    ui.map_release(from);
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-paint");
    assert_eq!((&sent["min"][1], &sent["max"][1]), (&FLOOR.into(), &(FLOOR + 1).into()));
}

#[test]
fn people_are_picked_walked_and_followed_between_windows() {
    let mut ui = ui(&[]);
    let body = over(&ui, [200, FLOOR + 1, 192], 2.);
    ui.map_press(body);
    ui.map_release(body);
    assert_eq!(ui.table_map.selected, Some(11));
    assert!(ui.vtt_action_request.is_none());
    ui.map_walk(over(&ui, [204, FLOOR, 204], 1.));
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-move");
    assert_eq!(sent, serde_json::json!({ "body": 11, "at": [204, FLOOR + 1, 204] }));

    ui.table_map.name = cambium::TextInput::new("Ada Fen");
    ui.start_newcomer();
    ui.map_press(over(&ui, [180, FLOOR, 200], 1.));
    let (action, sent) = payload(&mut ui);
    assert_eq!((action.as_str(), &sent["name"]), ("vtt.map-add", &"Ada Fen".into()));
    assert_eq!(sent["player"], serde_json::Value::Null);

    for _ in 0..12 {
        ui.map_key("right", false);
    }
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-look");
    let column = ui.table_map.camera.column(&ui.table_map.shown.clone().unwrap());
    assert!((0..2).any(|k| (column[k] - 192).abs() > 32), "{column:?}");
    assert_eq!(sent["site"], 2);
}

#[test]
fn open_soil_is_drawn_as_grass_in_squares_and_covered_soil_is_not() {
    let ui = ui(&[([190, FLOOR + 1, 190], 4)]);
    let shown = ui.table_map.shown.clone().unwrap();
    let slot = |at: Cell| shown.ground.material(shown.local(at)).unwrap();
    assert_eq!(slot([192, FLOOR, 200]), palette::TURF);
    assert_eq!(slot([190, FLOOR, 190]), 2);
    assert_eq!(slot([190, FLOOR, 195]), slot([194, FLOOR, 199]));
    assert_eq!(slot([190, FLOOR, 195]), slot([195, FLOOR, 195]));
    let palette=palette::drawn(&shown.map.materials, [-11,0,12],5);
    assert_eq!(palette.len(), 32);
    assert_eq!(palette.grid(),[5,9,2]);
}

#[test]
fn a_refresh_keeps_the_view_where_it_was() {
    let mut ui = ui(&[]);
    ui.map_key("e", false);
    ui.map_key("up", false);
    let camera = ui.table_map.camera;
    let first = ui.table_map.shown.clone().unwrap();
    ui.set_vtt_projections(vec![view(2, &[([170, FLOOR + 1, 170], 4)])]);
    assert_eq!(ui.table_map.camera, camera);
    let next = ui.table_map.shown.clone().unwrap();
    assert_ne!(first.serial, next.serial);
    assert_eq!(next.material([170, FLOOR + 1, 170]), 4);
    let _ = crate::app_root(&ui);
}

#[test]
fn following_keeps_the_character_centred_and_keys_walk_relative_to_the_view() {
    let wall: Vec<(Cell, u16)> = (1..8).map(|y| ([206, FLOOR + y, 192], 4)).collect();
    let mut ui = ui(&wall);
    assert!(ui.map_key("f", false));
    assert!(!ui.table_map.follow, "nobody is chosen yet");
    ui.table_map.select(11);
    ui.map_key("f", false);
    assert!(ui.table_map.follow);
    let centre = |ui: &UiState| {
        let shown = ui.table_map.shown.as_ref().unwrap();
        let [x, y, z] = shown.local([200, FLOOR + 1, 192]).map(|v| v as f32);
        ui.map_pixel([x + 0.5, y + 3., z + 0.5]).unwrap()
    };
    let (width, height) = ui.map_size();
    let (x, y) = centre(&ui);
    assert!((x - width / 2.).abs() < 2. && (y - height / 2.).abs() < 2., "{x} {y}");

    for (quarter, key, to) in [
        (0, "w", [200, FLOOR + 1, 187]),
        (0, "a", [195, FLOOR + 1, 192]),
        (0, "s", [200, FLOOR + 1, 197]),
        (1, "up", [205, FLOOR + 1, 192]),
        (1, "left", [200, FLOOR + 1, 187]),
    ] {
        ui.table_map.camera.quarter = quarter;
        assert!(ui.map_key(key, false));
        let (action, sent) = payload(&mut ui);
        assert_eq!(action, "vtt.map-move");
        assert_eq!(sent, serde_json::json!({ "body": 11, "at": to }), "{quarter} {key}");
    }

    ui.map_key("f", false);
    assert!(!ui.table_map.follow);
    assert!(!ui.map_key("w", false));
}

#[test]
fn walking_off_an_edge_asks_to_cross_into_the_next_region() {
    let mut ui = ui(&[]);
    let mut shown = view(2, &[]);
    let text = &mut shown.cards[0].values[0].value;
    let mut map: TableMap = serde_json::from_str(text).unwrap();
    map.side = 256;
    map.neighbours = [None, Some(3), None, None];
    map.people[1].at = Some([253, FLOOR + 1, 192]);
    map.people[0].at = None;
    map.people[0].elsewhere = Some((3, [40, 60]));
    *text = serde_json::to_string(&map).unwrap();
    ui.set_vtt_projections(vec![shown]);
    ui.table_map.select(11);
    ui.map_key("f", false);
    ui.table_map.camera.quarter = 1;
    assert!(ui.map_key("w", false));
    let asked = ui.vtt_action_request.take().unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&asked.payload).unwrap();
    assert_eq!((asked.action.as_str(), sent), ("vtt.map-move", serde_json::json!({ "body": 11, "over": 1 })));

    let shown = ui.table_map.shown.clone().unwrap();
    assert_eq!(shown.edge_near([250, FLOOR + 1, 192]), Some(1));
    assert_eq!(shown.edge_near([250, FLOOR + 1, 252]), Some(1), "only sides with a region beyond");
    assert_eq!(shown.edge_near([200, FLOOR + 1, 192]), None);
    ui.move_to(9, [200, FLOOR + 1, 200]);
    let asked = ui.vtt_action_request.take().unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&asked.payload).unwrap();
    let brought = serde_json::json!({ "body": 9, "at": [200, FLOOR + 1, 200], "site": 2 });
    assert_eq!(sent, brought, "someone in another region is brought to the one in view");
}

#[test]
fn a_wall_stops_a_walk_and_a_low_step_is_climbed() {
    let mut blocks: Vec<(Cell, u16)> = (1..8).map(|y| ([203, FLOOR + y, 192], 4)).collect();
    blocks.push(([200, FLOOR + 1, 191], 4));
    let ui = ui(&blocks);
    let shown = ui.table_map.shown.clone().unwrap();
    assert_eq!(shown.step_from([202, FLOOR + 1, 192], [1, 0]), None);
    assert_eq!(shown.step_from([200, FLOOR + 1, 192], [0, -1]), Some([200, FLOOR + 2, 191]));
    assert_eq!(shown.step_from([200, FLOOR + 2, 191], [0, -1]), Some([200, FLOOR + 1, 190]));
}

#[test]
fn choosing_a_character_shows_their_sheet_and_a_fight_offers_the_turn() {
    use isocosm_core::table_sheet::{FIGHT_VALUE, FightTurn, FightView};
    let mut ui = ui(&[]);
    let sheets = VttProjectionView {
        id: crate::table_map::page::panels::SHEETS.into(),
        label: "Characters".into(),
        epoch: 1,
        revision: 1,
        cards: vec![card("sheet:11", "Wounds", "none".into(), vec![])],
    };
    let fight = FightView {
        round: 2,
        turn: Some(11),
        order: vec![FightTurn { body: 11, name: "Person 11".into(), ..Default::default() }],
    };
    let mut end = action("vtt.end-turn");
    end.payload_schema = r#"{"type":"null"}"#.into();
    let table = VttProjectionView {
        id: "vtt:table".into(),
        label: "Table".into(),
        epoch: 1,
        revision: 1,
        cards: vec![card("fight", FIGHT_VALUE, serde_json::to_string(&fight).unwrap(), vec![end])],
    };
    ui.set_vtt_projections(vec![view(1, &[]), sheets, table]);
    ui.table_map.select(11);
    let _ = crate::app_root(&ui);
    ui.press_vtt_action("vtt:table", "fight", "vtt.end-turn", (1, 1));
    let request = ui.take_vtt_action_request().unwrap();
    assert_eq!((request.action.as_str(), request.payload.len()), ("vtt.end-turn", 0));
}

#[test]
fn the_follow_view_renders_the_ground() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("no adapter; skipping follow view");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let mut ui = ui(&[]);
    ui.table_map.select(11);
    ui.toggle_follow();
    assert!(ui.map_view().unwrap().frustum().is_some());
    let mut host = crate::FamilyScenes::default();
    let producer = host.producer(LEAF, &ui).unwrap();
    host.sync(&ui);
    let size = [320, 200];
    let request = isometer::FrameRequest {
        device: &device,
        queue: &queue,
        size,
        aspect: 1.6,
        color: None,
        needs_frame: false,
        render_scale: 1,
    };
    let mut producer = producer.borrow_mut();
    assert!(producer.render_scene(&request).unwrap().is_some());
    assert_eq!(producer.source().error(), None);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let (width, height, bytes) = producer.source().family_scene().capture(|_, _, _| {}).unwrap();
    let corner = bytes[..3].to_vec();
    let lit = bytes.chunks(4).filter(|pixel| pixel[..3] != corner[..]).count();
    assert!(lit > (width * height / 4) as usize, "{lit} of {}", width * height);
    if let Some(path) = std::env::var_os("ISOCOSM_CAPTURE_DIR") {
        let png = isometer_mesh::bake::Sheet { w: width as i32, h: height as i32, rgba: bytes }
            .to_png();
        std::fs::write(std::path::PathBuf::from(path).join("follow-view.png"), png).unwrap();
    }
}

fn with_bed() -> UiState {
    let bed = isocosm_core::table_map::MapObject {
        id: 4,
        cells: (190..193).map(|x| ([x, FLOOR + 1, 200], 4)).collect(),
        name: "Old bed".into(),
    };
    let mut shown = view(1, &[]);
    let text = serde_json::to_string(&vec![bed]).unwrap();
    shown.cards.push(card("objects", isocosm_core::table_map::OBJECTS_VALUE, text, vec![]));
    let mut ui = UiState::default();
    ui.viewport = (1328., 800.);
    ui.set_vtt_projections(vec![shown]);
    ui.table_map.side = Side::Build;
    ui
}

#[test]
fn a_loose_object_is_picked_dragged_turned_and_taken_away() {
    let mut ui = with_bed();
    ui.table_map.tool.tool = Tool::Select;
    let on = over(&ui, [191, FLOOR + 1, 200], 1.);
    ui.map_press(on);
    ui.map_release(on);
    assert_eq!(ui.table_map.tool.chosen, Some(4));
    assert!(ui.vtt_action_request.is_none(), "a click only picks it");

    let to = over(&ui, [201, FLOOR, 204], 1.);
    ui.map_press(on);
    ui.map_drag(to);
    let shown = ui.table_map.shown.clone().unwrap();
    let ghost = ui.map_stroke().unwrap().cells(&shown).unwrap();
    assert_eq!(ghost, [[200, FLOOR + 1, 204], [201, FLOOR + 1, 204], [202, FLOOR + 1, 204]]);
    ui.map_release(to);
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-object");
    let moved = serde_json::json!({ "Move": [201, FLOOR + 1, 204] });
    assert_eq!((&sent["object"], &sent["change"]), (&4.into(), &moved));

    ui.change_object(4, serde_json::json!({ "Turn": 1 }));
    assert_eq!(payload(&mut ui).1["change"]["Turn"], 1);
    ui.change_object(4, "Remove".into());
    assert_eq!(payload(&mut ui).1["change"], "Remove");
    let _ = crate::app_root(&ui);
}

#[test]
fn a_ready_piece_shows_a_ghost_and_one_click_places_it() {
    use isocosm_core::table_map::PieceKind;
    let mut ui = ui(&[]);
    ui.table_map.side = Side::Build;
    ui.table_map.tool.tool = Tool::Make;
    let at = over(&ui, [192, FLOOR, 200], 1.);
    ui.map_press(at);
    ui.map_release(at);
    assert!(ui.vtt_action_request.is_none());
    ui.table_map.tool.choose_piece(PieceKind::House);
    ui.table_map.tool.resize(0, 100);
    let wide = PieceKind::House.limits()[0][1];
    assert_eq!(ui.table_map.tool.piece[0], wide);
    ui.table_map.tool.turns = 1;
    ui.map_hover(Some(at));
    let shown = ui.table_map.shown.clone().unwrap();
    let ghost = ui.map_stroke().unwrap().cells(&shown).unwrap();
    assert!(ghost.len() > 100 && ghost.iter().all(|cell| cell[1] > FLOOR));
    ui.map_press(at);
    ui.map_release(at);
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-place");
    assert_eq!(sent["at"], serde_json::json!([192, FLOOR + 1, 200]));
    assert_eq!((&sent["turns"], &sent["what"]["Piece"]["kind"]), (&1.into(), &"House".into()));
    assert!(ui.map_stroke().is_none(), "the preview waits for the pointer to move");
    let _ = crate::app_root(&ui);
}

#[test]
fn ground_water_and_copy_tools_ask_for_what_they_show() {
    let mut ui = ui(&[]);
    ui.table_map.side = Side::Build;
    let at = over(&ui, [192, FLOOR, 200], 1.);
    let click = |ui: &mut UiState| {
        ui.map_press(at);
        ui.map_release(at);
    };
    ui.table_map.tool.tool = Tool::Land;
    click(&mut ui);
    let (action, sent) = payload(&mut ui);
    assert_eq!((action.as_str(), &sent["how"]), ("vtt.map-land", &"Raise".into()));
    assert_eq!(sent["at"], serde_json::json!([192, FLOOR, 200]));
    ui.table_map.tool.tool = Tool::Water;
    click(&mut ui);
    let (action, sent) = payload(&mut ui);
    assert_eq!((action.as_str(), &sent["remove"]), ("vtt.map-water", &false.into()));
    assert_eq!(sent["at"], serde_json::json!([192, FLOOR + 1, 200]));
    ui.table_map.tool.tool = Tool::Copy;
    click(&mut ui);
    assert!(ui.vtt_action_request.is_none());
    assert!(ui.table_map.tool.copied.is_some());
    ui.keep_copy();
    assert!(ui.vtt_action_request.is_none(), "it needs a name");
    *ui.fields.input_mut("build:copy") = cambium::TextInput::new("Shed");
    ui.keep_copy();
    let (action, sent) = payload(&mut ui);
    assert_eq!((action.as_str(), &sent["name"]), ("vtt.map-keep", &"Shed".into()));
    for tool in Tool::ALL {
        ui.table_map.tool.tool = tool;
        let _ = crate::app_root(&ui);
    }
}

#[test]
fn panning_past_an_edge_asks_for_the_region_beside_it() {
    let beside = [Some(1), Some(2), None, Some(4)];
    assert_eq!(camera::crossing([100, -20], 512, beside, 1), Some((1, [100, 496])));
    assert_eq!(camera::crossing([530, 100], 512, beside, 1), Some((2, [16, 100])));
    assert_eq!(camera::crossing([-9, 100], 512, beside, 1), Some((4, [496, 100])));
    assert_eq!(camera::crossing([100, 530], 512, beside, 1), None);
    assert_eq!(camera::crossing([100, 100], 512, beside, 1), None);
}

fn hut() -> Vec<(Cell, u16)> {
    let mut cells = Vec::new();
    for x in 188..=196 {
        for z in 188..=196 {
            cells.push(([x, FLOOR + 11, z], 4));
            if [188, 196].contains(&x) || [188, 196].contains(&z) {
                cells.extend((1..=10).map(|up| ([x, FLOOR + up, z], 4)));
            }
        }
    }
    cells
}

#[test]
fn looking_inside_takes_the_roof_off_for_the_eye_and_the_pointer_only() {
    let mut ui = ui(&hut());
    let floor = [190, FLOOR, 190];
    let roof = ui.map_hit(over(&ui, [193, FLOOR + 11, 193], 1.)).unwrap();
    assert_eq!(roof.at, [193, FLOOR + 11, 193]);
    ui.choose_person(9);
    assert!(ui.map_key("c", false));
    let shown = ui.table_map.shown.clone().unwrap();
    assert_eq!(shown.lid, Some(FLOOR + 5));
    assert_eq!(shown.material([193, FLOOR + 11, 193]), 4, "the roof is still there");
    assert_eq!(ui.map_hit(over(&ui, floor, 1.)).unwrap().at, floor);
    let above = [193, FLOOR + 12, 193];
    assert!(!shown.seen(above) && shown.seen([193, FLOOR + 1, 193]));
    assert!(ui.map_key("[", false));
    assert_eq!(ui.table_map.shown.as_ref().unwrap().lid, Some(FLOOR + 3));
    ui.set_vtt_projections(vec![view(2, &hut())]);
    assert_eq!(ui.table_map.shown.as_ref().unwrap().lid, Some(FLOOR + 3));
    assert!(ui.map_key("c", false));
    let whole = ui.map_hit(over(&ui, [193, FLOOR + 11, 193], 1.)).unwrap();
    assert_eq!(whole.at, [193, FLOOR + 11, 193]);
}

#[test]
fn the_following_eye_stays_on_the_near_side_of_a_wall() {
    let target = |ui: &UiState| ui.follow_target().unwrap();
    let mut open = ui(&[]);
    open.choose_person(9);
    open.toggle_follow();
    let mut inside = ui(&hut());
    inside.choose_person(9);
    inside.toggle_follow();
    let away = |ui: &UiState| {
        let shown = ui.table_map.shown.as_ref().unwrap();
        ui.table_map.camera.distance(shown, target(ui))
    };
    assert!(away(&open) > 30., "{}", away(&open));
    assert!((2.5..4.).contains(&away(&inside)), "{}", away(&inside));
    assert_eq!(inside.map_through_eyes(), None);
    let behind: Vec<_> = (1..=10).map(|up| ([192, FLOOR + up, 193], 4)).collect();
    let mut close = ui(&behind);
    close.choose_person(9);
    close.toggle_follow();
    assert_eq!(close.map_through_eyes(), Some(9), "no room behind, so through their own eyes");
    let (width, height) = close.map_size();
    let ahead = close.map_hit((width / 2., height * 0.8)).unwrap();
    assert!(ahead.at[1] == FLOOR && ahead.at[2] < 192, "{ahead:?}");
}

#[test]
fn building_leaves_hidden_walls_and_roofs_alone() {
    let mut ui = ui(&hut());
    ui.choose_person(9);
    ui.toggle_cutaway();
    ui.table_map.side = Side::Build;
    let face = Hit { at: [190, FLOOR + 4, 188], normal: [0, 1, 0] };
    let floor = Hit { at: [193, FLOOR, 193], normal: [0, 1, 0] };
    for (tool, hit) in [(Tool::Place, face), (Tool::Paint, face), (Tool::Land, floor)] {
        ui.table_map.tool.tool = tool;
        ui.build_stroke(hit, hit);
        assert!(ui.vtt_action_request.is_none(), "{tool:?}");
        assert!(ui.status.contains("hidden"), "{}", ui.status);
    }
    ui.status.clear();
    ui.table_map.tool.tool = Tool::Place;
    ui.build_stroke(floor, floor);
    assert_eq!(payload(&mut ui).0, "vtt.map-build");
}

#[test]
fn looking_inside_on_open_ground_hides_nothing() {
    let mut ui = ui(&[]);
    ui.table_map.selected = None;
    ui.toggle_cutaway();
    let shown = ui.table_map.shown.clone().unwrap();
    assert!(shown.lid.is_some());
    assert_eq!(shown.floor(192, 192), Some(FLOOR));
    assert!(shown.map.people.iter().all(|person| shown.seen(person.at.unwrap())));
}
