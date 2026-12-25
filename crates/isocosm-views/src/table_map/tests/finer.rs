use super::*;

fn finer() -> UiState {
    let mut shown = view(1, &[]);
    let text = &mut shown.cards[0].values[0].value;
    let mut map: TableMap = serde_json::from_str(text).unwrap();
    map.cells_per_square = 15;
    *text = serde_json::to_string(&map).unwrap();
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.viewport = (1100., 800.);
    ui.set_vtt_projections(vec![shown]);
    ui
}

#[test]
fn a_finer_celled_world_is_built_and_measured_in_feet() {
    let mut ui = finer();
    let shown = ui.table_map.shown.clone().unwrap();
    assert_eq!((shown.feet(), ui.table_map.camera.feet), (3, 3.));
    assert_eq!(ui.table_map.camera.half, 84.);
    assert_eq!(shown.length(15), "5 ft");
    assert_eq!(shown.length(16), "5 ft 4 in");
    assert_eq!(shown.length(2), "8 in");

    ui.table_map.side = Side::Build;
    let at = over(&ui, [191, FLOOR, 191], 1.);
    ui.map_press(at);
    ui.map_release(at);
    let (_, sent) = payload(&mut ui);
    let corners = serde_json::json!({
        "min": [180, FLOOR + 1, 180], "max": [195, FLOOR + 16, 195]
    });
    assert_eq!(sent["act"]["Brush"]["edit"]["shape"]["Box"], corners);

    ui.table_map.tool.shape = ToolShape::Walls;
    let (from, to) = (over(&ui, [181, FLOOR, 181], 1.), over(&ui, [220, FLOOR, 220], 1.));
    ui.map_press(from);
    ui.map_drag(to);
    let ghost = ui.map_stroke().unwrap().cells(&shown).unwrap();
    assert_eq!(ghost.len(), (45 * 45 - 33 * 33) * 30);
    ui.map_release(to);
    let (_, sent) = payload(&mut ui);
    let wall = &sent["act"]["Brush"]["edit"]["shape"]["Wall"];
    assert_eq!(wall["points"].as_array().unwrap().len(), 24);
    assert_eq!(wall["height"], 30);
}

#[test]
fn a_finer_celled_world_walks_a_square_at_a_time_and_stands_people_six_feet_tall() {
    let mut ui = finer();
    ui.table_map.select(11);
    ui.map_key("f", false);
    ui.map_key("w", false);
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-move");
    let to: Cell = serde_json::from_value(sent["at"].clone()).unwrap();
    let moved = [to[0] - 200, to[2] - 192].map(i64::abs);
    assert_eq!(moved.iter().sum::<i64>(), 15, "{to:?}");
    let target = ui.follow_target().unwrap();
    let shown = ui.table_map.shown.clone().unwrap();
    let feet = shown.local([200, FLOOR + 1, 192])[1] as f32;
    assert_eq!(target[1] - feet, 9.);
}
