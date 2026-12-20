use super::*;

#[test]
fn compose_whisper_builds_draft_and_logs() {
    let mut ui = UiState::new(demo_map());
    ui.whisper_target = Some("alice".to_owned());
    ui.start_compose();
    assert!(ui.composing);
    ui.whisper_draft
        .apply(cambium::TextCommand::Insert("hi".to_owned()));
    ui.whisper_draft.apply(cambium::TextCommand::Backspace);
    ui.whisper_draft
        .apply(cambium::TextCommand::Insert("ey".to_owned()));
    assert_eq!(ui.whisper_draft.text(), "hey");
    ui.compose_send();
    assert!(!ui.composing);
    assert_eq!(ui.messages, vec!["to alice: hey".to_string()]);
    assert_eq!(
        ui.whisper_outbox,
        vec![("alice".to_string(), "hey".to_string())]
    );
    ui.receive_whisper("dm", "watch out");
    assert_eq!(ui.messages[1], "from dm: watch out");
}

#[test]
fn message_log_is_capped_and_drops_oldest() {
    let mut ui = UiState::new(demo_map());
    for i in 0..(MESSAGES_CAP + 20) {
        ui.receive_whisper("dm", &format!("line {i}"));
    }
    assert_eq!(ui.messages.len(), MESSAGES_CAP);
    assert_eq!(
        ui.messages.last().unwrap(),
        &format!("from dm: line {}", MESSAGES_CAP + 19),
        "the newest whisper must survive; the pane renders from the tail"
    );
    assert_eq!(ui.messages.first().unwrap(), "from dm: line 20");
}
