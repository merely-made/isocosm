use super::*;
use crate::{VttCardView, VttProjectionView};
use isocosm_core::MapDocument;

const SCHEMA: &str = r#"{"type":"object","x-order":["name","age","item","secret","text"],
    "required":["name","item"],"properties":{
    "text":{"type":"string","title":"Text","x-long":true},
    "secret":{"type":"boolean","title":"Only the GM sees this"},
    "item":{"type":"string","title":"Item","enum":["longsword","club"],"x-labels":["Longsword","Club"]},
    "age":{"type":"integer","title":"Age","minimum":0,"maximum":200,"default":25},
    "name":{"type":"string","title":"Name"}}}"#;

fn view(revision: u64, schema: &str) -> VttProjectionView {
    VttProjectionView {
        id: "vtt:sheets".into(),
        label: "Character sheets".into(),
        epoch: 3,
        revision,
        cards: vec![VttCardView {
            id: "sheet:4".into(),
            title: "Ada".into(),
            values: Vec::new(),
            badges: Vec::new(),
            actions: vec![VttActionView {
                id: "vtt.add".into(),
                label: "Add".into(),
                explanation: String::new(),
                payload_schema: schema.into(),
            }],
        }],
    }
}

fn key() -> FormKey {
    FormKey { projection: "vtt:sheets".into(), card: "sheet:4".into(), action: "vtt.add".into() }
}

fn sent(ui: &mut UiState) -> Value {
    let request = ui.take_vtt_action_request().expect("the form was sent");
    serde_json::from_slice(&request.payload).unwrap()
}

#[test]
fn a_schema_becomes_fields_in_its_stated_order() {
    let form = Form::read(SCHEMA, "Add").unwrap();
    let names: Vec<&str> = form.inputs.iter().map(|input| input.name.as_str()).collect();
    assert_eq!(names, ["name", "age", "item", "secret", "text"]);
    assert_eq!(form.inputs[1].default.as_deref(), Some("25"));
    assert!(form.inputs[0].required && !form.inputs[1].required);
    for unformed in [r#"{"type":"object"}"#, r#"{"type":"array"}"#, r#"{"type":"null"}"#] {
        assert!(Form::read(unformed, "Add").is_none(), "{unformed}");
    }
    let nested = r#"{"type":"object","properties":{"at":{"type":"array"}}}"#;
    assert!(Form::read(nested, "Add").is_none());
}

#[test]
fn missing_and_out_of_range_answers_are_refused_in_plain_words() {
    let form = Form::read(SCHEMA, "Add").unwrap();
    let answers = |name: &str, age: &str, item: &str| {
        let held: [(&str, String); 3] =
            [("name", name.into()), ("age", age.into()), ("item", item.into())];
        form.payload(move |field| {
            held.iter().find(|(key, _)| *key == field).map_or_else(String::new, |(_, v)| v.clone())
        })
    };
    assert_eq!(answers("", "3", "\"club\"").unwrap_err(), "Fill in Name.");
    assert_eq!(answers("Ada", "3", "").unwrap_err(), "Choose one for Item.");
    assert_eq!(answers("Ada", "old", "\"club\"").unwrap_err(), "Age must be a whole number.");
    assert_eq!(answers("Ada", "-1", "\"club\"").unwrap_err(), "Age must be at least 0.");
    assert_eq!(answers("Ada", "201", "\"club\"").unwrap_err(), "Age must be no more than 200.");
    let bytes = answers(" Ada ", "", "\"club\"").unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        serde_json::json!({"name": "Ada", "item": "club", "secret": false})
    );
}

#[test]
fn a_half_filled_form_survives_a_refresh_and_sends_on_the_new_cut() {
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.set_vtt_projections(vec![view(1, SCHEMA)]);
    ui.toggle_form(key());
    assert_eq!(ui.fields.text(&key().field("age")), "25");
    ui.fields.set(&key().field("name"), "Ada");
    ui.set_vtt_projections(vec![view(2, SCHEMA)]);
    assert_eq!(ui.pages.form, Some(key()));
    assert_eq!(ui.fields.text(&key().field("name")), "Ada");
    ui.send_form(&key());
    assert!(ui.take_vtt_action_request().is_none());
    assert_eq!(ui.pages.problem, "Choose one for Item.");
    ui.fields.set(&key().field("item"), "\"longsword\"");
    ui.fields.set(&key().field("secret"), "yes");
    let _ = crate::board_root(&ui);
    ui.send_form(&key());
    let request = ui.vtt_action_request.clone().unwrap();
    assert_eq!((request.epoch, request.revision), (3, 2));
    assert_eq!(
        sent(&mut ui),
        serde_json::json!({"name": "Ada", "age": 25, "item": "longsword", "secret": true})
    );
}

#[test]
fn enter_sends_from_a_short_field_and_breaks_the_line_in_a_long_one() {
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.set_vtt_projections(vec![view(1, SCHEMA)]);
    ui.toggle_form(key());
    ui.fields.set(&key().field("name"), "Ada");
    ui.fields.set(&key().field("item"), "\"club\"");
    let long = key().field("text");
    ui.fields.set(&long, "First");
    ui.field_entered(&long);
    assert!(ui.take_vtt_action_request().is_none());
    assert_eq!(ui.fields.text(&long).matches('\n').count(), 1);
    ui.field_entered(&key().field("name"));
    assert_eq!(sent(&mut ui)["name"], "Ada");
}

#[test]
fn a_single_value_schema_sends_the_bare_value() {
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.set_vtt_projections(vec![view(1, r#"{"type":"string"}"#)]);
    ui.toggle_form(key());
    ui.fields.set(&key().field("value"), "Find the miller");
    ui.send_form(&key());
    assert_eq!(sent(&mut ui), Value::String("Find the miller".into()));
}

#[test]
fn a_long_choice_list_can_be_searched_and_leaving_the_table_clears_it() {
    let names: Vec<String> = (0..60).map(|n| format!("Spell {n}")).collect();
    let schema = serde_json::json!({
        "type": "object",
        "properties": {"spell": {"type": "string", "enum": names}}
    })
    .to_string();
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.set_vtt_projections(vec![view(1, &schema)]);
    ui.toggle_form(key());
    ui.fields.set(&format!("{}|search", key().field("spell")), "spell 5");
    let _ = crate::board_root(&ui);
    ui.set_vtt_projections(Vec::new());
    assert!(ui.pages.form.is_none());
    assert_eq!(ui.fields.text(&format!("{}|search", key().field("spell"))), "");
}
