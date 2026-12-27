use super::*;

fn redraw(ui: &mut UiState, revision: u64, change: impl FnOnce(&mut TableMap)) {
    let mut shown = view(revision, &[]);
    let text = &mut shown.cards[0].values[0].value;
    let mut map: TableMap = serde_json::from_str(text).unwrap();
    change(&mut map);
    *text = serde_json::to_string(&map).unwrap();
    ui.set_vtt_projections(vec![shown]);
}

fn asked(ui: &mut UiState) -> (String, serde_json::Value) {
    let request = ui.vtt_action_request.take().expect("an action was asked for");
    (request.action, serde_json::from_slice(&request.payload).unwrap())
}

#[test]
fn a_click_on_someone_else_while_following_moves_nobody() {
    let mut ui = ui(&[]);
    ui.table_map.select(11);
    ui.map_key("f", false);
    let other = over(&ui, [192, FLOOR + 1, 192], 2.);
    ui.map_press(other);
    ui.map_release((other.0 + 1., other.1));
    assert_eq!(ui.table_map.selected, Some(9));
    assert!(ui.vtt_action_request.is_none(), "the view moved under the pointer, they did not");

    ui.map_press(over(&ui, [192, FLOOR + 1, 192], 2.));
    ui.map_release(over(&ui, [180, FLOOR, 200], 1.));
    let (action, sent) = asked(&mut ui);
    assert_eq!(action, "vtt.map-move");
    assert_eq!(sent, serde_json::json!({ "body": 9, "at": [180, FLOOR + 1, 200] }));
}

#[test]
fn the_view_stays_and_can_be_dragged_when_the_followed_leave_the_map() {
    let mut ui = ui(&[]);
    ui.table_map.select(11);
    ui.map_key("f", false);
    redraw(&mut ui, 2, |map| map.people[1].at = Some([220, FLOOR + 1, 210]));
    let centre = ui.follow_target().unwrap();
    redraw(&mut ui, 3, |map| map.people[1].at = None);
    assert_eq!(ui.follow_target(), None);
    assert_eq!(ui.table_map.camera.centre, centre);
    ui.vtt_action_request = None;
    ui.map_press((300., 300.));
    ui.map_drag((340., 300.));
    assert_ne!(ui.table_map.camera.centre, centre);
}

#[test]
fn a_walk_goes_right_up_to_an_edge_before_it_leaves() {
    let mut ui = ui(&[]);
    let near = |x: i64, beyond: Option<u64>| {
        move |map: &mut TableMap| {
            map.side = 256;
            map.neighbours = [None, beyond, None, None];
            map.people[1].at = Some([x, FLOOR + 1, 192]);
        }
    };
    redraw(&mut ui, 2, near(252, None));
    ui.table_map.select(11);
    ui.map_key("f", false);
    ui.table_map.camera.quarter = 1;
    ui.map_key("w", false);
    let last = serde_json::json!({ "body": 11, "at": [255, FLOOR + 1, 192] });
    assert_eq!(asked(&mut ui), ("vtt.map-move".into(), last));
    redraw(&mut ui, 3, near(255, None));
    ui.map_key("w", false);
    let over = serde_json::json!({ "body": 11, "over": 1 });
    assert_eq!(asked(&mut ui), ("vtt.map-move".into(), over.clone()));
    redraw(&mut ui, 4, near(252, Some(3)));
    ui.map_key("w", false);
    assert_eq!(asked(&mut ui), ("vtt.map-move".into(), over));
}

#[test]
fn a_walk_passes_someone_standing_a_square_ahead() {
    let mut ui = ui(&[]);
    redraw(&mut ui, 2, |map| map.people[0].at = Some([200, FLOOR + 1, 187]));
    ui.table_map.select(11);
    ui.map_key("f", false);
    ui.map_key("w", false);
    let past = serde_json::json!({ "body": 11, "at": [200, FLOOR + 1, 186] });
    assert_eq!(asked(&mut ui), ("vtt.map-move".into(), past));
}

#[test]
fn a_fighter_at_an_edge_is_told_to_stay_and_a_bystander_may_leave() {
    let mut ui = ui(&[]);
    let edge = |fighting: bool| {
        move |map: &mut TableMap| {
            (map.side, map.gm, map.turn) = (256, false, Some(9));
            map.neighbours = [Some(4), Some(3), None, None];
            map.people[1].at = Some([255, FLOOR + 1, 192]);
            map.people[1].fighting = fighting;
        }
    };
    redraw(&mut ui, 2, edge(true));
    ui.table_map.select(11);
    ui.map_key("f", false);
    ui.table_map.camera.quarter = 1;
    ui.map_key("w", false);
    assert!(ui.vtt_action_request.is_none());
    assert!(ui.status.contains("in a fight"), "{}", ui.status);
    redraw(&mut ui, 3, edge(false));
    ui.map_key("w", false);
    let over = serde_json::json!({ "body": 11, "over": 1 });
    assert_eq!(asked(&mut ui), ("vtt.map-move".into(), over));

    let shown = ui.table_map.shown.clone().unwrap();
    assert_eq!(shown.edge_near([255, FLOOR + 1, 5]), Some(1));
    assert_eq!(shown.edge_near([2, FLOOR + 1, 5]), Some(0), "a region they know, not the nearer blank side");
}

#[test]
fn a_region_search_uses_only_the_addresses_in_the_current_projection() {
    let mut ui = ui(&[]);
    for query in ["hidden from guest", "not a place"] {
        ui.fields.set("region:address", query);
        ui.field_entered("region:address");
        assert_eq!(ui.status, "That address is not on your map.");
        assert!(ui.vtt_action_request.is_none());
    }
    ui.fields.set("region:address", " Salt.ash-LAKE ");
    ui.field_entered("region:address");
    let (action, target) = payload(&mut ui);
    assert_eq!(action, "vtt.map-look");
    assert_eq!(target["site"], 2);
    ui.table_map.copy_address = true;
    assert_eq!(ui.address_to_copy(), Some("salt ash lake"));
    ui.address_copied(true);
    assert_eq!(ui.address_to_copy(), None);
}
