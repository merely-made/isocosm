//! An ordinary seat learns a selected book's spell through its disclosed cards.

use super::*;
use chirograph::{ContentHash, ProjectionSession, ProjectionSnapshot, ResourceRequest};
use cosmograph_overlay::ParticipantHandle;
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_native::{AUTHORING, SHEETS, VttEndpoint, founding::PackSet};
use isocosm_system::ars::sample::BONISAGUS_MAGUS;
use std::{fs, process::Child};

const BOOK: &str = "book:ars5-covenants:references.toml";
const SPELL: &str = "the-invisible-glass-worker";
const PICK: &str = "vtt.draft-the-invisible-glass-worker";
const CHILD_TEST: &str = "family_guest::tests::ars::covenants_guest_process";
const CHILD_HANDOFF: &str = "ISOCOSM_TEST_ARS_GUEST_HANDOFF";
const PROBES: &str = "resource-probes.json";

/// Use the product's normal sibling `packs` discovery in another process.
/// Hold one executable hardlink and a copy of the base Ars edition only.
struct GuestInstall {
    dir: PathBuf,
    child: Option<Child>,
}

impl GuestInstall {
    fn start(&mut self, handoff: &std::path::Path, host_packs: &std::path::Path) {
        // The optional remote runner transfers only the ordinary seat's
        // invitation, table card and probe addresses. The host keeps its
        // supplement, other contacts and the distinct replica's grant.
        if let Some(peer) = std::env::var_os("ISOCOSM_TEST_ARS_GUEST_SSH") {
            let runner =
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/ars-guest.py");
            self.child = Some(
                std::process::Command::new("python")
                    .arg(runner)
                    .arg(peer)
                    .arg(handoff)
                    .arg(CHILD_TEST)
                    .spawn()
                    .unwrap(),
            );
            return;
        }
        let install = self.dir.join("guest-install");
        let rules = install.join("packs").join("ars5");
        fs::create_dir_all(&rules).unwrap();
        // The real base book fits in a few KiB. Bound copies even if a
        // development installation beside the host binary has other files.
        let mut copied = 0;
        for file in fs::read_dir(host_packs.join("ars5")).unwrap() {
            let file = file.unwrap();
            let metadata = file.metadata().unwrap();
            assert!(
                metadata.is_file(),
                "the fixture expects the packaged base-edition files"
            );
            copied += metadata.len();
            assert!(
                copied <= 1024 * 1024,
                "base edition exceeded the guest fixture budget"
            );
            fs::copy(file.path(), rules.join(file.file_name())).unwrap();
        }
        let source = std::env::current_exe().unwrap();
        let exe = install.join(source.file_name().unwrap());
        if let Err(error) = fs::hard_link(&source, &exe) {
            assert!(
                source.metadata().unwrap().len() <= 96 * 1024 * 1024,
                "guest executable hardlink failed ({error}) and exceeds the bounded copy budget"
            );
            fs::copy(source, &exe).unwrap();
        }
        self.child = Some(
            std::process::Command::new(exe)
                .args(["--ignored", "--exact", CHILD_TEST, "--nocapture"])
                .current_dir(install)
                .env(CHILD_HANDOFF, handoff)
                .spawn()
                .unwrap(),
        );
    }
}

impl Drop for GuestInstall {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn wait_for(label: &str, mut complete: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !complete() {
        assert!(Instant::now() < deadline, "timed out waiting for {label}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn snapshot(endpoint: &mut VttEndpoint, page: &str) -> ProjectionSnapshot {
    let offer = endpoint
        .describe()
        .projections
        .into_iter()
        .find(|offer| offer.request.session.0 == page)
        .unwrap();
    endpoint.snapshot(offer.request).unwrap()
}

fn press(endpoint: &mut VttEndpoint, page: &str, action: &str) {
    let snapshot = snapshot(endpoint, page);
    let target = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find_map(|(id, _)| {
            snapshot
                .presentation
                .offers_for(id)
                .into_iter()
                .flatten()
                .any(|offer| {
                    offer
                        .semantics
                        .actions
                        .iter()
                        .any(|item| item.intent.0 == action)
                })
                .then_some(id)
        })
        .unwrap_or_else(|| panic!("{action} was not offered on {page}"));
    let result = endpoint
        .invoke(chirograph::IntentInvocation {
            session: snapshot.session,
            target,
            observed_epoch: snapshot.scene.epoch,
            observed_revision: snapshot.scene.revision,
            intent: action.into(),
            payload: Vec::new(),
        })
        .unwrap();
    assert_eq!(result, IntentResult::Accepted, "{action}");
}

fn card_resource(snapshot: &ProjectionSnapshot, matches: impl Fn(&str) -> bool) -> ResourceRequest {
    let target = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, card)| {
            let source = snapshot.scene.tables.sources[card.source.0 as usize]
                .as_ref()
                .unwrap();
            matches(&source.id)
        })
        .expect("expected the card in the issuing seat's manifest")
        .0;
    let offer = snapshot
        .presentation
        .offers_for(target)
        .unwrap()
        .first()
        .unwrap();
    ResourceRequest {
        session: snapshot.session.clone(),
        resource: offer.resource,
    }
}

#[test]
fn invited_seat_plays_selected_book_content_without_a_pack_download() {
    let edition = PackSet::with_supplements("ars5", &["ars5-covenants".into()].into()).unwrap();
    let (mut table, player_id) =
        crate::campaign_store::bench_family_table_with_edition(edition, None);
    let mut draft = table
        .test_player_endpoint(ParticipantHandle(player_id))
        .unwrap();
    press(&mut draft, SHEETS, "vtt.sheet-create");
    for (_, choice) in BONISAGUS_MAGUS
        .iter()
        .take_while(|(slot, _)| *slot != "spell")
    {
        press(&mut draft, SHEETS, &format!("vtt.draft-{choice}"));
    }
    drop(draft);

    let gm_views = table.projections().unwrap();
    assert_eq!(
        table.invoke(request(&gm_views, "vtt.book-open")).unwrap(),
        IntentResult::Accepted
    );
    let gm_views = table.projections().unwrap();
    assert_eq!(
        table.invoke(request(&gm_views, "vtt.book-keep")).unwrap(),
        IntentResult::Accepted
    );
    table.projections().unwrap();
    let authors = table.test_host_snapshot(AUTHORING).unwrap();
    let gm_contents = card_resource(authors, |id| id == BOOK);
    let gm_reference = card_resource(authors, |id| id.starts_with("book-kept:"));

    let mut install = GuestInstall {
        dir: handoff(),
        child: None,
    };
    let handoff = install.dir.join("handoff");
    let owner = Arc::new(InMemoryProvider::from_seed([91; 32]));
    let reader = InMemoryProvider::from_seed([92; 32]);
    let replica_identity = InMemoryProvider::from_seed([93; 32]);
    let replica_contact = Contact::create(&replica_identity, &TERMS).unwrap();
    let mut host = table
        .host_peers(
            owner.clone(),
            handoff.clone(),
            Some(replica_contact.clone()),
            Arc::new(|| {}),
        )
        .unwrap();
    let contact = Contact::create(&reader, &TERMS).unwrap();
    let now = crate::family_table::invite::now_ms();
    let (invitation, assigned) = table
        .invite_player(&*owner, contact, Some(player_id), now, now + 3_600_000)
        .unwrap();
    assert_eq!(assigned, player_id);
    if std::env::var_os("ISOCOSM_TEST_ARS_GUEST_SSH").is_some() {
        let file = replica_file(&invitation.guest).replace(".replica.json", ".invitation.json");
        write_json(&handoff.join(file), &invitation).unwrap();
    }

    let host_packs = isocosm_campaign::bundled_root().unwrap();
    let offer: ReplicaOffer = read_json(&handoff.join(replica_file(&replica_contact))).unwrap();
    let probes = ["references.toml", "spells.toml"].map(|record| {
        let bytes = fs::read(host_packs.join("ars5-covenants").join(record)).unwrap();
        ResourceRequest {
            session: ProjectionSession(SHEETS.to_owned()),
            resource: ContentHash::of(&bytes),
        }
    });
    write_json(
        &handoff.join(PROBES),
        &[
            gm_contents,
            gm_reference,
            probes[0].clone(),
            probes[1].clone(),
            offer.card.checkpoint.request(),
        ],
    )
    .unwrap();
    install.start(&handoff, &host_packs);

    let mut pumps = Vec::new();
    wait_for("the isolated guest to act and leave", || {
        if let Some(status) = install.child.as_mut().unwrap().try_wait().unwrap() {
            assert!(status.success(), "isolated guest failed: {status}");
            install.child = None;
            return true;
        }
        let (new, notes) = host.tick(&mut table, Arc::new(|| {}));
        pumps.extend(new);
        assert!(
            notes
                .iter()
                .all(|note| !note.contains("refused") && !note.contains("failed")),
            "{notes:?}"
        );
        pumps.retain(|pump| match table.pump_admitted_requests(pump, 8) {
            Ok(_) => true,
            Err(error) if error.contains("bridge is closed") => false,
            Err(error) => panic!("serving isolated guest: {error}"),
        });
        false
    });
    let state = table.edition_state().unwrap().unwrap();
    assert!(
        state
            .drafts
            .values()
            .any(|draft| draft.choices.iter().any(|entry| entry.value == SPELL))
    );
    // The guest never receives this grant. A separate opted-in peer must
    // restore the signed checkpoint and catch up through the accepted choice.
    let (mut replica, _) =
        FamilyGuest::start(Arc::new(replica_identity), handoff, true, Arc::new(|| {})).unwrap();
    turns(
        &mut table,
        &mut host,
        &mut replica,
        &mut pumps,
        &mut Vec::new(),
        |table, peer, views| peer.sequence() == Some(table.sequence()) && !views.is_empty(),
    );
    assert_eq!(
        replica.replica().unwrap().snapshot().unwrap().save,
        table.world_save().unwrap()
    );
    eprintln!(
        "CP6: separate replica restored the accepted world at {}",
        table.sequence()
    );
    replica.close();
    host.close();
}

#[test]
#[ignore = "launched in an isolated installation by invited_seat_plays_selected_book_content_without_a_pack_download"]
fn covenants_guest_process() {
    let Some(handoff) = std::env::var_os(CHILD_HANDOFF).map(PathBuf::from) else {
        return;
    };
    let local_root = isocosm_campaign::bundled_root().unwrap();
    let expected_root = std::env::current_exe().unwrap().with_file_name("packs");
    assert_eq!(
        local_root.canonicalize().unwrap(),
        expected_root.canonicalize().unwrap()
    );
    assert!(isocosm_campaign::bundled_pack("ars5").is_ok());
    assert!(!local_root.join("ars5-covenants").exists());
    assert!(isocosm_campaign::bundled_pack("ars5-covenants").is_err());
    let reader = Arc::new(InMemoryProvider::from_seed([92; 32]));
    let (mut first, _) =
        FamilyGuest::start(reader.clone(), handoff.clone(), false, Arc::new(|| {})).unwrap();
    wait_for("the initial disclosed Covenants choice", || {
        first
            .tick()
            .projections
            .is_some_and(|views| has_action(&views, PICK))
    });
    assert!(first.replica().is_none());
    first.close();
    let (mut guest, _) =
        FamilyGuest::start(reader, handoff.clone(), false, Arc::new(|| {})).unwrap();
    let mut seen = Vec::new();
    wait_for("the Covenants draft choice", || {
        if let Some(views) = guest.tick().projections {
            seen = views;
        }
        has_action(&seen, PICK)
    });
    assert!(!has_action(&seen, "vtt.book-open") && !has_action(&seen, "vtt.book-keep"));
    assert!(guest.replica().is_none());
    let mut guest_ui =
        isocosm_views::UiState::new(isocosm_core::MapDocument::new("Invited seat", 1, 1));
    guest_ui.set_vtt_projections(seen.clone());
    let (_, option) = guest_ui
        .vtt_projections
        .iter()
        .filter(|view| view.id == SHEETS)
        .flat_map(|view| {
            view.cards
                .iter()
                .flat_map(move |card| card.actions.iter().map(move |action| (card, action)))
        })
        .find(|(_, option)| option.id == PICK)
        .unwrap();
    assert!(option.label.contains("The Invisible Glass-worker"));
    assert!(option.explanation.contains("Shapes a piece of glass"));

    let probes: Vec<ResourceRequest> = read_json(&handoff.join(PROBES)).unwrap();
    assert_eq!(probes.len(), 5);
    for resource in probes {
        let expected = if resource.session.0 == "isocosm-family-checkpoint" {
            "resource names an unknown VTT session"
        } else {
            "resource was not disclosed by this session"
        };
        let (reply, result) = mpsc::channel();
        assert!(
            guest
                .commands
                .send(Command::ReadResource(resource, reply))
                .is_ok()
        );
        let mut answer = None;
        wait_for("the resource refusal", || {
            if let Some(views) = guest.tick().projections {
                seen = views;
            }
            answer = result.try_recv().ok();
            answer.is_some()
        });
        let refusal = answer
            .unwrap()
            .expect_err("ordinary grant opened an undisclosed resource");
        assert!(
            refusal.contains(expected),
            "wrong refusal for an undisclosed resource: {refusal}"
        );
    }

    guest.invoke(request(&seen, PICK));
    wait_for("the host to accept the Covenants draft choice", || {
        guest
            .tick()
            .status
            .is_some_and(|status| status == "Action accepted")
    });
    assert!(guest.replica().is_none());
    eprintln!("CP6: base-only seat rejoined, five undisclosed resources refused, spell accepted");
    guest.close();
}

#[test]
fn portable_cards_refuse_substituted_session_content_and_length() {
    let (table, player) = crate::campaign_store::bench_family_table_with_edition(
        PackSet::bundled("ars5").unwrap(),
        None,
    );
    let mut endpoint = table
        .test_player_endpoint(ParticipantHandle(player))
        .unwrap();
    let original = snapshot(&mut endpoint, SHEETS);
    for substitute in ["session", "content", "length"] {
        let mut snapshot = original.clone();
        if substitute == "length" {
            for offer in snapshot.presentation.offers.values_mut().flatten() {
                offer.byte_size += 1;
            }
        }
        let result = projection_view(
            &mut |request| {
                let mut response = endpoint.resource(request)?;
                match substitute {
                    "session" => response.session = ProjectionSession(AUTHORING.into()),
                    "content" => response.bytes[0] ^= 1,
                    _ => (),
                }
                Ok(response)
            },
            "Character sheets",
            SHEETS,
            &snapshot,
        );
        assert!(
            result
                .unwrap_err()
                .contains("advertised session, address or size"),
            "accepted {substitute}"
        );
    }
}
