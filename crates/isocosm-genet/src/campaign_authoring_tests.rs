use super::*;
use crate::family_guest::FamilyGuest;
use gemot::moot::{MootAccessLevel, MootMember, MootMembershipAction};
use personae::{IdentityProvider, InMemoryProvider};
use std::{
    thread,
    time::{Duration, Instant},
};

#[test]
fn configured_table_and_guest_exchange_drafts_on_the_existing_carrier() {
    let stamp = crate::family_table::invite::now_ms();
    let root = std::env::temp_dir().join(format!(
        "isocosm-author-scope-{}-{stamp}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("cut-journal")).unwrap();
    let handoff = root.join("handoff");
    let output = root.join("read.json");
    let owner = Arc::new(InMemoryProvider::from_seed([88; 32]));
    let reader = Arc::new(InMemoryProvider::from_seed([89; 32]));
    let owner_root = owner.master_public_key().to_bytes();
    let reader_root = reader.master_public_key().to_bytes();
    let writer_root = InMemoryProvider::from_seed([92; 32])
        .master_public_key()
        .to_bytes();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let group_id = [0xa3; 32];
    let group_hash = "a3".repeat(32);
    let config = |kind: &str| {
        let group =
            MootGroupFileStore::open(root.join(format!("{kind}-group.redb")), group_id).unwrap();
        runtime
            .block_on(group.author_seed(
                [88; 32],
                MootMembershipAction::Create {
                    initial_members: vec![
                        MootMember {
                            member: owner_root,
                            access: MootAccessLevel::Manage,
                        },
                        MootMember {
                            member: reader_root,
                            access: MootAccessLevel::Read,
                        },
                        MootMember {
                            member: writer_root,
                            access: MootAccessLevel::Write,
                        },
                    ],
                },
            ))
            .unwrap();
        drop(group);
        let path = root.join(format!("{kind}.toml"));
        let campaign = "a1".repeat(32);
        let branch = "a2".repeat(32);
        let recovery = if kind == "host" {
            "recovery = \"cut-journal\""
        } else {
            ""
        };
        std::fs::write(
            &path,
            format!(
                r#"campaign = "{campaign}"
branch = "{branch}"
scope = "facts"
log = "{kind}-drafts.redb"
{recovery}
[[group]]
scope = "facts"
id = "{group_hash}"
store = "{kind}-group.redb"
updates = "membership-update.json"
"#
            ),
        )
        .unwrap();
        path
    };
    let edit = root.join("edit.json");
    let text = "The second bridge opened";
    let event = CampaignCollaborationEvent::FactAuthored {
        fact: isocosm_campaign::WorldFact {
            id: "bridge".into(),
            kind: "history".into(),
            text: text.into(),
            tags: Vec::new(),
        },
        at_ms: stamp,
    };
    std::fs::write(&edit, serde_json::to_vec(&event).unwrap()).unwrap();
    let cut = root.join("cut.toml");
    let writer_hex = chirograph::ContentHash(writer_root).to_string();
    std::fs::write(
        &cut,
        format!("member = \"{writer_hex}\"\nloss = \"remove\"\nrequest = \"cut-request.json\"\n"),
    )
    .unwrap();
    let host_options =
        AuthoringOptions::read(&config("host"), Some(&edit), None, Some(&cut)).unwrap();
    let guest_options =
        AuthoringOptions::read(&config("reader"), None, Some(output.clone()), None).unwrap();
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    let mut table = crate::campaign_store::bench_family_table();
    let initial = table.sequence();
    let mut host = table
        .host_peers_with_authoring(
            owner.clone(),
            handoff.clone(),
            None,
            wake.clone(),
            Some(host_options),
        )
        .unwrap();
    assert_eq!(
        table.sequence(),
        initial,
        "a scoped draft does not sequence live play"
    );
    let (mut guest, _) = FamilyGuest::start_with_authoring(
        reader,
        handoff,
        false,
        None,
        wake.clone(),
        Some(guest_options),
    )
    .unwrap();
    let mut pumps = Vec::new();
    let mut staged = false;
    let mut published_view = Vec::new();
    let mut private_pane = None;
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        assert!(
            Instant::now() < end,
            "the configured reader did not receive the signed draft"
        );
        let (arrivals, notes) = host.tick(&mut table, wake.clone());
        staged |= notes
            .iter()
            .any(|note| note.contains("Membership has not changed"));
        pumps.extend(arrivals);
        pumps.retain(|pump| table.pump_admitted_requests(pump, 8).is_ok());
        if let Some(update) = host.take_drafts() { private_pane = update; }
        if let Some(projections) = guest.tick().projections { published_view = projections; }
        if let Ok(records) = read_json::<Vec<serde_json::Value>>(&output) {
            if let [record] = records.as_slice() {
                assert_eq!(record["author"], serde_json::json!(owner_root));
                assert_eq!(record["event"], serde_json::to_value(&event).unwrap());
                if private_pane.is_some() && !published_view.is_empty() { break; }
            }
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(staged);
    let private_pane = private_pane.unwrap();
    assert!(private_pane.publish_revision.is_none());
    assert!(published_view.iter().flat_map(|page| &page.cards)
        .flat_map(|card| &card.values).all(|value| value.value != text));
    let unapproved = DraftPublish {
        revision: table.revision().unwrap(),
        facts: [private_pane.facts[0].id].into(),
        choices: Vec::new(),
    };
    let before = table.sequence();
    assert!(host.publish_drafts(&table, unapproved).is_err());
    assert_eq!(table.sequence(), before);
    assert_eq!(
        table.invitation_count(),
        1,
        "authoring did not issue another play seat"
    );
    assert!(
        guest.sequence().is_none(),
        "reading drafts did not grant full replication"
    );

    // Copy an actual Gemot-authorized membership update, not an unsigned
    // app-side drop list. Both running windows observe it in their stores.
    config("admin");
    let admin = MootGroupFileStore::open(root.join("admin-group.redb"), group_id).unwrap();
    let records = runtime.block_on(async {
        let request: gemot::moot::group::wire::MembershipCommitmentRequest =
            read_json(&root.join("cut-request.json")).unwrap();
        assert_eq!(
            admin.snapshot().await.unwrap().auth_heads,
            request.auth_heads
        );
        assert_eq!(
            request.action,
            MootMembershipAction::Remove {
                member: writer_root
            }
        );
        admin.approve_commitment(&*owner, &request).await.unwrap();
        admin
            .author_seed(
                [88; 32],
                MootMembershipAction::Remove {
                    member: reader_root,
                },
            )
            .await
            .unwrap();
        admin.drop_records().await.unwrap()
    });
    crate::family_table::host_net::write_json(&root.join("membership-update.json"), &records)
        .unwrap();
    drop(admin);
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        assert!(
            Instant::now() < end,
            "the configured export kept admitting a removed reader"
        );
        let (arrivals, _) = host.tick(&mut table, wake.clone());
        pumps.extend(arrivals);
        pumps.retain(|pump| table.pump_admitted_requests(pump, 8).is_ok());
        let turn = guest.tick();
        if turn
            .status
            .is_some_and(|note| note.contains("cannot read this authoring scope"))
        {
            assert_eq!(guest.take_drafts(), Some(None), "membership loss removes the local Drafts pane");
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(
        table.invitation_count(),
        1,
        "Gemot loss did not modify the separate play seat"
    );
    guest.close();
    host.close();
    std::fs::remove_dir_all(root).unwrap();
}
