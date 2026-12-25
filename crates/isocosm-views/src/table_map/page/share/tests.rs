use super::*;
use crate::{VttActionView, VttCardValue, VttCardView, VttProjectionView};
use isocosm_core::MapDocument;

fn fresh() -> UiState {
    UiState::new(MapDocument::new("local", 1, 1))
}

#[test]
fn entering_a_code_invites_at_home_and_joins_on_the_join_screen() {
    let mut ui = fresh();
    ui.fields.set("share:code", "  abc  ");
    ui.field_entered("share:code");
    assert_eq!(ui.share.take_request(), Some(ShareRequest::Invite { code: "abc".into() }));
    assert_eq!(ui.fields.text("share:code"), "");
    ui.share.joining = true;
    ui.fields.set("share:code", "def");
    ui.field_entered("share:code");
    assert_eq!(ui.share.take_request(), Some(ShareRequest::Join { code: "def".into() }));
    ui.fields.set("share:friend:7", "Ada");
    ui.field_entered("share:friend:7");
    assert_eq!(ui.share.take_request(), Some(ShareRequest::Name { player: 7, name: "Ada".into() }));
    ui.field_entered("share:code");
    assert!(!ui.share.has_request());
}

#[test]
fn reticulum_needs_an_address_before_the_table_opens() {
    let mut ui = fresh();
    ui.share.way = ShareWay::Reticulum;
    ui.open_to_friends();
    assert!(!ui.share.has_request());
    assert!(ui.share.view.message.contains("address"));
    ui.fields.set("share:listen", "192.168.1.4:4242");
    ui.open_to_friends();
    let opened = ShareRequest::Open {
        way: ShareWay::Reticulum,
        listen: "192.168.1.4:4242".into(),
        connect: String::new(),
    };
    assert_eq!(ui.share.take_request(), Some(opened));
    assert!(ui.share.view.message.is_empty());
}

#[test]
fn removing_a_friend_takes_a_second_press() {
    let mut ui = fresh();
    ui.remove_friend(3);
    assert!(!ui.share.has_request());
    ui.remove_friend(4);
    assert!(!ui.share.has_request());
    ui.remove_friend(4);
    assert_eq!(ui.share.take_request(), Some(ShareRequest::Remove { player: 4 }));
    assert_eq!(ui.share.removing, None);
}

#[test]
fn the_join_screen_gives_way_once_the_map_arrives() {
    let mut ui = fresh();
    assert!(screen(&ui).is_none());
    ui.share.joining = true;
    assert!(screen(&ui).is_some());
    ui.vtt_projections = vec![VttProjectionView {
        id: crate::table_map::MAP.into(),
        label: "Map".into(),
        epoch: 0,
        revision: 0,
        cards: Vec::new(),
    }];
    assert!(screen(&ui).is_none());
}

#[test]
fn waiting_acts_show_only_when_the_guest_has_them() {
    let mut ui = fresh();
    assert!(waiting_acts(&ui).is_empty());
    ui.vtt_projections = vec![VttProjectionView {
        id: WAITING.into(),
        label: "Waiting".into(),
        epoch: 0,
        revision: 0,
        cards: vec![VttCardView {
            id: "1".into(),
            title: "Walk".into(),
            values: vec![VttCardValue { label: "Status".into(), value: "Waiting to be sent".into() }],
            badges: Vec::new(),
            actions: vec![VttActionView {
                id: "waiting.withdraw".into(),
                label: "Withdraw".into(),
                explanation: String::new(),
                payload_schema: String::new(),
            }],
        }],
    }];
    assert_eq!(waiting_acts(&ui).len(), 3);
}

#[test]
fn only_a_gm_is_offered_the_gm_seat_controls_for_a_friend() {
    let mut view = ShareView::default();
    for gm in [false, true] {
        let friend = FriendRow {
            player: 3,
            name: "Ada".into(),
            here: true,
            gm,
            builds: false,
            days_left: 7,
        };
        view.gm = false;
        assert!(gm_button(&view, &friend).is_none());
        view.gm = true;
        assert!(gm_button(&view, &friend).is_some());
    }
}
