use super::codes::{FriendCode, InviteCode, Way};
use super::host::{self, Hosting};
use super::join;
use super::opening;
use super::*;
use crate::family_guest::FamilyGuest;
use crate::family_table::FamilyTable;
use crate::family_table::host_net::{HostNet, write_json};
use crate::family_table::invite::{TERMS, now_ms};
use graphshell_host::invitation::{Card, Contact, Invitation};
use isocosm_native::native::GameBindings;
use isocosm_views::{ShareWay, VttProjectionView};
use isonetry::family_network::AdmittedRequestPump;
use isonetry::family_network::reach::Reach;
use personae::InMemoryProvider;
use std::sync::Arc;
use std::time::{Duration, Instant};

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("isocosm-share-{name}-{}", uuid::Uuid::new_v4()))
}

fn memory(seed: u8) -> TableIdentity {
    TableIdentity {
        signer: Arc::new(InMemoryProvider::from_seed([seed; 32])),
    }
}

struct Table {
    table: FamilyTable,
    net: HostNet,
    pumps: Vec<AdmittedRequestPump>,
    ended: Vec<String>,
    heard: Vec<String>,
}

impl Table {
    fn until(
        &mut self,
        guest: &mut FamilyGuest,
        seen: &mut Vec<VttProjectionView>,
        connected: &mut Option<bool>,
        done: impl Fn(&FamilyTable, &[VttProjectionView], Option<bool>) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(90);
        while !done(&self.table, seen, *connected) {
            assert!(
                Instant::now() < deadline,
                "stalled with the guest connected {connected:?} and the host at {}, shown {:?}, map card and heard {:?}, ended {:?}",
                self.table.sequence(),
                seen.iter()
                    .flat_map(|view| view.cards.iter().flat_map(move |card| {
                        card.actions.iter().map(move |action| (&view.id, view.revision, &card.id, &action.id))
                    }))
                    .filter(|(view, ..)| view.as_str() == isocosm_native::MAP)
                    .collect::<Vec<_>>(),
                (
                    seen.iter()
                        .filter(|view| view.id == isocosm_native::MAP)
                        .flat_map(|view| view.cards.iter().filter(|card| card.id == "map"))
                        .flat_map(|card| card.values.iter())
                        .map(|value| (&value.label, value.value.chars().take(200).collect::<String>()))
                        .collect::<Vec<_>>(),
                    &self.heard
                ),
                self.ended
            );
            let (new, _) = self.net.tick(&mut self.table, Arc::new(|| {}));
            self.pumps.extend(new);
            let (table, ended) = (&mut self.table, &mut self.ended);
            self.pumps.retain(|pump| match table.pump_admitted_requests(pump, 8) {
                Ok(_) => true,
                Err(error) => {
                    ended.push(error);
                    false
                },
            });
            let turn = guest.tick();
            self.heard.extend(turn.status);
            if let Some(views) = turn.projections {
                *seen = views;
            }
            *connected = turn.connected.or(*connected);
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn offered(views: &[VttProjectionView], action: &str) -> Option<VttActionRequest> {
    views.iter().find_map(|view| {
        view.cards.iter().find(|card| card.actions.iter().any(|a| a.id == action)).map(|card| {
            VttActionRequest {
                projection: view.id.clone(),
                card: card.id.clone(),
                action: action.into(),
                payload: Vec::new(),
                epoch: view.epoch,
                revision: view.revision,
            }
        })
    })
}

fn rostered(table: &FamilyTable, player: u64) -> bool {
    GameBindings::decode(&table.vtt_section().unwrap())
        .unwrap()
        .shared_players()
        .is_some_and(|players| players.contains(&player))
}

fn characters(table: &mut FamilyTable) -> String {
    let views = table.projections().unwrap();
    let map = views.iter().find(|view| view.id == "vtt:map").unwrap();
    format!("{:?}", map.cards)
}

#[test]
fn codes_are_refused_in_plain_words() {
    let host = memory(61);
    let friend = memory(62);
    let host_contact = Contact::create(&*host.signer, &TERMS).unwrap();
    let friend_contact = Contact::create(&*friend.signer, &TERMS).unwrap();
    let code = join::friend_code(&friend, "Ada").unwrap();
    assert!(!code.contains(char::is_whitespace));
    let wrapped = format!("  {}\n {} ", &code[..40], &code[40..]);
    let read = FriendCode::read(&wrapped, &host_contact, now_ms()).unwrap();
    assert_eq!((read.name.as_str(), read.contact.peer()), ("Ada", friend_contact.peer()));
    let refused = |text: &str, me: &Contact, now: u64| FriendCode::read(text, me, now).err().unwrap();
    assert!(refused("hello", &host_contact, now_ms()).contains("not an Isocosm code"));
    assert!(refused(&code[..code.len() / 2], &host_contact, now_ms()).contains("damaged"));
    assert!(refused(&code, &friend_contact, now_ms()).contains("your own"));
    assert!(refused(&code, &host_contact, now_ms() + 8 * DAY_MS).contains("too old"));
    let swapped = InviteCode::read(&code, &friend_contact, now_ms()).err().unwrap();
    assert!(swapped.contains("friend's code"), "{swapped}");
}

#[test]
fn a_friend_is_invited_joins_makes_a_character_and_is_removed() {
    let root = scratch("table");
    std::fs::create_dir_all(&root).unwrap();
    let owner = memory(71);
    let friend = memory(73);
    let blank = isocosm_native::founding::Blank {
        living: false,
        name: "Shared".into(),
        seed: 3,
        edition: isocosm_native::founding::PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: isocosm_native::founding::Land::Flat,
    };
    let mut table = FamilyTable::create(&blank, &root.join("shared.cosm")).unwrap();
    let hosting = Hosting {
        folder: host::folder(&root, &table),
        way: ShareWay::ThisNetwork,
        table_name: "Shared".into(),
    };
    let net = hosting.open(&mut table, &owner, "", "", Arc::new(|| {})).unwrap();
    let mut held = Table {
        table,
        net,
        pumps: Vec::new(),
        ended: Vec::new(),
        heard: Vec::new(),
    };

    let code = join::friend_code(&friend, "Ada").unwrap();
    let (name, invitation) = hosting.invite(&mut held.table, &owner, &code).unwrap();
    assert_eq!(name, "Ada");
    let rows = host::rows(&held.table, &[], now_ms()).unwrap();
    let player = rows[0].player;
    assert_eq!(
        (rows.len(), rows[0].name.as_str(), rows[0].here, rows[0].gm, rows[0].days_left),
        (1, "Ada", false, false, 7)
    );
    assert!(rostered(&held.table, player));

    let stranger = memory(72);
    let refused = join::accept(&root.join("stranger"), &stranger, &invitation).err().unwrap();
    assert!(refused.contains("someone else"), "{refused}");
    let me = Contact::create(&*friend.signer, &TERMS).unwrap();
    let late = InviteCode::read(&invitation, &me, now_ms() + 8 * DAY_MS).err().unwrap();
    assert!(late.contains("run out"), "{late}");

    let joined_root = root.join("guest");
    let joined = join::accept(&joined_root, &friend, &invitation).unwrap();
    assert_eq!(joined.table, "Shared");
    assert!(join::Joined::remembered(&joined_root).is_some());
    let mut guest = joined
        .start_after(None, &joined_root, &friend, Arc::new(|| {}))
        .unwrap();
    let (mut seen, mut connected) = (Vec::new(), None);
    held.until(&mut guest, &mut seen, &mut connected, |_, views, _| {
        offered(views, "vtt.map-join").is_some()
    });
    let here: Vec<_> = held.pumps.iter().map(|pump| *pump.peer_key().as_bytes()).collect();
    assert!(host::rows(&held.table, &here, now_ms()).unwrap()[0].here);

    let before = held.table.sequence();
    let mut act = offered(&seen, "vtt.map-join").unwrap();
    act.payload = serde_json::json!({ "name": "Wren", "look": "hero" }).to_string().into_bytes();
    guest.invoke(act);
    held.until(&mut guest, &mut seen, &mut connected, |table, views, _| {
        table.sequence() > before && offered(views, "vtt.map-join").is_none()
    });
    assert!(characters(&mut held.table).contains("Wren"));
    let theirs = format!(r#"\"players\":[{player}]"#);
    assert!(characters(&mut held.table).contains(&theirs));

    held.table.set_co_gm(player, true).unwrap();
    assert!(host::rows(&held.table, &[], now_ms()).unwrap()[0].gm);
    held.table.set_co_gm(player, false).unwrap();
    assert!(!host::rows(&held.table, &[], now_ms()).unwrap()[0].gm);

    let renewed = hosting.renew(&mut held.table, &owner, player).unwrap();
    join::accept(&joined_root, &friend, &renewed).unwrap();

    hosting.remove(&mut held.table, &mut held.net, player).unwrap();
    assert!(host::rows(&held.table, &[], now_ms()).unwrap().is_empty());
    assert!(!rostered(&held.table, player));
    assert!(!characters(&mut held.table).contains(&theirs), "Wren is free to be handed on");
    held.until(&mut guest, &mut seen, &mut connected, |_, _, connected| connected == Some(false));
    assert!(held.pumps.is_empty(), "{:?}", held.ended);

    let code = join::friend_code(&friend, "Ada").unwrap();
    hosting.invite(&mut held.table, &owner, &code).unwrap();
    let back = host::rows(&held.table, &[], now_ms()).unwrap();
    assert_eq!((back.len(), back[0].player), (1, player));

    guest.close();
    held.net.close();
    std::fs::remove_dir_all(root).unwrap();
}

fn invitation_code(owner: &TableIdentity, friend: &TableIdentity, session: uuid::Uuid, way: Way) -> String {
    let me = Contact::create(&*friend.signer, &TERMS).unwrap();
    let now = now_ms();
    let invitation = Invitation::issue(&*owner.signer, &TERMS, session, me, false, now, now + DAY_MS)
        .unwrap();
    let card = Card {
        version: graphshell_host::invitation::VERSION,
        session,
        owner: Contact::create(&*owner.signer, &TERMS).unwrap(),
        ticket: "nowhere".into(),
    };
    InviteCode::write("Shared", way, invitation, card).unwrap()
}

#[test]
fn opening_the_table_leaves_a_run_out_invitation_run_out() {
    let root = scratch("expired");
    let owner = memory(81);
    let friend = memory(82);
    let mut table = crate::bench::bench_family_table();
    let hosting = Hosting {
        folder: host::folder(&root, &table),
        way: ShareWay::ThisNetwork,
        table_name: "Shared".into(),
    };
    std::fs::create_dir_all(&hosting.folder).unwrap();
    let contact = Contact::create(&*friend.signer, &TERMS).unwrap();
    let now = now_ms();
    let (_, player) = table
        .invite(&*owner.signer, contact.clone(), now - 8 * DAY_MS, now - DAY_MS)
        .unwrap();
    let stem: String = contact.peer().iter().map(|byte| format!("{byte:02x}")).collect();
    let file = hosting.folder.join(format!("guest-{stem}.contact.json"));
    write_json(&file, &contact).unwrap();
    let mut net = hosting.open(&mut table, &owner, "", "", Arc::new(|| {})).unwrap();
    let (_, notes) = net.tick(&mut table, Arc::new(|| {}));
    assert_eq!(host::rows(&table, &[], now_ms()).unwrap()[0].days_left, 0, "{notes:?}");
    hosting.renew(&mut table, &owner, player).unwrap();
    assert_eq!(host::rows(&table, &[], now_ms()).unwrap()[0].days_left, 7);
    net.close();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn removing_a_friend_while_closed_takes_their_files_away() {
    let root = scratch("closed");
    let owner = memory(83);
    let friend = memory(84);
    let mut table = crate::bench::bench_family_table();
    let hosting = Hosting {
        folder: host::folder(&root, &table),
        way: ShareWay::ThisNetwork,
        table_name: "Shared".into(),
    };
    let net = hosting.open(&mut table, &owner, "", "", Arc::new(|| {})).unwrap();
    let code = join::friend_code(&friend, "Ada").unwrap();
    hosting.invite(&mut table, &owner, &code).unwrap();
    net.close();
    let player = host::rows(&table, &[], now_ms()).unwrap()[0].player;
    host::remove_closed(&root, &mut table, player).unwrap();
    let left: Vec<_> = std::fs::read_dir(&hosting.folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("guest-"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    let mut net = hosting.open(&mut table, &owner, "", "", Arc::new(|| {})).unwrap();
    let (_, notes) = net.tick(&mut table, Arc::new(|| {}));
    assert!(notes.iter().all(|note| !note.contains("not invited")), "{notes:?}");
    net.close();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_invitation_for_another_way_of_connecting_starts_the_guest_again() {
    let root = scratch("way");
    let owner = memory(85);
    let friend = memory(86);
    let session = uuid::Uuid::new_v4();
    let code = |way| invitation_code(&owner, &friend, session, way);
    let joined = join::accept(&root, &friend, &code(Way::ThisNetwork)).unwrap();
    let mut guest = Some(
        joined
            .start_after(None, &root, &friend, Arc::new(|| {}))
            .unwrap(),
    );
    let mut sharing = Sharing::default();
    sharing.joined = Some(joined);
    let mut take = |way: Way, guest: &mut Option<FamilyGuest>| {
        sharing
            .accept_while_joined(&root, &friend, &code(way), guest, Arc::new(|| {}))
            .unwrap()
    };
    assert!(!take(Way::ThisNetwork, &mut guest));
    assert!(take(Way::Reticulum, &mut guest));
    assert!(matches!(guest.as_ref().unwrap().reach(), Reach::Reticulum { .. }));
    guest.take().unwrap().close();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn opening_and_joining_do_not_wait_for_the_connection() {
    let root = scratch("connecting");
    let owner = memory(89);
    let friend = memory(90);
    let mut table = crate::bench::bench_family_table();
    let hosting = Hosting {
        folder: host::folder(&root, &table),
        way: ShareWay::ThisNetwork,
        table_name: "Shared".into(),
    };
    let opening =
        opening::Opening::start(hosting, owner, Reach::ThisNetwork, Arc::new(|| {})).unwrap();
    let bound = loop {
        if let Some(bound) = opening.poll() {
            break bound;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let (hosting, net) = opening.complete(bound, Some(&mut table), Arc::new(|| {})).unwrap();
    assert!(hosting.folder.is_dir());
    net.close();

    let joined = join::accept(
        &root,
        &friend,
        &invitation_code(&memory(91), &friend, uuid::Uuid::new_v4(), Way::Internet),
    )
    .unwrap();
    let guest = joined
        .start_after(None, &root, &friend, Arc::new(|| {}))
        .unwrap();
    assert!(!guest.connected_carrier());
    guest.close();
    std::fs::remove_dir_all(root).unwrap();
}

fn befriend(table: &mut FamilyTable, owner: &TableIdentity, seed: u8) -> (u64, [u8; 32]) {
    let contact = Contact::create(&*memory(seed).signer, &TERMS).unwrap();
    let peer = contact.peer();
    let now = now_ms();
    let (_, player) =
        table.invite_player(&*owner.signer, contact, None, now, now + DAY_MS).unwrap();
    (player, peer)
}

fn seats(table: &FamilyTable) -> std::collections::BTreeSet<u64> {
    let game = GameBindings::decode(&table.vtt_section().unwrap()).unwrap();
    game.seats().unwrap().gms.clone()
}

fn founded(root: &std::path::Path) -> FamilyTable {
    std::fs::create_dir_all(root).unwrap();
    let blank = isocosm_native::founding::Blank {
        living: false,
        name: "Shared".into(),
        seed: 3,
        edition: isocosm_native::founding::PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: isocosm_native::founding::Land::Flat,
    };
    FamilyTable::create(&blank, &root.join("shared.cosm")).unwrap()
}

fn refused(result: Result<(), String>) {
    let why = result.unwrap_err();
    assert!(why.starts_with("Only a GM"), "{why}");
}

#[test]
fn a_successor_window_cannot_seat_anyone_as_somebody_else() {
    let root = scratch("successor-seats");
    let owner = memory(81);
    let mut table = founded(&root);
    let (successor, peer) = befriend(&mut table, &owner, 82);
    let (other, _) = befriend(&mut table, &owner, 83);
    let gms = seats(&table);
    assert!(table.runs_seats().unwrap());
    drop(table);

    let host = isonetry::family::FamilyHost::resume_file(
        &root.join("shared.cosm"),
        cosmograph::Execution::Grouped,
        Default::default(),
        Default::default(),
    )
    .unwrap();
    let mut table = FamilyTable::successor(host, peer).unwrap();
    assert!(!table.runs_seats().unwrap());
    refused(table.set_co_gm(successor, true));
    refused(table.set_co_gm(other, true));
    assert_eq!(seats(&table), gms);
    let (late, _) = befriend(&mut table, &owner, 84);
    assert!(rostered(&table, late));
    table.remove_friend(late).unwrap();
    assert!(!rostered(&table, late));
    assert_eq!(seats(&table), gms);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_host_who_gave_up_the_gm_seat_cannot_hand_it_out_or_take_it_away() {
    let root = scratch("released-seats");
    let owner = memory(85);
    let mut table = founded(&root);
    let (co, _) = befriend(&mut table, &owner, 86);
    let (other, _) = befriend(&mut table, &owner, 87);
    table.set_co_gm(co, true).unwrap();
    let views = table.projections().unwrap();
    let release = offered(&views, "vtt.seat-release").unwrap();
    assert_eq!(table.invoke(release).unwrap(), chirograph::IntentResult::Accepted);
    let gms = seats(&table);
    assert_eq!(gms, std::collections::BTreeSet::from([co]));

    assert!(!table.runs_seats().unwrap());
    refused(table.set_co_gm(co, false));
    refused(table.set_co_gm(other, true));
    refused(table.remove_friend(co).map(drop));
    assert_eq!(seats(&table), gms);
    assert_eq!(table.friends().unwrap().len(), 2);
    table.remove_friend(other).unwrap();
    assert!(!rostered(&table, other));
    let (late, _) = befriend(&mut table, &owner, 88);
    assert!(rostered(&table, late));
    assert_eq!(seats(&table), gms);
    std::fs::remove_dir_all(root).unwrap();
}
