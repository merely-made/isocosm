use super::*;
use isonetry::family_network::reach::Reach;
use crate::{family_guest::FamilyGuest, family_table::FamilyTable};
use isocosm_views::{DraftPane, DraftPublish, VttProjectionView};
use personae::{IdentityProvider, InMemoryProvider};
use std::{collections::BTreeSet, thread};

#[test]
fn reviewed_publication_reaches_an_ordinary_seat_and_retraction_survives_rejoin() {
    let at_ms = now_ms();
    let root = std::env::temp_dir().join(format!(
        "isocosm-publication-{}-{at_ms}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let group_id = [0xb3; 32];
    let owner = Arc::new(InMemoryProvider::from_seed([188; 32]));
    let seat = Arc::new(InMemoryProvider::from_seed([189; 32]));
    let group = MootGroupFileStore::open(root.join("authors.redb"), group_id).unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime
        .block_on(group.author_seed(
            [188; 32],
            MootMembershipAction::Create {
                initial_members: vec![gemot::moot::MootMember {
                    member: owner.master_public_key().to_bytes(),
                    access: MootAccessLevel::Manage,
                }],
            },
        ))
        .unwrap();
    drop(group);
    let config = root.join("scope.toml");
    std::fs::write(
        &config,
        format!(
            r#"campaign = "{}"
branch = "{}"
scope = "campaign"
log = "drafts.redb"
[[group]]
scope = "campaign"
id = "{}"
store = "authors.redb"
"#,
            "b1".repeat(32),
            "b2".repeat(32),
            "b3".repeat(32)
        ),
    )
    .unwrap();
    let text = "The bridge inspector marked the west span";
    let write = root.join("edit.json");
    write_json(
        &write,
        &CampaignCollaborationEvent::FactAuthored {
            fact: isocosm_campaign::WorldFact {
                id: "bridge-inspection".into(),
                kind: "campaign".into(),
                text: text.into(),
                tags: Vec::new(),
            },
            at_ms,
        },
    )
    .unwrap();
    let rule = root.join("rule.toml");
    std::fs::write(&rule, format!("mode = \"founding\"\nmoot = \"{}\"\n[campaign_policy]\ntype = \"threshold\"\nrequired = 2\n",
        "b3".repeat(32))).unwrap();
    let mut options = AuthoringOptions::read(&config, Some(&write), None, None).unwrap();
    options.review_rule(&rule).unwrap();
    let handoff = root.join("handoff");
    let ledger = root.join("table.family");
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    let (mut table, _) = crate::campaign_store::bench_family_table_at(
        isocosm_native::founding::default_edition(),
        None,
        Some(&ledger),
    );
    let mut host = table
        .host_peers_with_authoring(
            owner.clone(),
            handoff.clone(),
            None,
            Reach::ThisNetwork,
            wake.clone(),
            Some(options),
        )
        .unwrap();
    let mut denied_guest = AuthoringOptions::read(&config, None, None, None).unwrap();
    denied_guest.review_rule(&rule).unwrap();
    assert!(FamilyGuest::start_with_authoring(
        seat.clone(),
        root.join("not-a-host"),
        Reach::ThisNetwork,
        false,
        None,
        wake.clone(),
        Some(denied_guest),
    )
    .is_err());
    let (mut guest, _) =
        FamilyGuest::start(seat.clone(), handoff.clone(), Reach::ThisNetwork, false, wake.clone()).unwrap();
    let mut pumps = Vec::new();
    let missing_recognition = std::cell::Cell::new(false);
    let mut pane: Option<DraftPane> = None;
    let mut views = Vec::new();
    let label = |views: &[VttProjectionView]| {
        views
            .iter()
            .flat_map(|page| &page.cards)
            .any(|card| card.values.iter().any(|value| value.value == text))
    };
    let mut tick = |table: &mut FamilyTable,
                    host: &mut crate::family_table::host_net::HostNet,
                    guest: &mut FamilyGuest,
                    views: &mut Vec<VttProjectionView>| {
        let (arrivals, notes) = host.tick(table, wake.clone());
        if notes
            .iter()
            .any(|note| note.contains("Could not check recognized retractions"))
        {
            missing_recognition.set(true);
        }
        assert!(
            !notes
                .iter()
                .any(|note| note.contains("failed") || note.contains("refused")),
            "{notes:?}"
        );
        pumps.extend(arrivals);
        pumps.retain(|pump| table.pump_admitted_requests(pump, 8).is_ok());
        if let Some(next) = guest.tick().projections {
            *views = next;
        }
        thread::sleep(Duration::from_millis(25));
    };
    let deadline = Instant::now() + Duration::from_secs(30);
    let (id, revision) = loop {
        assert!(
            Instant::now() < deadline,
            "the admitted seat and editor did not settle"
        );
        tick(&mut table, &mut host, &mut guest, &mut views);
        if let Some(next) = host.take_drafts() {
            pane = next;
        }
        if let Some(pane) = pane.as_ref().filter(|_| !views.is_empty()) {
            if let (Some(revision), Some(fact)) = (pane.publish_revision, pane.facts.first()) {
                if revision != table.revision().unwrap() {
                    continue;
                }
                assert!(
                    !label(&views),
                    "a draft appeared in the ordinary Table projection"
                );
                break (fact.id, revision);
            }
        }
    };
    let request = |revision| DraftPublish {
        revision,
        facts: BTreeSet::from([id]),
        choices: Vec::new(),
    };
    let before = table.sequence();
    assert!(host.publish_drafts(&table, request(revision + 1)).is_err());
    assert_eq!(table.sequence(), before);
    host.publish_drafts(&table, request(revision)).unwrap();
    assert_eq!(table.sequence(), before + 1);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !label(&views) {
        assert!(
            Instant::now() < deadline,
            "the live ordinary seat did not see the published fact"
        );
        tick(&mut table, &mut host, &mut guest, &mut views);
    }
    assert!(guest.replica().is_none());
    guest.close();
    host.close();
    drop(table);

    let mut table = FamilyTable::open(None, None, Some(&ledger)).unwrap();
    assert!(
        label(&table.projections().unwrap()),
        "the accepted baseline did not survive reopening"
    );
    assert_eq!(table.invitation_count(), 1);
    let mut late_founding = AuthoringOptions::read(&config, None, None, None).unwrap();
    late_founding.review_rule(&rule).unwrap();
    let before = table.sequence();
    assert!(table
        .host_peers_with_authoring(
            owner.clone(),
            handoff.clone(),
            None,
            Reach::ThisNetwork,
            wake.clone(),
            Some(late_founding)
        )
        .is_err());
    assert_eq!(table.sequence(), before);
    write_json(
        &write,
        &CampaignCollaborationEvent::FactRetracted {
            fact: id,
            at_ms: at_ms + 1,
        },
    )
    .unwrap();
    let settings = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("{settings}\n[recognition]\nmoot_store = \"missing-moot.redb\"\nproposal_log = \"missing-proposals.redb\"\n")).unwrap();
    let options = AuthoringOptions::read(&config, Some(&write), None, None).unwrap();
    let mut host = table
        .host_peers_with_authoring(owner, handoff.clone(), None, Reach::ThisNetwork, wake.clone(), Some(options))
        .unwrap();
    let (mut guest, _) = FamilyGuest::start(seat, handoff, Reach::ThisNetwork, false, wake.clone()).unwrap();
    views.clear();
    let deadline = Instant::now() + Duration::from_secs(30);
    while views.is_empty() || label(&views) {
        assert!(
            Instant::now() < deadline,
            "the rejoining seat kept the withdrawn fact"
        );
        tick(&mut table, &mut host, &mut guest, &mut views);
    }
    assert!(
        !label(&table.projections().unwrap()),
        "the authoritative baseline still has the fact"
    );
    assert_eq!(table.invitation_count(), 1);
    assert!(guest.replica().is_none());
    assert!(
        missing_recognition.get(),
        "the optional voting-store error was not reported"
    );
    guest.close();
    host.close();
    drop(table);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn desktop_host_confirms_only_the_exact_recognized_moot_suggestion() {
    use gemot::moot::{MootEvent, MootMember};
    use isonetry::campaign_space::{CampaignGovernanceBinding, CAMPAIGN_RULE_SECTION};
    use mooting::RecognitionPolicy;
    use personae::Ed25519Keypair;

    let path = std::env::temp_dir().join(format!(
        "isocosm-moot-binding-{}-{}",
        std::process::id(),
        now_ms()
    ));
    std::fs::create_dir(&path).unwrap();
    let owner = Arc::new(InMemoryProvider::from_seed([191; 32]));
    let voter = Ed25519Keypair::from_seed([192; 32]);
    let (campaign, branch, authors, moot_id) = ([0xc1; 32], [0xc2; 32], [0xc3; 32], [0xc4; 32]);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let author_group = MootGroupFileStore::open(path.join("authors.redb"), authors).unwrap();
    let moot = MootStoreFile::at_path(path.join("moot.redb")).unwrap();
    let votes = CampaignSpace::new(
        RedbBackend::open(path.join("votes.redb")).unwrap(),
        campaign,
        branch,
    );
    let proposal = runtime.block_on(async {
        author_group
            .author_seed(
                [191; 32],
                MootMembershipAction::Create {
                    initial_members: vec![MootMember {
                        member: owner.master_public_key().to_bytes(),
                        access: MootAccessLevel::Manage,
                    }],
                },
            )
            .await
            .unwrap();
        moot.author_seed(
            voter.to_seed(),
            moot_id,
            &MootEvent::Joined {
                name: "Voter".into(),
                at_ms: 1,
            },
        )
        .await
        .unwrap();
        let roster = moot.roster(moot_id).await.unwrap();
        let admission = roster.recognition_context(moot_id, RecognitionPolicy::AnyEligible);
        let proposal = votes
            .author(
                &voter,
                &CampaignCollaborationEvent::GovernanceProposed {
                    binding: CampaignGovernanceBinding {
                        moot_id,
                        campaign_policy: RecognitionPolicy::Unanimous,
                    },
                    at_ms: 2,
                },
                Vec::new(),
            )
            .await
            .unwrap();
        let id = *proposal.hash.as_bytes();
        for event in [
            CampaignCollaborationEvent::Endorsed {
                subject: id,
                at_ms: 3,
            },
            CampaignCollaborationEvent::GovernanceClaimed {
                proposal: id,
                context_hash: admission.fingerprint().unwrap(),
                at_ms: 4,
            },
        ] {
            votes.author(&voter, &event, vec![id]).await.unwrap();
        }
        id
    });
    drop((author_group, moot, votes));
    let config = path.join("scope.toml");
    std::fs::write(
        &config,
        format!(
            r#"campaign = "{campaign}"
branch = "{branch}"
scope = "campaign"
log = "drafts.redb"
[recognition]
moot_store = "moot.redb"
proposal_log = "votes.redb"
[[group]]
scope = "campaign"
id = "{authors}"
store = "authors.redb"
"#,
            campaign = chirograph::ContentHash(campaign),
            branch = chirograph::ContentHash(branch),
            authors = chirograph::ContentHash(authors)
        ),
    )
    .unwrap();
    let handoff = path.join("handoff");
    let ledger = path.join("table.family");
    let (table, _) = crate::campaign_store::bench_family_table_at(
        isocosm_native::founding::default_edition(),
        None,
        Some(&ledger),
    );
    drop(table);
    let mut table = FamilyTable::open(None, None, Some(&ledger)).unwrap();
    let revision = table.revision().unwrap();
    let before = table.sequence();
    let review = path.join("binding.toml");
    let options = |policy| {
        std::fs::write(
            &review,
            format!(
                r#"mode = "binding"
moot = "{moot}"
proposal = "{proposal}"
revision = {revision}
[admission_policy]
type = "any_eligible"
[campaign_policy]
type = "{policy}"
"#,
                moot = chirograph::ContentHash(moot_id),
                proposal = chirograph::ContentHash(proposal)
            ),
        )
        .unwrap();
        let mut options = AuthoringOptions::read(&config, None, None, None).unwrap();
        options.review_rule(&review).unwrap();
        options
    };
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    assert!(table
        .host_peers_with_authoring(
            owner.clone(),
            handoff.clone(),
            None,
            Reach::ThisNetwork,
            wake.clone(),
            Some(options("any_eligible")),
        )
        .is_err());
    assert_eq!(table.sequence(), before);
    let host = table
        .host_peers_with_authoring(owner, handoff, None, Reach::ThisNetwork, wake, Some(options("unanimous")))
        .unwrap();
    assert_eq!(table.sequence(), before + 1);
    let save = table.world_save().unwrap();
    let rule: serde_json::Value =
        serde_json::from_slice(&save.sections[CAMPAIGN_RULE_SECTION]).unwrap();
    assert_eq!(rule["binding"]["campaign_policy"]["type"], "unanimous");
    host.close();
    drop(table);
    std::fs::remove_dir_all(path).unwrap();
}
