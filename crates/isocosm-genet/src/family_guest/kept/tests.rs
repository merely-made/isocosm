use super::*;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_native::founding::{Blank, Land, PackSet};

#[test]
fn an_answer_saved_by_an_earlier_run_is_never_sent() {
    let path = std::env::temp_dir().join(format!("isocosm-kept-{}.json", uuid::Uuid::new_v4()));
    let waiting = |number: u64, action: &str| Waiting {
        number,
        projection: "vtt:table".into(),
        source: "claim:1".into(),
        name: "Give my yes".into(),
        action: action.into(),
        payload: Vec::new(),
        sending: false,
        turned_stale: false,
    };
    let saved = Saved {
        waiting: VecDeque::from([
            waiting(1, LIVE[0]),
            waiting(2, "vtt.map-settle"),
            waiting(3, "vtt.seat-claim"),
        ]),
        next: 3,
        ..Saved::default()
    };
    std::fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();
    let mut table = Table::open(path.clone());
    assert!(table.answers.iter().any(|answer| answer.contains("not sent")));
    assert_eq!(table.next_to_send().map(|sent| sent.number), Some(3));
    assert!(table.next_to_send().is_none());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_view_changes_only_once_all_its_cards_are_here() {
    let blank = Blank {
        living: false,
        name: "Harrow Vale".into(),
        seed: 7,
        edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: Land::Flat,
    };
    let founded = blank.found().unwrap();
    let host = ParticipantHandle(founded.host);
    let world = cosmograph_host::world::World::with_sections(founded.session, founded.sections);
    let mut gm = isocosm_native::VttEndpoint::for_table(&world, host, Seat::Dm).unwrap();
    let offers = gm.describe().projections;
    let offer = offers.into_iter().find(|offer| offer.request.session.0 == MAP).unwrap();
    let path = std::env::temp_dir().join(format!("isocosm-kept-{}.json", uuid::Uuid::new_v4()));
    let mut table = Table::open(path.clone());
    table.offered(std::slice::from_ref(&offer));
    let first = gm.snapshot(offer.request.clone()).unwrap();
    for request in table.missing_cards(std::slice::from_ref(&first)) {
        table.keep_card(gm.resource(request).unwrap());
    }
    assert!(table.missing_cards(std::slice::from_ref(&first)).is_empty());
    let site = world.read_sections(|session, _| *session.sim.state().sites.keys().next().unwrap());
    let look = serde_json::json!({"site": site.unwrap(), "at": [1500, 1500]}).to_string();
    let elsewhere = chirograph::IntentInvocation {
        session: first.session.clone(),
        target: first.scene.active_items_in_order()[0].0,
        observed_epoch: first.scene.epoch,
        observed_revision: first.scene.revision,
        payload: isocosm_native::vtt_payload("vtt.map-look", look.as_bytes()).unwrap(),
        intent: "vtt.map-look".into(),
    };
    table.hold(first);
    let shown = table.views(true).unwrap();
    assert_eq!(shown.len(), 1);

    assert_eq!(gm.invoke(elsewhere).unwrap(), chirograph::IntentResult::Accepted);
    let second = gm.snapshot(offer.request).unwrap();
    let missing = table.missing_cards(std::slice::from_ref(&second));
    assert!(!missing.is_empty());
    assert_eq!(table.views(true).unwrap(), shown);
    for request in missing {
        table.keep_card(gm.resource(request).unwrap());
    }
    assert_eq!(table.views(true).unwrap(), shown);
    table.hold(second);
    assert_ne!(table.views(true).unwrap(), shown);

    let words = table.cut_off("Place (Map)");
    assert!(words.contains("Place (Map)") && words.contains("Check the table"));
    std::fs::remove_file(path).ok();
}
