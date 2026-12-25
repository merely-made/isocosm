use super::*;
use crate::appearance::{LOOKS, LookDraft};
use serde_json::json;

#[test]
fn a_new_character_arrives_in_the_look_that_was_designed() {
    let mut ui = ui(&[]);
    let library = ui.appearance.clone();
    assert_eq!(ui.table_map.look, LookDraft::new(LOOKS[0]));
    ui.table_map.look.set_layer(&library, "hair", "hair:hood");
    ui.table_map.look.set_colour(&library, 0, [90, 58, 40]);
    ui.table_map.look.turn();
    ui.table_map.name = cambium::TextInput::new("Ada Fen");
    ui.start_newcomer();
    ui.map_press(over(&ui, [180, FLOOR, 200], 1.));
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-add");
    assert_eq!(sent["tags"][0], format!("look:{}", LOOKS[0]));
    let designed = json!({ "layers": { "hair": "hair:hood" }, "palette": { "0": [90, 58, 40] } });
    assert_eq!(sent["appearance"], designed);
    assert_eq!(ui.table_map.look, LookDraft::new(LOOKS[0]), "the next character starts plain");

    let own = library.slot_layer(LOOKS[0], None, "hair").unwrap().to_owned();
    let skin = library.colour(LOOKS[0], None, 0).unwrap();
    ui.table_map.look.set_layer(&library, "hair", "hair:hood");
    ui.table_map.look.set_layer(&library, "hair", &own);
    ui.table_map.look.set_colour(&library, 0, skin);
    assert_eq!(ui.table_map.look.chosen(), None, "the look's own parts are not kept as changes");
    ui.table_map.name = cambium::TextInput::new("Bram");
    ui.start_newcomer();
    ui.map_press(over(&ui, [184, FLOOR, 200], 1.));
    assert_eq!(payload(&mut ui).1["appearance"], serde_json::Value::Null);
}

#[test]
fn a_character_already_on_the_map_is_dressed_again() {
    let mut ui = ui(&[]);
    let library = ui.appearance.clone();
    let shown = ui.table_map.shown.clone().unwrap();
    let person = shown.person(11).unwrap();
    let now = library.person(&person.tags, person.appearance.as_ref());
    assert_eq!(now.sprite, "knight");
    let mut look = LookDraft::worn(&now.sprite, now.appearance.as_ref());
    look.set_layer(&library, "hair", "");
    ui.table_map.dressing = Some((11, look));
    ui.keep_look();
    let (action, sent) = payload(&mut ui);
    assert_eq!(action, "vtt.map-appearance");
    assert_eq!(sent, json!({ "body": 11, "appearance": { "layers": { "hair": "" }, "palette": {} } }));
    assert_eq!(ui.table_map.dressing, None);
    ui.keep_look();
    assert!(ui.vtt_action_request.is_none());
}
