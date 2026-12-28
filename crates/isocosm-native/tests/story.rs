use chirograph::{
    IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest,
};
use cosmograph::{Command, Execution, Session};
use cosmograph_host::world::World;
use cosmograph_overlay::{ParticipantHandle, Seat};
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_core::table_map::{MAP_VALUE, TableMap};
use isocosm_core::table_story::{
    self as story, ENTRY_VALUE, EntryKind, EntryView, Reach, STORY_VALUE, StoryView,
};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::{MAP, STORY, VttEndpoint, vtt_payload};
use serde_json::{Value, json};

fn read(endpoint: &mut VttEndpoint, session: &str) -> (ProjectionSnapshot, Vec<PortableCardV1>) {
    let offers = endpoint.describe().projections;
    let offer = offers
        .into_iter()
        .find(|o| o.request.session.0 == session)
        .unwrap();
    let snapshot = endpoint.snapshot(offer.request).unwrap();
    let mut cards = Vec::new();
    for offer in snapshot.presentation.offers.values().flatten() {
        let request = ResourceRequest {
            session: snapshot.session.clone(),
            resource: offer.resource.clone(),
        };
        let resource = endpoint.resource(request).unwrap().bytes;
        cards.push(serde_json::from_slice(&resource).unwrap());
    }
    (snapshot, cards)
}

fn everything_sent(endpoint: &mut VttEndpoint) -> String {
    let mut sent = String::new();
    for offer in endpoint.describe().projections {
        let Ok(snapshot) = endpoint.snapshot(offer.request) else {
            continue;
        };
        sent.push_str(&format!("{snapshot:?}"));
        for offer in snapshot.presentation.offers.values().flatten() {
            let request = ResourceRequest {
                session: snapshot.session.clone(),
                resource: offer.resource.clone(),
            };
            let resource = endpoint.resource(request).unwrap().bytes;
            sent.push_str(&String::from_utf8_lossy(&resource));
        }
    }
    sent
}

fn told(endpoint: &mut VttEndpoint) -> (StoryView, Vec<EntryView>) {
    let (_, cards) = read(endpoint, STORY);
    let mut view = None;
    let mut entries = Vec::new();
    for value in cards.into_iter().flat_map(|card| card.values) {
        if value.label == STORY_VALUE {
            view = Some(serde_json::from_str(&value.value).unwrap());
        } else if value.label == ENTRY_VALUE {
            entries.push(serde_json::from_str::<EntryView>(&value.value).unwrap());
        }
    }
    entries.sort_by_key(|entry| entry.id);
    (view.unwrap(), entries)
}

fn map(endpoint: &mut VttEndpoint) -> TableMap {
    let (_, cards) = read(endpoint, MAP);
    let value = cards
        .iter()
        .flat_map(|c| &c.values)
        .find(|v| v.label == MAP_VALUE)
        .unwrap();
    serde_json::from_str(&value.value).unwrap()
}

fn act_on(endpoint: &mut VttEndpoint, session: &str, intent: &str, payload: Value) -> IntentResult {
    let (snapshot, _) = read(endpoint, session);
    let (target, _) = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .next()
        .unwrap();
    endpoint
        .invoke(IntentInvocation {
            session: snapshot.session.clone(),
            target,
            observed_epoch: snapshot.scene.epoch,
            observed_revision: snapshot.scene.revision,
            payload: vtt_payload(intent, payload.to_string().as_bytes()).unwrap(),
            intent: intent.into(),
        })
        .unwrap()
}

fn done(endpoint: &mut VttEndpoint, intent: &str, payload: Value) {
    assert_eq!(
        act_on(endpoint, STORY, intent, payload),
        IntentResult::Accepted,
        "{intent}"
    );
}

fn refused(endpoint: &mut VttEndpoint, intent: &str, payload: Value) {
    let result = act_on(endpoint, STORY, intent, payload.clone());
    assert!(
        matches!(result, IntentResult::Rejected { .. }),
        "{intent} {payload} {result:?}"
    );
}

struct Table {
    world: World,
    gm: VttEndpoint,
    ada: VttEndpoint,
    bo: VttEndpoint,
    host: u64,
    ada_id: u64,
    bo_id: u64,
}

fn seat(world: &World, name: &str) -> (VttEndpoint, u64) {
    let joined = world.command(Command::Join).unwrap();
    let id: u64 = joined
        .strip_prefix("participant:")
        .unwrap()
        .parse()
        .unwrap();
    let mut endpoint = VttEndpoint::for_table(world, ParticipantHandle(id), Seat::Player).unwrap();
    let join = json!({"name": name, "look": "knight"});
    assert_eq!(
        act_on(&mut endpoint, MAP, "vtt.map-join", join),
        IntentResult::Accepted
    );
    (endpoint, id)
}

fn table() -> Table {
    let blank = Blank {
        living: false,
        name: "Harrow Vale".into(),
        seed: 7,
        edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: Land::Flat,
    };
    let founded = blank.found().unwrap();
    let world = World::with_sections(founded.session, founded.sections);
    let host = founded.host;
    let gm = VttEndpoint::for_table(&world, ParticipantHandle(host), Seat::Dm).unwrap();
    let (ada, ada_id) = seat(&world, "Ada Fen");
    let (bo, bo_id) = seat(&world, "Bo Reed");
    Table {
        world,
        gm,
        ada,
        bo,
        host,
        ada_id,
        bo_id,
    }
}

fn body(view: &StoryView, name: &str) -> u64 {
    view.cast
        .iter()
        .find(|member| member.name == name)
        .unwrap()
        .body
}

#[test]
fn everyone_talks_and_a_whisper_reaches_only_the_chosen() {
    let mut t = table();
    let (view, _) = told(&mut t.ada);
    let (ada, bo) = (body(&view, "Ada Fen"), body(&view, "Bo Reed"));

    done(&mut t.ada, story::SAY, json!({"text": "The ford is deep."}));
    done(
        &mut t.ada,
        story::SAY,
        json!({"text": "I will cross first.", "speaker": ada}),
    );
    refused(
        &mut t.ada,
        story::SAY,
        json!({"text": "Mine now.", "speaker": bo}),
    );
    refused(
        &mut t.gm,
        story::SAY,
        json!({"text": "I give up.", "speaker": ada}),
    );
    refused(
        &mut t.ada,
        story::SAY,
        json!({"text": "Night falls.", "narrate": true}),
    );
    refused(&mut t.ada, story::SAY, json!({"text": "   "}));
    done(
        &mut t.gm,
        story::SAY,
        json!({"text": "Night falls.", "narrate": true}),
    );
    done(
        &mut t.bo,
        story::SAY,
        json!({"text": "/roll 2d6+3 to wade"}),
    );
    refused(&mut t.bo, story::SAY, json!({"text": "/roll"}));
    refused(&mut t.bo, story::SAY, json!({"text": "/roll a fish"}));
    let secret = json!({"text": "quietmarmot under the bridge", "to": [t.host]});
    done(&mut t.ada, story::SAY, secret);
    let hidden_roll = json!({"text": "/roll d20 sneakingheron", "to": [t.ada_id]});
    done(&mut t.gm, story::SAY, hidden_roll);
    refused(
        &mut t.ada,
        story::SAY,
        json!({"text": "me", "to": [t.ada_id]}),
    );

    let (gm, _) = told(&mut t.gm);
    let (ada_sees, _) = told(&mut t.ada);
    let (bo_sees, _) = told(&mut t.bo);
    let words = |view: &StoryView| {
        view.talk
            .iter()
            .map(|line| line.text.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(words(&ada_sees).len(), 6);
    assert_eq!(words(&gm).len(), 6);
    assert_eq!(
        words(&bo_sees),
        [
            "The ford is deep.",
            "I will cross first.",
            "Night falls.",
            "to wade"
        ]
    );
    assert_eq!(bo_sees.talk[1].who, "Ada Fen");
    assert!(bo_sees.talk[2].narration && bo_sees.talk[2].who == "Narrator");
    let rolled = bo_sees.talk[3].roll.clone().unwrap();
    assert_eq!((rolled.expr.as_str(), rolled.dice.len()), ("2d6+3", 2));
    assert!(bo_sees.talk[3].mine && (5..=15).contains(&rolled.total));
    assert_eq!(ada_sees.talk[4].to, ["GM"]);
    let sent = everything_sent(&mut t.bo);
    assert!(sent.contains("The ford is deep."));
    assert!(!sent.contains("quietmarmot") && !sent.contains("sneakingheron"));
    assert!(everything_sent(&mut t.ada).contains("quietmarmot"));
    assert!(everything_sent(&mut t.gm).contains("sneakingheron"));
}

#[test]
fn the_journal_is_shared_secrets_stay_secret_and_names_follow() {
    let mut t = table();
    let (view, _) = told(&mut t.ada);
    let (ada, bo) = (body(&view, "Ada Fen"), body(&view, "Bo Reed"));

    done(
        &mut t.ada,
        story::WRITE,
        json!({"kind": "Person", "name": "", "body": ada,
        "text": "Raised by millers.", "tags": ["miller", " miller ", "ford"]}),
    );
    done(
        &mut t.ada,
        story::WRITE,
        json!({"kind": "Place", "name": "The Mill"}),
    );
    done(
        &mut t.gm,
        story::WRITE,
        json!({"kind": "Person", "name": "vexedotter",
        "text": "gloomybadger", "reach": "Gm"}),
    );
    done(
        &mut t.ada,
        story::WRITE,
        json!({"kind": "Note", "name": "privatewren",
        "reach": "Author"}),
    );
    refused(
        &mut t.bo,
        story::WRITE,
        json!({"kind": "Note", "name": " "}),
    );

    let (_, entries) = told(&mut t.ada);
    let names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Ada Fen", "The Mill", "privatewren"]);
    assert_eq!(entries[0].tags, ["miller", "ford"]);
    let (person, mill, private) = (entries[0].id, entries[1].id, entries[2].id);
    let (_, entries) = told(&mut t.gm);
    let secret = entries.iter().find(|e| e.name == "vexedotter").unwrap().id;
    assert!(entries.iter().all(|e| e.name != "privatewren"));

    done(
        &mut t.ada,
        story::LINK,
        json!({"from": person, "to": mill, "words": "grew up at"}),
    );
    done(
        &mut t.gm,
        story::LINK,
        json!({"from": secret, "to": person, "words": "slyferret"}),
    );
    done(
        &mut t.gm,
        story::LINK,
        json!({"from": mill, "to": person, "words": "hiddenlynx", "reach": "Gm"}),
    );
    refused(
        &mut t.bo,
        story::LINK,
        json!({"from": person, "to": secret, "words": "knows"}),
    );
    refused(
        &mut t.gm,
        story::LINK,
        json!({"from": person, "to": private, "words": "knows"}),
    );

    for word in [
        "vexedotter",
        "gloomybadger",
        "slyferret",
        "hiddenlynx",
        "privatewren",
    ] {
        assert!(!everything_sent(&mut t.bo).contains(word), "{word}");
    }
    assert!(!everything_sent(&mut t.gm).contains("privatewren"));
    let (_, seen) = told(&mut t.bo);
    let mill_seen = seen.iter().find(|e| e.id == mill).unwrap();
    assert_eq!(mill_seen.ties.len(), 1);
    assert_eq!(
        (mill_seen.ties[0].words.as_str(), mill_seen.ties[0].outward),
        ("grew up at", false)
    );
    assert!(!mill_seen.editable && !mill_seen.ties[0].editable);

    refused(
        &mut t.bo,
        story::WRITE,
        json!({"id": mill, "kind": "Place", "name": "Bo's Mill"}),
    );
    refused(&mut t.bo, story::REMOVE, json!({"id": mill}));
    refused(&mut t.bo, story::REVEAL, json!({"id": secret}));
    refused(
        &mut t.gm,
        story::WRITE,
        json!({"id": mill, "kind": "Place", "name": "The Mill", "reach": "Author"}),
    );
    done(
        &mut t.gm,
        story::WRITE,
        json!({"id": mill, "kind": "Place", "name": "The Old Mill", "text": "Burned."}),
    );
    let (_, seen) = told(&mut t.bo);
    let edited = seen.iter().find(|e| e.id == mill).unwrap();
    assert_eq!(
        (edited.name.as_str(), edited.text.as_str()),
        ("The Old Mill", "Burned.")
    );
    assert!(edited.author == "Ada Fen");

    done(&mut t.gm, story::REVEAL, json!({"id": secret}));
    let (_, seen) = told(&mut t.bo);
    assert!(
        seen.iter()
            .any(|e| e.name == "vexedotter" && e.reach == Reach::Everyone)
    );
    assert!(everything_sent(&mut t.bo).contains("slyferret"));

    done(
        &mut t.ada,
        story::SAY,
        json!({"text": "Here.", "speaker": ada}),
    );
    refused(
        &mut t.bo,
        story::RENAME,
        json!({"body": ada, "name": "Nobody"}),
    );
    done(
        &mut t.ada,
        story::RENAME,
        json!({"body": ada, "name": "Ada Miller"}),
    );
    done(
        &mut t.gm,
        story::RENAME,
        json!({"body": bo, "name": "Bo Thatcher"}),
    );
    let (view, seen) = told(&mut t.bo);
    assert_eq!(view.talk[0].who, "Ada Miller");
    assert!(
        seen.iter()
            .any(|e| e.id == person && e.name == "Ada Miller")
    );
    let mut people: Vec<_> = map(&mut t.gm).people.into_iter().map(|p| p.name).collect();
    people.sort();
    assert_eq!(people, ["Ada Miller", "Bo Thatcher"]);

    let site = map(&mut t.gm).site;
    done(
        &mut t.gm,
        story::PIN,
        json!({"id": mill, "pin": {"site": site, "at": [40, 41]}}),
    );
    refused(
        &mut t.gm,
        story::PIN,
        json!({"id": person, "pin": {"site": site, "at": [1, 1]}}),
    );
    refused(&mut t.bo, story::PIN, json!({"id": mill}));
    let (_, seen) = told(&mut t.bo);
    let pinned = seen.iter().find(|e| e.id == mill).unwrap();
    assert_eq!(
        (pinned.kind, pinned.pin.unwrap().at),
        (EntryKind::Place, [40, 41])
    );

    done(&mut t.ada, story::REMOVE, json!({"id": person}));
    let (_, seen) = told(&mut t.bo);
    assert!(
        seen.iter()
            .all(|e| e.id != person && e.ties.iter().all(|tie| tie.other != person))
    );

    let saved = t.world.read(|session| session.save()).unwrap();
    let sections = t
        .world
        .read_sections(|_, sections| sections.clone())
        .unwrap();
    let again = World::with_sections(Session::load(saved, Execution::Grouped).unwrap(), sections);
    let mut bo = VttEndpoint::for_table(&again, ParticipantHandle(t.bo_id), Seat::Player).unwrap();
    let (reopened, entries) = told(&mut bo);
    assert_eq!(reopened.talk, view.talk);
    assert_eq!(entries, seen);
}
