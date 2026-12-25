use super::*;
use crate::{VttActionView, VttCardValue, VttCardView};
use isocosm_core::{MapDocument, table_story::Companion};
use serde_json::Value;

fn card(id: &str, label: &str, value: String, actions: &[&str]) -> VttCardView {
    let actions = actions.iter().map(|id| VttActionView {
        id: (*id).into(),
        label: (*id).into(),
        explanation: String::new(),
        payload_schema: r#"{"type":"object"}"#.into(),
    });
    VttCardView {
        id: id.into(),
        title: "Story".into(),
        values: vec![VttCardValue {
            label: label.into(),
            value,
        }],
        badges: vec![],
        actions: actions.collect(),
    }
}

fn entry(id: u64, kind: EntryKind, name: &str, body: Option<u64>) -> EntryView {
    EntryView {
        id,
        kind,
        name: name.into(),
        body,
        editable: true,
        ..Default::default()
    }
}

fn story(entries: &[EntryView], cast: &[(u64, &str)]) -> VttProjectionView {
    let view = StoryView {
        gm: false,
        acting: true,
        talk: vec![],
        folded: 0,
        companions: vec![Companion {
            participant: 3,
            name: "GM".into(),
        }],
        cast: cast
            .iter()
            .map(|(body, name)| CastMember {
                body: *body,
                name: (*name).into(),
                speaks: true,
                renames: true,
            })
            .collect(),
    };
    let actions = [
        shared::SAY,
        shared::WRITE,
        shared::REMOVE,
        shared::REVEAL,
        shared::LINK,
        shared::PIN,
        shared::RENAME,
    ];
    let mut cards = vec![card(
        "0",
        STORY_VALUE,
        serde_json::to_string(&view).unwrap(),
        &actions,
    )];
    for entry in entries {
        let text = serde_json::to_string(entry).unwrap();
        cards.push(card(&format!("e{}", entry.id), ENTRY_VALUE, text, &[]));
    }
    VttProjectionView {
        id: STORY.into(),
        label: "Story".into(),
        epoch: 1,
        revision: 4,
        cards,
    }
}

fn ui(entries: &[EntryView], cast: &[(u64, &str)]) -> UiState {
    let mut ui = UiState::new(MapDocument::new("local", 1, 1));
    ui.set_vtt_projections(vec![story(entries, cast)]);
    ui
}

fn sent(ui: &mut UiState) -> (String, Value) {
    let request = ui
        .vtt_action_request
        .take()
        .expect("an action was asked for");
    assert_eq!(
        (request.projection.as_str(), request.epoch, request.revision),
        (STORY, 1, 4)
    );
    assert_eq!(request.card, "0");
    (
        request.action,
        serde_json::from_slice(&request.payload).unwrap(),
    )
}

#[test]
fn talk_is_sent_in_the_chosen_voice_to_the_chosen_people() {
    let mut ui = ui(&[], &[(9, "Ada")]);
    ui.story_entered("story:say");
    assert!(ui.vtt_action_request.is_none(), "nothing to say");
    ui.fields.set("story:say", "Hush.");
    ui.story.voice = Voice::Character(9);
    ui.story.whisper.insert(3);
    ui.story_entered("story:say");
    let (action, payload) = sent(&mut ui);
    assert_eq!(action, shared::SAY);
    assert_eq!(
        payload,
        json!({"text": "Hush.", "speaker": 9, "narrate": false, "to": [3]})
    );
    assert_eq!(ui.fields.text("story:say"), "");
    ui.fields.set("story:dice", "2d6+3");
    ui.story_entered("story:dice");
    assert_eq!(sent(&mut ui).1["text"], "/roll 2d6+3");
    ui.set_vtt_projections(vec![story(&[], &[])]);
    assert_eq!(
        ui.story.voice,
        Voice::Myself,
        "a voice goes with the character"
    );
}

#[test]
fn the_journal_is_searched_written_linked_and_removed_in_two_steps() {
    let mill = entry(1, EntryKind::Place, "The Mill", None);
    let mut ada = entry(2, EntryKind::Person, "Ada", Some(9));
    ada.tags = vec!["miller".into()];
    let mut ui = ui(&[mill.clone(), ada.clone()], &[(9, "Ada"), (11, "Bo")]);
    let names = |ui: &UiState, search: &str| {
        ui.story
            .found(search)
            .iter()
            .map(|e| e.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&ui, "MILL"), ["Ada", "The Mill"]);
    assert_eq!(names(&ui, "place"), ["The Mill"]);
    assert_eq!(ui.story.unwritten()[0].name, "Bo");

    let bo = ui.story.unwritten()[0].clone();
    ui.story_draft_new(Some(bo));
    ui.fields.set("story:text", "A thatcher.");
    ui.fields.set("story:tags", "roof, , straw");
    ui.story_entered("story:text");
    let (action, payload) = sent(&mut ui);
    assert_eq!(action, shared::WRITE);
    assert_eq!(payload["body"], 11);
    assert_eq!(payload["tags"], json!(["roof", "straw"]));
    assert!(ui.story.draft.is_none());

    ui.story_open(2);
    ui.story_tie();
    assert!(ui.vtt_action_request.is_none(), "no target yet");
    ui.story.tied = Some(1);
    ui.fields.set("story:link-words", "grew up at");
    ui.story_tie();
    let (action, payload) = sent(&mut ui);
    assert_eq!(action, shared::LINK);
    assert_eq!((&payload["from"], &payload["to"]), (&json!(2), &json!(1)));

    ui.fields.set("story:rename", "Ada Miller");
    ui.story_entered("story:rename");
    assert_eq!(sent(&mut ui).1, json!({"body": 9, "name": "Ada Miller"}));

    ui.story_remove();
    assert!(ui.vtt_action_request.is_none() && ui.story.removing);
    ui.story_remove();
    assert_eq!(sent(&mut ui), (shared::REMOVE.into(), json!({"id": 2})));

    ui.story_open(1);
    ui.set_vtt_projections(vec![story(&[ada], &[])]);
    assert_eq!(ui.story.open, None, "an entry that is gone closes");
}
