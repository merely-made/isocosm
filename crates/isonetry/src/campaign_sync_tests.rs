use std::sync::Arc;
use std::time::Duration;

use gemot::moot::{MootAccessLevel, MootGroupStore, MootMember, MootMembershipAction};
use isocosm_campaign::{CampaignProposal, CampaignProposalMode};
use mooting::{ElectorateSnapshot, RecognitionContext, RecognitionPolicy};
use muniment::MemoryBackend;
use murm_sync::sync_overlay_topic;
use transport::{IrohTransport, Transport};

use super::*;
use crate::campaign_space::{CampaignGovernanceBinding, CampaignSpaceView};

const CAMPAIGN: [u8; 32] = [0xc1; 32];
const BRANCH: [u8; 32] = [0xb1; 32];

async fn signed_group(
    id: [u8; 32],
    members: &[([u8; 32], MootAccessLevel)],
) -> MootGroupStore<MemoryBackend> {
    let seed = [90; 32];
    let founder = Ed25519Keypair::from_seed(seed).public_key().to_bytes();
    let mut initial_members = vec![MootMember {
        member: founder,
        access: MootAccessLevel::Manage,
    }];
    initial_members.extend(members.iter().map(|(member, access)| MootMember {
        member: *member,
        access: *access,
    }));
    let group = MootGroupStore::in_memory(id);
    group
        .author_seed(seed, MootMembershipAction::Create { initial_members })
        .await
        .unwrap();
    group
}

async fn authors(keys: &[&Ed25519Keypair]) -> CampaignAuthorAdmission<MemoryBackend> {
    let members: Vec<_> = keys
        .iter()
        .map(|key| (key.public_key().to_bytes(), MootAccessLevel::Write))
        .collect();
    let mut authors = CampaignAuthorAdmission::new(CAMPAIGN);
    authors
        .bind(
            CampaignAuthorScope::Campaign,
            signed_group([91; 32], &members).await,
        )
        .unwrap();
    authors
}

fn proposal(id: &str) -> CampaignCollaborationEvent {
    CampaignCollaborationEvent::Proposed {
        proposal: CampaignProposal {
            id: id.into(),
            title: format!("Proposal {id}"),
            mode: CampaignProposalMode::Create {
                campaign_id: "river-oath".into(),
            },
            content_hash: [7; 32],
        },
        at_ms: 1,
    }
}

async fn overlay(seed: u8) -> IrohOverlay {
    let carrier = IrohTransport::builder_from_seed_ref(&[seed; 32])
        .bind()
        .await
        .unwrap();
    IrohOverlay::builder()
        .gossip()
        .mount(Arc::new(carrier))
        .await
        .unwrap()
}

async fn transports() -> (IrohOverlay, IrohOverlay) {
    let alice = overlay(61).await;
    let bob = overlay(62).await;
    let alice_id = alice.local_peer_id();
    let bob_id = bob.local_peer_id();
    let overlay = sync_overlay_topic(CAMPAIGN);
    alice
        .add_peer(bob.endpoint_addr().await.unwrap())
        .await
        .unwrap();
    alice.set_topics(bob_id, &[overlay]).await.unwrap();
    bob.add_peer(alice.endpoint_addr().await.unwrap())
        .await
        .unwrap();
    bob.set_topics(alice_id, &[overlay]).await.unwrap();
    (alice, bob)
}

async fn wait_for_count(session: &CampaignSyncSession<MemoryBackend>, count: usize) {
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if session.space.materialize().await.unwrap().proposals.len() == count {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("campaign peers converge");
}

async fn converged_view(
    alice: &CampaignSyncSession<MemoryBackend>,
    bob: &CampaignSyncSession<MemoryBackend>,
    expected: usize,
) -> CampaignSpaceView {
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if alice.space.operations().await.unwrap().len() == expected
                && bob.space.operations().await.unwrap().len() == expected
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("both peers see the same signed operations");
    let view = alice.space.materialize().await.unwrap();
    assert_eq!(view, bob.space.materialize().await.unwrap());
    view
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn personae_authors_converge_live_and_after_offline_catch_up() {
    let (alice_transport, bob_transport) = transports().await;
    let alice_key = Ed25519Keypair::from_seed([71; 32]);
    let bob_key = Ed25519Keypair::from_seed([72; 32]);
    let authors = authors(&[&alice_key, &bob_key]).await;
    let alice = CampaignSyncSession::join(
        &alice_transport,
        CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH),
        authors.clone(),
    )
    .await
    .unwrap();
    alice
        .author(&alice_key, &proposal("offline"), vec![])
        .await
        .unwrap();

    let bob = CampaignSyncSession::join(
        &bob_transport,
        CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH),
        authors,
    )
    .await
    .unwrap();
    wait_for_count(&bob, 1).await;

    bob.author(&bob_key, &proposal("live"), vec![])
        .await
        .unwrap();
    wait_for_count(&alice, 2).await;
    wait_for_count(&bob, 2).await;
    assert_eq!(
        alice.space.materialize().await.unwrap(),
        bob.space.materialize().await.unwrap()
    );
    assert!(alice.sync_status().ops_received >= 1);
    assert!(bob.sync_status().ops_received >= 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn exact_group_write_access_is_enforced_both_locally_and_over_the_joined_lane() {
    use personae::{IdentityProvider, InMemoryProvider};

    let manager = Arc::new(InMemoryProvider::from_seed([90; 32]));
    let writer = Arc::new(InMemoryProvider::from_seed([93; 32]));
    let reader = Arc::new(InMemoryProvider::from_seed([94; 32]));
    let pull = Arc::new(InMemoryProvider::from_seed([95; 32]));
    let writer_root = writer.master_public_key().to_bytes();
    let reader_root = reader.master_public_key().to_bytes();
    let pull_root = pull.master_public_key().to_bytes();
    let (alice_transport, bob_transport) = transports().await;
    let space = || CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
    let mut broad = CampaignAuthorAdmission::new(CAMPAIGN);
    broad
        .bind(
            CampaignAuthorScope::Campaign,
            signed_group(
                [96; 32],
                &[
                    (writer_root, MootAccessLevel::Write),
                    (reader_root, MootAccessLevel::Write),
                    (pull_root, MootAccessLevel::Write),
                ],
            )
            .await,
        )
        .unwrap();
    let mut restricted = broad.clone();
    restricted
        .bind(
            CampaignAuthorScope::Channel {
                branch: BRANCH,
                channel: CampaignAuthorChannel::Facts,
            },
            signed_group(
                [97; 32],
                &[
                    (writer_root, MootAccessLevel::Write),
                    (reader_root, MootAccessLevel::Read),
                    (pull_root, MootAccessLevel::Pull),
                ],
            )
            .await,
        )
        .unwrap();
    let alice = CampaignSyncSession::join(&alice_transport, space(), restricted)
        .await
        .unwrap();
    let bob = CampaignSyncSession::join(&bob_transport, space(), broad)
        .await
        .unwrap();
    let fact = CampaignCollaborationEvent::FactAuthored {
        fact: isocosm_campaign::WorldFact {
            id: "f".into(),
            kind: "history".into(),
            text: "The gate opened".into(),
            tags: Vec::new(),
        },
        at_ms: 1,
    };
    assert!(
        alice
            .author_as(reader.clone(), &fact, Vec::new())
            .await
            .is_err()
    );
    assert!(alice.author_as(pull, &fact, Vec::new()).await.is_err());
    assert!(alice.space.operations().await.unwrap().is_empty());

    // This peer has a real link and a valid attested signer, but its
    // configuration disagrees with the destination's narrower group.
    bob.author_as(reader, &fact, Vec::new()).await.unwrap();
    let accepted = bob.author_as(writer, &fact, Vec::new()).await.unwrap();
    let admin = alice.author_as(manager, &fact, Vec::new()).await.unwrap();
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let seen = alice.space.operations().await.unwrap();
            if alice.rejected_authors() > 0
                && seen.iter().any(|operation| operation.hash == accepted.hash)
            {
                assert_eq!(seen.len(), 2);
                assert!(seen.iter().any(|operation| operation.hash == admin.hash));
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        crate::campaign_space::stable_author(&accepted).unwrap(),
        writer_root
    );
    assert_ne!(*accepted.header.verifying_key.as_bytes(), writer_root);
}

fn receipt_documents(seed: u8, carrier: [u8; 32]) -> transport::directory::Offered {
    use insigne::document::{Role, device::DeviceDocument, persona::PersonaDocument};
    use std::convert::Infallible;
    use transport::directory::{Offered, Presented};
    let root = Ed25519Keypair::from_seed([seed; 32]);
    let device = Ed25519Keypair::from_seed([seed + 20; 32]);
    let created = "2026-12-13T00:00:00Z";
    let tag = "aaaaaaaaaaaaaaaa";
    let listing = PersonaDocument::new(root.public_key().to_bytes())
        .with_device(tag, device.public_key().to_bytes())
        .unwrap();
    let persona = serde_json::Value::Object(
        listing
            .sign(created, |hash| {
                Ok::<_, Infallible>(root.sign(hash).to_bytes())
            })
            .unwrap(),
    )
    .to_string();
    let device = DeviceDocument::new(&listing, tag)
        .unwrap()
        .with_key(Role::Carrier, "campaign-receipt", carrier)
        .unwrap();
    let key = Ed25519Keypair::from_seed([seed + 20; 32]);
    let device = serde_json::Value::Object(
        device
            .sign(created, |hash| {
                Ok::<_, Infallible>(key.sign(hash).to_bytes())
            })
            .unwrap(),
    )
    .to_string();
    Offered::Documents(Presented { persona, device })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scoped_document_door_denies_pull_and_closes_existing_session_on_removal() {
    use personae::{IdentityProvider, InMemoryProvider};

    let editor = Arc::new(InMemoryProvider::from_seed([90; 32]));
    let reader = Arc::new(InMemoryProvider::from_seed([103; 32]));
    let pull = Arc::new(InMemoryProvider::from_seed([104; 32]));
    let reader_root = reader.master_public_key().to_bytes();
    let scope = CampaignAuthorScope::Channel {
        branch: BRANCH,
        channel: CampaignAuthorChannel::Facts,
    };
    let group_id = [105; 32];
    let group = signed_group(
        group_id,
        &[
            (reader_root, MootAccessLevel::Read),
            (pull.master_public_key().to_bytes(), MootAccessLevel::Pull),
        ],
    )
    .await;
    let mut bound = CampaignAuthorAdmission::new(CAMPAIGN);
    let broad = signed_group([106; 32], &[(reader_root, MootAccessLevel::Write)]).await;
    bound.bind(CampaignAuthorScope::Campaign, broad).unwrap();
    bound.bind(scope, group.clone()).unwrap();
    // Deliver the membership change to the serving peer first. A reader
    // must lose remote access even while its local documents are still old.
    let reader_group = MootGroupStore::in_memory(group_id);
    let manager_group = MootGroupStore::in_memory(group_id);
    for operation in group.operations().await.unwrap() {
        reader_group.accept(&operation).await.unwrap();
        manager_group.accept(&operation).await.unwrap();
    }
    let mut reader_bound = CampaignAuthorAdmission::new(CAMPAIGN);
    reader_bound.bind(scope, reader_group.clone()).unwrap();
    let (a, b) = transports().await;
    let c = overlay(63).await;
    let space = || CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
    let a_docs = receipt_documents(90, a.local_peer_id().to_bytes());
    let b_docs = receipt_documents(103, b.local_peer_id().to_bytes());
    let c_docs = receipt_documents(104, c.local_peer_id().to_bytes());
    let author =
        CampaignSyncSession::join_scoped(&a, space(), bound.clone(), scope, move || a_docs.clone())
            .await
            .unwrap();
    let subscriber =
        CampaignSyncSession::join_scoped(&b, space(), reader_bound, scope, move || b_docs.clone())
            .await
            .unwrap();
    let pull_only =
        CampaignSyncSession::join_scoped(&c, space(), bound.clone(), scope, move || c_docs.clone())
            .await
            .unwrap();
    let broad_docs = receipt_documents(90, a.local_peer_id().to_bytes());
    let broad = CampaignSyncSession::join_scoped(
        &a,
        space(),
        bound,
        CampaignAuthorScope::Campaign,
        move || broad_docs.clone(),
    )
    .await
    .unwrap();
    assert_ne!(author.topic(), broad.topic());
    let topic = sync_overlay_topic(author.topic());
    a.add_topics(b.local_peer_id(), &[topic]).await.unwrap();
    b.add_topics(a.local_peer_id(), &[topic]).await.unwrap();
    a.add_peer(c.endpoint_addr().await.unwrap()).await.unwrap();
    c.add_peer(a.endpoint_addr().await.unwrap()).await.unwrap();
    a.add_topics(c.local_peer_id(), &[topic]).await.unwrap();
    c.add_topics(a.local_peer_id(), &[topic]).await.unwrap();

    let fact = |text: &str| CampaignCollaborationEvent::FactAuthored {
        fact: isocosm_campaign::WorldFact {
            id: text.into(),
            kind: "history".into(),
            text: text.into(),
            tags: Vec::new(),
        },
        at_ms: 1,
    };
    assert!(
        broad
            .author_as(editor.clone(), &fact("stray"), Vec::new())
            .await
            .is_err()
    );
    assert!(
        author
            .author_as(editor.clone(), &proposal("wrong lane"), Vec::new())
            .await
            .is_err()
    );
    assert!(
        subscriber
            .author_as(reader.clone(), &fact("forged"), Vec::new())
            .await
            .is_err()
    );
    author
        .author_as(editor.clone(), &fact("first"), Vec::new())
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if subscriber.space.operations().await.unwrap().len() == 1
                && author.sync_status().sync_rounds > 0
                && (author.sync_status().refused_at_door > 0
                    || pull_only.sync_status().refused_at_door > 0)
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap();
    assert!(pull_only.space.operations().await.unwrap().is_empty());
    assert!(broad.space.operations().await.unwrap().is_empty());
    assert_eq!(subscriber.drafts_as(&*reader).await.unwrap().len(), 1);
    assert!(pull_only.drafts_as(&*pull).await.is_err());
    let removal = manager_group
        .author_seed(
            [90; 32],
            MootMembershipAction::Remove {
                member: reader_root,
            },
        )
        .await
        .unwrap();
    let closed_before = author.sync_status().closed_by_rejudge;
    author
        .import_author_membership(&manager_group.drop_records().await.unwrap())
        .await
        .unwrap();
    assert!(author.sync_status().closed_by_rejudge > closed_before);
    author
        .author_as(editor, &fact("after revocation"), Vec::new())
        .await
        .unwrap();
    assert_eq!(subscriber.space.operations().await.unwrap().len(), 1);
    assert_eq!(subscriber.drafts_as(&*reader).await.unwrap().len(), 1);
    reader_group.accept(&removal).await.unwrap();
    assert!(subscriber.drafts_as(&*reader).await.is_err());
    assert!(pull_only.space.operations().await.unwrap().is_empty());
}

#[path = "campaign_revocation_tests.rs"]
mod revocation;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_proposals_converge_without_recognizing_ineligible_endorsements() {
    let (alice_transport, bob_transport) = transports().await;
    let new_space = || CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
    let alice_key = Ed25519Keypair::from_seed([81; 32]);
    let bob_key = Ed25519Keypair::from_seed([82; 32]);
    let authors = authors(&[&alice_key, &bob_key]).await;
    let alice = CampaignSyncSession::join(&alice_transport, new_space(), authors.clone())
        .await
        .unwrap();
    let bob = CampaignSyncSession::join(&bob_transport, new_space(), authors)
        .await
        .unwrap();
    let alice_id = alice_key.public_key().to_bytes();
    let bob_id = bob_key.public_key().to_bytes();
    let outsider = Ed25519Keypair::from_seed([83; 32]);
    let outsider_id = outsider.public_key().to_bytes();
    let governance = CampaignGovernanceBinding {
        moot_id: [84; 32],
        campaign_policy: RecognitionPolicy::Threshold { required: 2 },
    };
    let context = RecognitionContext::new(
        governance.campaign_policy.clone(),
        ElectorateSnapshot::new(governance.moot_id, [1; 32], [alice_id, bob_id]),
    );
    let context_hash = context.fingerprint().unwrap();
    let alice_proposal = proposal("alice-alternative");
    let bob_proposal = proposal("bob-alternative");
    let common_base = vec![[3; 32]];
    let (first, second) = tokio::join!(
        alice.author(&alice_key, &alice_proposal, common_base.clone()),
        bob.author(&bob_key, &bob_proposal, common_base.clone()),
    );
    let subject = *first.unwrap().hash.as_bytes();
    let competitor = *second.unwrap().hash.as_bytes();
    wait_for_count(&alice, 2).await;
    wait_for_count(&bob, 2).await;

    let endorsement = CampaignCollaborationEvent::Endorsed { subject, at_ms: 2 };
    let head = [85; 32];
    let claim = CampaignCollaborationEvent::RecognitionClaimed {
        proposal: subject,
        resulting_head: head,
        context_hash,
        at_ms: 3,
    };
    alice
        .author(&alice_key, &endorsement, vec![subject])
        .await
        .unwrap();
    alice
        .author(&alice_key, &claim, vec![subject])
        .await
        .unwrap();
    bob.author(&outsider, &endorsement, vec![subject])
        .await
        .unwrap();

    let pending = converged_view(&alice, &bob, 5).await;
    assert_eq!(pending.proposals[&subject].parents, common_base);
    assert_eq!(pending.proposals[&competitor].parents, common_base);
    let status = pending
        .recognition_status(subject, &governance, &context)
        .unwrap()
        .unwrap();
    assert!(!status.decision.accepted);
    assert!(
        status
            .decision
            .ineligible_endorsements
            .contains(&outsider_id)
    );
    assert!(status.applicable_heads.is_empty());

    bob.author(&bob_key, &endorsement, vec![subject])
        .await
        .unwrap();
    let accepted = converged_view(&alice, &bob, 6).await;
    let status = accepted
        .recognition_status(subject, &governance, &context)
        .unwrap()
        .unwrap();
    assert!(status.decision.accepted);
    assert_eq!(status.applicable_heads, [head].into());
    assert!(accepted.proposals.contains_key(&competitor));
}

#[path = "campaign_publication_tests.rs"]
mod publication_tests;
