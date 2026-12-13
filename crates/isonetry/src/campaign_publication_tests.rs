use super::*;
use crate::campaign_space::{
    accepted_drafts, CampaignDraftChange, CampaignDraftResolution, CampaignFactCheckpoint,
    CampaignPublishRequest,
};
use crate::family::{FamilyHost, FamilyReplica, SessionId};
use cosmograph::{Execution, Founding, Session};
use cosmograph_host::world::World;
use personae::{IdentityProvider, InMemoryProvider};

fn table() -> FamilyHost {
    let genesis = Founding {
        sites: 2,
        population: 4,
        ecology: false,
        ..Default::default()
    }
    .generate()
    .unwrap();
    let world = World::new(Session::new(genesis, Execution::Individuals).unwrap());
    FamilyHost::new(SessionId([42; 16]), world).unwrap()
}

async fn lane(
    a: &IrohOverlay,
    group: MootGroupStore<MemoryBackend>,
    scope: CampaignAuthorScope,
) -> CampaignSyncSession<MemoryBackend> {
    let mut bound = CampaignAuthorAdmission::new(CAMPAIGN);
    bound.bind(scope, group).unwrap();
    let docs = receipt_documents(90, a.local_peer_id().to_bytes());
    let space = CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
    CampaignSyncSession::join_scoped(a, space, bound, scope, move || docs.clone())
        .await
        .unwrap()
}

async fn fact(lane: &CampaignSyncSession<MemoryBackend>, text: &str) -> [u8; 32] {
    let event = CampaignCollaborationEvent::FactAuthored {
        fact: isocosm_campaign::WorldFact {
            id: text.into(),
            kind: "history".into(),
            text: text.into(),
            tags: Vec::new(),
        },
        at_ms: 1,
    };
    *lane
        .author_as(
            Arc::new(InMemoryProvider::from_seed([90; 32])),
            &event,
            Vec::new(),
        )
        .await
        .unwrap()
        .hash
        .as_bytes()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_reviewed_content_reaches_existing_and_late_replicas() {
    let mut host = table();
    let original = host.world().save().unwrap().native;
    let mut peer =
        FamilyReplica::install(host.checkpoint().unwrap(), &[], Execution::Individuals).unwrap();
    let a = overlay(52).await;
    let manager = Arc::new(InMemoryProvider::from_seed([90; 32]));
    let writer = InMemoryProvider::from_seed([107; 32]);
    let reader = InMemoryProvider::from_seed([108; 32]);
    let pull = InMemoryProvider::from_seed([109; 32]);
    let group = signed_group(
        [110; 32],
        &[
            (
                writer.master_public_key().to_bytes(),
                MootAccessLevel::Write,
            ),
            (reader.master_public_key().to_bytes(), MootAccessLevel::Read),
            (pull.master_public_key().to_bytes(), MootAccessLevel::Pull),
        ],
    )
    .await;
    let log = lane(&a, group.clone(), CampaignAuthorScope::Campaign).await;
    let first = fact(&log, "withdrawn account").await;
    let second = fact(&log, "retained account").await;
    let third = fact(&log, "unselected account").await;
    let edit = |order| CampaignDraftChange::DialogueOrder {
        dialogue: "intro".into(),
        option: "prompt".into(),
        order,
    };
    let draft = |order| CampaignCollaborationEvent::DraftProposed {
        change: edit(order),
        at_ms: 2,
    };
    let winner = *log
        .author_as(manager.clone(), &draft(11), Vec::new())
        .await
        .unwrap()
        .hash
        .as_bytes();
    let view = log.publication_cut(&writer, &host).await.unwrap();
    assert!(view.can_publish);
    assert_eq!(view.facts.len(), 3);
    assert!(view.published.is_empty());
    assert!(
        !log.publication_cut(&reader, &host)
            .await
            .unwrap()
            .can_publish
    );
    assert!(log.publication_cut(&pull, &host).await.is_err());
    let mut request = CampaignPublishRequest {
        revision: view.world_revision,
        facts: [first, second].into(),
        choices: vec![CampaignDraftResolution {
            target: edit(11).target(),
            reviewed: [winner].into(),
            chosen: winner,
        }],
    };
    let seq = host.sequence();
    assert!(log
        .publish_as(&reader, &host, request.clone())
        .await
        .is_err());
    group
        .author_seed(
            [90; 32],
            MootMembershipAction::Remove {
                member: writer.master_public_key().to_bytes(),
            },
        )
        .await
        .unwrap();
    assert!(log
        .publish_as(&writer, &host, request.clone())
        .await
        .is_err());
    let other = *log
        .author_as(manager.clone(), &draft(22), Vec::new())
        .await
        .unwrap()
        .hash
        .as_bytes();
    assert!(log
        .publish_as(&*manager, &host, request.clone())
        .await
        .is_err());
    request.choices[0].reviewed.insert(other);
    let mut invalid = request.clone();
    invalid.facts.insert([0; 32]);
    assert!(log.publish_as(&*manager, &host, invalid).await.is_err());
    assert_eq!(host.sequence(), seq);
    assert!(accepted_drafts(&host.world().save().unwrap())
        .unwrap()
        .is_empty());
    log.publish_as(&*manager, &host, request.clone())
        .await
        .unwrap();
    assert_eq!(host.sequence(), seq + 1, "one joint World change");
    let cut = log.publication_cut(&reader, &host).await.unwrap();
    assert_eq!(cut.facts.len(), 1);
    assert_eq!(cut.facts[0].id, third);
    assert_eq!(cut.published.len(), 2);
    assert_eq!(cut.accepted[&edit(11).target()].id, winner);
    request.facts = [third].into();
    request.choices.clear();
    assert!(log
        .publish_as(&*manager, &host, request)
        .await
        .unwrap_err()
        .contains("stale"));
    for id in [third, first] {
        log.author_as(
            manager.clone(),
            &CampaignCollaborationEvent::FactRetracted { fact: id, at_ms: 3 },
            vec![id],
        )
        .await
        .unwrap();
        assert_eq!(
            log.reconcile_published_retractions(&host).await.unwrap(),
            id == first
        );
    }
    assert!(!log.reconcile_published_retractions(&host).await.unwrap());
    assert_eq!(host.sequence(), seq + 2);
    let late =
        FamilyReplica::install(host.checkpoint().unwrap(), &[], Execution::Individuals).unwrap();
    for record in host.drain_records() {
        peer.apply(record).unwrap();
    }
    let save = late.snapshot().unwrap().save;
    assert_eq!(peer.snapshot().unwrap().save, save);
    assert_eq!(save.native, original);
    let active = CampaignFactCheckpoint::from_save(&save).unwrap().unwrap();
    assert!(active.is_retracted(&first));
    assert!(!active.is_retracted(&third), "unpublished IDs stay scoped");
    assert_eq!(active.facts().len(), 1);
    assert_eq!(active.facts()[0].id, second);
    let accepted = accepted_drafts(&save).unwrap();
    assert_eq!(accepted.len(), 1);
    assert_eq!(accepted[0].id, winner);
    log.leave_and_wait().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_private_channels_manager_cannot_publish_its_records() {
    let host = table();
    let a = overlay(53).await;
    let manager = InMemoryProvider::from_seed([90; 32]);
    let scope = CampaignAuthorScope::Channel {
        branch: BRANCH,
        channel: CampaignAuthorChannel::Facts,
    };
    let log = lane(&a, signed_group([111; 32], &[]).await, scope).await;
    let id = fact(&log, "not for replicas").await;
    assert!(log.publication_cut(&manager, &host).await.is_err());
    let request = CampaignPublishRequest {
        revision: host.revision().unwrap(),
        facts: [id].into(),
        choices: vec![],
    };
    assert!(log.publish_as(&manager, &host, request).await.is_err());
    assert!(log.reconcile_published_retractions(&host).await.is_err());
    let binding = CampaignGovernanceBinding {
        moot_id: [49; 32],
        campaign_policy: RecognitionPolicy::Threshold { required: 2 },
    };
    assert!(log
        .confirm_founding_rule(&host, host.revision().unwrap(), binding)
        .is_err());
    assert!(log.publish_counters(&host).await.is_err());
    assert!(
        CampaignFactCheckpoint::from_save(&host.world().save().unwrap())
            .unwrap()
            .is_none()
    );
    log.leave_and_wait().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn moderation_consults_the_campaign_vote_log_not_the_writer_group() {
    let host = table();
    let a = overlay(54).await;
    let manager = InMemoryProvider::from_seed([90; 32]);
    let log = lane(
        &a,
        signed_group([112; 32], &[]).await,
        CampaignAuthorScope::Branch(BRANCH),
    )
    .await;
    let id = fact(&log, "published").await;
    log.publish_as(
        &manager,
        &host,
        CampaignPublishRequest {
            revision: host.revision().unwrap(),
            facts: [id].into(),
            choices: vec![],
        },
    )
    .await
    .unwrap();
    let alice = Ed25519Keypair::from_seed([46; 32]);
    let bob = Ed25519Keypair::from_seed([47; 32]);
    let binding = CampaignGovernanceBinding {
        moot_id: [49; 32],
        campaign_policy: RecognitionPolicy::Threshold { required: 2 },
    };
    let electorate = ElectorateSnapshot::new(
        binding.moot_id,
        [50; 32],
        [alice.public_key().to_bytes(), bob.public_key().to_bytes()],
    );
    let context = RecognitionContext::new(binding.campaign_policy.clone(), electorate.clone());
    let votes = CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
    let proposal = CampaignProposal {
        id: "remove".into(),
        title: "withdraw".into(),
        content_hash: id,
        mode: CampaignProposalMode::RetractFact { fact: id },
    };
    let subject = *votes
        .author(
            &bob,
            &CampaignCollaborationEvent::Proposed { proposal, at_ms: 2 },
            Vec::new(),
        )
        .await
        .unwrap()
        .hash
        .as_bytes();
    let endorse = CampaignCollaborationEvent::Endorsed { subject, at_ms: 3 };
    votes.author(&bob, &endorse, vec![subject]).await.unwrap();
    votes
        .author(
            &bob,
            &CampaignCollaborationEvent::RecognitionClaimed {
                proposal: subject,
                context_hash: context.fingerprint().unwrap(),
                resulting_head: [51; 32],
                at_ms: 4,
            },
            vec![subject],
        )
        .await
        .unwrap();
    assert!(log
        .reconcile_published_retractions_with_context(&host, &context, &votes)
        .await
        .is_err());
    log.confirm_founding_rule(&host, host.revision().unwrap(), binding.clone())
        .unwrap();
    let other = CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, [252; 32]);
    assert!(log
        .reconcile_published_retractions_with_context(&host, &context, &other)
        .await
        .is_err());
    let wrong = RecognitionContext::new(RecognitionPolicy::Threshold { required: 1 }, electorate);
    assert!(log
        .reconcile_published_retractions_with_context(&host, &wrong, &votes)
        .await
        .is_err());
    assert!(!log
        .reconcile_published_retractions_with_context(&host, &context, &votes)
        .await
        .unwrap());
    votes.author(&alice, &endorse, vec![subject]).await.unwrap();
    assert!(log
        .reconcile_published_retractions_with_context(&host, &context, &votes)
        .await
        .unwrap());
    assert!(
        CampaignFactCheckpoint::from_save(&host.world().save().unwrap())
            .unwrap()
            .unwrap()
            .is_retracted(&id)
    );
    assert!(!log
        .reconcile_published_retractions_with_context(&host, &context, &votes)
        .await
        .unwrap());
    log.leave_and_wait().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_untagged_write_loss_does_not_reopen_on_a_fresh_grant() {
    let a = overlay(55).await;
    let writer = Arc::new(InMemoryProvider::from_seed([117; 32]));
    let member = writer.master_public_key().to_bytes();
    let group = signed_group([118; 32], &[(member, MootAccessLevel::Write)]).await;
    let scope = CampaignAuthorScope::Campaign;
    let log = lane(&a, group.clone(), scope).await;
    let event = |n| CampaignCollaborationEvent::FactAuthored {
        fact: isocosm_campaign::WorldFact {
            id: format!("line-{n}"),
            kind: "history".into(),
            text: format!("text-{n}"),
            tags: Vec::new(),
        },
        at_ms: n,
    };
    use MootAccessLevel::{Read, Write};
    use MootMembershipAction::{Add, Demote, Promote, Remove};
    for (n, loss, gain) in [
        (
            1,
            Demote {
                member,
                access: Read,
            },
            Promote {
                member,
                access: Write,
            },
        ),
        (
            3,
            Remove { member },
            Add {
                member,
                access: Write,
            },
        ),
    ] {
        let old = log
            .author_as(writer.clone(), &event(n), Vec::new())
            .await
            .unwrap();
        let revision = old.header.extensions.author_revision.clone();
        let delayed = log
            .space
            .prepare_as(writer.clone(), &event(n + 1), Vec::new(), revision)
            .await
            .unwrap();
        group.author_seed([90; 32], loss).await.unwrap();
        group.author_seed([90; 32], gain).await.unwrap();
        for operation in [&old, &delayed] {
            assert!(
                check_scoped(&log.space, &log.authors, scope, log.topic(), operation)
                    .await
                    .is_err()
            );
        }
        assert!(log.drafts_as(&*writer).await.unwrap().is_empty());
    }
    let new = log
        .author_as(writer.clone(), &event(5), Vec::new())
        .await
        .unwrap();
    let current = log.drafts_as(&*writer).await.unwrap();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].id, *new.hash.as_bytes());
    log.leave_and_wait().await.unwrap();
}
