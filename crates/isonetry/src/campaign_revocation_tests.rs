use super::*;

fn journal_dir(test: &str) -> std::path::PathBuf {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path =
        std::env::temp_dir().join(format!("isocosm-cut-{test}-{}-{now}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    path
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn revocation_preserves_acknowledged_drafts_but_rejects_backdating() {
    use personae::{IdentityProvider, InMemoryProvider};

    let manager = Arc::new(InMemoryProvider::from_seed([90; 32]));
    let directory = journal_dir("cutoff");
    let journal = AuthorRevocationJournal::open(&directory).unwrap();
    let writer = Arc::new(InMemoryProvider::from_seed([107; 32]));
    let reader = Arc::new(InMemoryProvider::from_seed([108; 32]));
    let scope = CampaignAuthorScope::Channel {
        branch: BRANCH,
        channel: CampaignAuthorChannel::Facts,
    };
    let proposals = CampaignAuthorScope::Channel {
        branch: BRANCH,
        channel: CampaignAuthorChannel::Proposals,
    };
    let removed = writer.master_public_key().to_bytes();
    let group = signed_group(
        [109; 32],
        &[
            (removed, MootAccessLevel::Write),
            (reader.master_public_key().to_bytes(), MootAccessLevel::Read),
        ],
    )
    .await;
    let mut bound = CampaignAuthorAdmission::new(CAMPAIGN);
    bound.bind(scope, group.clone()).unwrap();
    bound.bind(proposals, group).unwrap();
    let (a, b) = transports().await;
    let space = || CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
    let a_docs = receipt_documents(90, a.local_peer_id().to_bytes());
    let b_docs = receipt_documents(108, b.local_peer_id().to_bytes());
    let host =
        CampaignSyncSession::join_scoped(&a, space(), bound.clone(), scope, move || a_docs.clone())
            .await
            .unwrap();
    let proposal_docs = receipt_documents(90, a.local_peer_id().to_bytes());
    let other =
        CampaignSyncSession::join_scoped(&a, space(), bound.clone(), proposals, move || {
            proposal_docs.clone()
        })
        .await
        .unwrap();
    let fact = |text: &str| CampaignCollaborationEvent::FactAuthored {
        fact: isocosm_campaign::WorldFact {
            id: text.into(),
            kind: "history".into(),
            text: text.into(),
            tags: Vec::new(),
        },
        at_ms: 1,
    };
    let held = host
        .author_as(
            writer.clone(),
            &fact("acknowledged before removal"),
            Vec::new(),
        )
        .await
        .unwrap();
    let other_author = host
        .author_as(manager.clone(), &fact("another author"), Vec::new())
        .await
        .unwrap();
    let other_scope = other
        .author_as(
            writer.clone(),
            &proposal("working in the proposals scope"),
            Vec::new(),
        )
        .await
        .unwrap();
    let group = bound.group(scope).unwrap().clone();
    let old_heads = group.snapshot().await.unwrap().auth_heads;
    let backdated = host
        .space
        .prepare_as(
            writer.clone(),
            &fact("backdated later"),
            Vec::new(),
            Some(CampaignAuthorRevision {
                topic: host.topic(),
                heads: old_heads.clone(),
            }),
        )
        .await
        .unwrap();
    let wrong_lane = host
        .space
        .prepare_as(
            writer.clone(),
            &fact("wrong signed lane"),
            Vec::new(),
            Some(CampaignAuthorRevision {
                topic: other.topic(),
                heads: old_heads,
            }),
        )
        .await
        .unwrap();
    assert!(
        check_scoped(&host.space, &host.authors, scope, host.topic(), &wrong_lane)
            .await
            .is_err()
    );
    // A lagging device was still admitting under the old signed revision.
    let lagging_docs = receipt_documents(108, b.local_peer_id().to_bytes());
    let lagging = CampaignSyncSession::join_scoped(&b, space(), bound.clone(), scope, move || {
        lagging_docs.clone()
    })
    .await
    .unwrap();
    for operation in [&held, &backdated] {
        check_scoped(
            &lagging.space,
            &lagging.authors,
            scope,
            lagging.topic(),
            operation,
        )
        .await
        .unwrap();
        lagging.space.insert(operation).await.unwrap();
    }
    assert_eq!(lagging.drafts_as(&*reader).await.unwrap().len(), 2);
    assert!(
        host.stage_author_cut(
            &[&other],
            &*manager,
            MootMembershipAction::Demote {
                member: removed,
                access: MootAccessLevel::Write,
            },
            2,
            &journal,
        )
        .await
        .is_err()
    );
    assert!(
        host.stage_author_cut(
            &[],
            &*manager,
            MootMembershipAction::Demote {
                member: removed,
                access: MootAccessLevel::Read,
            },
            2,
            &journal,
        )
        .await
        .is_err()
    );
    let request = host
        .stage_author_cut(
            &[&other],
            &*manager,
            MootMembershipAction::Demote {
                member: removed,
                access: MootAccessLevel::Read,
            },
            2,
            &journal,
        )
        .await
        .unwrap();
    assert!(
        host.restore_author_cuts(&journal, manager.clone())
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        group.snapshot().await.unwrap().auth_heads,
        request.auth_heads
    );
    let later = other
        .author_as(
            writer.clone(),
            &proposal("later than the staged acknowledgement"),
            Vec::new(),
        )
        .await
        .unwrap();
    let wrong_signer = Arc::new(InMemoryProvider::from_seed([125; 32]));
    assert!(
        group
            .approve_commitment(&*wrong_signer, &request)
            .await
            .is_err()
    );
    let newer = MootGroupStore::in_memory(request.moot_id);
    for operation in group.operations().await.unwrap() {
        newer.accept(&operation).await.unwrap();
    }
    newer
        .author_for_identity(
            &*manager,
            MootMembershipAction::Add {
                member: wrong_signer.master_public_key().to_bytes(),
                access: MootAccessLevel::Read,
            },
        )
        .await
        .unwrap();
    assert!(
        newer.approve_commitment(&*manager, &request).await.is_err(),
        "an exact cut may not drift to a newer membership revision"
    );
    let membership = group.approve_commitment(&*manager, &request).await.unwrap();
    let mut acknowledgements = host
        .restore_author_cuts(&journal, manager.clone())
        .await
        .unwrap();
    acknowledgements.extend(
        other
            .restore_author_cuts(&journal, manager.clone())
            .await
            .unwrap(),
    );
    let receipts: Vec<_> = acknowledgements
        .iter()
        .map(|operation| crate::campaign_space::decode_event(operation).unwrap())
        .collect();
    let for_scope = |wanted| {
        receipts
            .iter()
            .filter_map(CampaignCollaborationEvent::revocation)
            .find(|frontier| frontier.scope == wanted)
            .unwrap()
    };
    let frontier = for_scope(scope);
    let other_frontier = for_scope(proposals);
    assert_eq!(frontier.removal, *membership.hash.as_bytes());
    assert_eq!(other_frontier.removal, frontier.removal);
    assert_eq!(frontier.accepted, [*held.hash.as_bytes()].into());
    assert_eq!(
        frontier.heads,
        [(*held.header.verifying_key.as_bytes(), *held.hash.as_bytes())]
    );
    assert_eq!(
        other_frontier.accepted,
        [*other_scope.hash.as_bytes()].into()
    );
    assert!(!other_frontier.accepted.contains(later.hash.as_bytes()));
    assert_eq!(
        frontier.siblings,
        [other_frontier.leaf(CAMPAIGN, BRANCH).unwrap()].into()
    );
    assert!(!frontier.accepted.contains(other_author.hash.as_bytes()));
    let mut enlarged = frontier.clone();
    enlarged.accepted.insert(*backdated.hash.as_bytes());
    let attempted_extension = host
        .space
        .prepare_as(
            manager.clone(),
            &CampaignCollaborationEvent::AuthorRevoked {
                frontier: enlarged,
                at_ms: 3,
            },
            Vec::new(),
            None,
        )
        .await
        .unwrap();
    assert!(
        check_scoped(
            &host.space,
            &host.authors,
            scope,
            host.topic(),
            &attempted_extension
        )
        .await
        .is_err()
    );
    let mut substituted = other_frontier.clone();
    substituted.scope = scope;
    let attempted_substitution = host
        .space
        .prepare_as(
            manager.clone(),
            &CampaignCollaborationEvent::AuthorRevoked {
                frontier: substituted,
                at_ms: 4,
            },
            Vec::new(),
            None,
        )
        .await
        .unwrap();
    assert!(
        check_scoped(
            &host.space,
            &host.authors,
            scope,
            host.topic(),
            &attempted_substitution
        )
        .await
        .is_err()
    );
    assert!(
        host.author_as(writer.clone(), &fact("new edit after removal"), Vec::new())
            .await
            .is_err()
    );
    let records = lagging.drafts_as(&*reader).await.unwrap();
    assert!(
        records.is_empty(),
        "an unknown cutoff must not project stale writes"
    );
    let receipt = acknowledgements
        .iter()
        .find(|operation| {
            crate::campaign_space::decode_event(operation)
                .unwrap()
                .revocation()
                .unwrap()
                .scope
                == scope
        })
        .unwrap();
    check_scoped(
        &lagging.space,
        &lagging.authors,
        scope,
        lagging.topic(),
        receipt,
    )
    .await
    .unwrap();
    lagging.space.insert(receipt).await.unwrap();
    let records = lagging.drafts_as(&*reader).await.unwrap();
    assert_eq!(
        records.iter().map(|record| record.id).collect::<Vec<_>>(),
        [*held.hash.as_bytes()]
    );
    lagging.leave_and_wait().await.unwrap();

    let late = CampaignSyncSession::join_scoped(&b, space(), bound, scope, move || b_docs.clone())
        .await
        .unwrap();
    let topic = sync_overlay_topic(late.topic());
    a.add_topics(b.local_peer_id(), &[topic]).await.unwrap();
    b.add_topics(a.local_peer_id(), &[topic]).await.unwrap();
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let records = late.drafts_as(&*reader).await.unwrap();
            if records
                .iter()
                .any(|record| record.id == *held.hash.as_bytes())
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("the late scoped reader imports the exact acknowledged draft");
    let rejected = host.rejected_authors();
    // An admitted reader carrying a valid old writer signature cannot make
    // an operation outside that signed frontier appear historically accepted.
    tokio::time::timeout(Duration::from_secs(30), async {
        while host.rejected_authors() <= rejected {
            // The accepted cut can make this peer reopen its author stream.
            // Publish again until a live stream actually delivers the probe.
            late.joined.publish(backdated.clone()).unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("the connected host refuses the unacknowledged operation");
    assert!(
        !host
            .space
            .operations()
            .await
            .unwrap()
            .iter()
            .any(|op| op.hash == backdated.hash)
    );
    group
        .author_for_identity(
            &*manager,
            MootMembershipAction::Promote {
                member: removed,
                access: MootAccessLevel::Write,
            },
        )
        .await
        .unwrap();
    assert!(
        check_scoped(&host.space, &host.authors, scope, host.topic(), &backdated)
            .await
            .is_err()
    );
    host.author_as(writer, &fact("draft under the regrant"), Vec::new())
        .await
        .unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn committed_author_cut_recovers_its_exact_proof_after_reopen() {
    use gemot::moot::MootGroupFileStore;
    use muniment::RedbBackend;
    use personae::{IdentityProvider, InMemoryProvider};

    let manager = Arc::new(InMemoryProvider::from_seed([171; 32]));
    let writer = Arc::new(InMemoryProvider::from_seed([172; 32]));
    let manager_id = manager.master_public_key().to_bytes();
    let writer_id = writer.master_public_key().to_bytes();
    let directory = journal_dir("recovery");
    let journal = AuthorRevocationJournal::open(&directory).unwrap();
    let scope = CampaignAuthorScope::Branch(BRANCH);
    let group_id = [173; 32];
    let group_path = directory.join("members.redb");
    let drafts = directory.join("drafts.redb");
    let group = MootGroupFileStore::open(&group_path, group_id).unwrap();
    group
        .author_seed(
            [171; 32],
            MootMembershipAction::Create {
                initial_members: vec![
                    MootMember {
                        member: manager_id,
                        access: MootAccessLevel::Manage,
                    },
                    MootMember {
                        member: writer_id,
                        access: MootAccessLevel::Write,
                    },
                ],
            },
        )
        .await
        .unwrap();
    let (host, _) = transports().await;
    let open = || async {
        let group = MootGroupFileStore::open(&group_path, group_id).unwrap();
        let mut policy = CampaignAuthorAdmission::new(CAMPAIGN);
        policy.bind(scope, group.clone()).unwrap();
        let store = CampaignSpace::new(RedbBackend::open(&drafts).unwrap(), CAMPAIGN, BRANCH);
        let docs = receipt_documents(171, host.local_peer_id().to_bytes());
        let lane =
            CampaignSyncSession::join_scoped(&host, store, policy, scope, move || docs.clone())
                .await
                .unwrap();
        (group, lane)
    };
    drop(group);
    let (group, lane) = open().await;
    let kept = lane
        .author_as(writer.clone(), &proposal("acknowledged"), Vec::new())
        .await
        .unwrap();
    let heads = group.snapshot().await.unwrap().auth_heads;
    let old = lane
        .space
        .prepare_as(
            writer,
            &proposal("not acknowledged"),
            Vec::new(),
            Some(CampaignAuthorRevision {
                topic: lane.topic(),
                heads: heads.clone(),
            }),
        )
        .await
        .unwrap();
    let frontier = AuthorRevocationFrontier::capture(
        scope,
        group_id,
        heads,
        writer_id,
        &lane.admitted_operations().await.unwrap(),
    )
    .unwrap();
    let commitment = frontier.commitment(CAMPAIGN, BRANCH).unwrap();
    let cut = author_journal::PreparedAuthorCut::new(
        CAMPAIGN,
        BRANCH,
        lane.topic(),
        manager_id,
        frontier,
        3,
    );
    journal.stage(&cut).unwrap();
    assert!(
        lane.restore_author_cuts(&journal, manager.clone())
            .await
            .unwrap()
            .is_empty(),
        "an unpublished local journal cannot authorize a cut"
    );
    let action = group
        .author_for_identity_with_commitment(
            &*manager,
            MootMembershipAction::Remove { member: writer_id },
            commitment,
        )
        .await
        .unwrap();
    assert!(
        lane.drafts_as(&*manager).await.unwrap().is_empty(),
        "a missing proof fails closed"
    );
    // Lose the in-process proof builder after the signed membership is durable.
    lane.leave_and_wait().await.unwrap();
    drop(group);
    drop(journal);

    let (group, reopened) = open().await;
    let journal = AuthorRevocationJournal::open(&directory).unwrap();
    assert!(
        reopened
            .restore_author_cuts(&journal, Arc::new(InMemoryProvider::from_seed([174; 32])))
            .await
            .unwrap()
            .is_empty()
    );
    let recovered = reopened
        .restore_author_cuts(&journal, manager.clone())
        .await
        .unwrap();
    assert_eq!(recovered.len(), 1);
    let record = crate::campaign_space::decode_event(&recovered[0]).unwrap();
    assert_eq!(
        record.revocation().unwrap().removal,
        *action.hash.as_bytes()
    );
    let retained = reopened.drafts_as(&*manager).await.unwrap();
    assert_eq!(
        retained.iter().map(|record| record.id).collect::<Vec<_>>(),
        [*kept.hash.as_bytes()]
    );
    assert!(
        check_scoped(
            &reopened.space,
            &reopened.authors,
            scope,
            reopened.topic(),
            &old
        )
        .await
        .is_err()
    );
    let retried = reopened
        .restore_author_cuts(&journal, manager)
        .await
        .unwrap();
    assert_eq!(retried[0].hash, recovered[0].hash);
    reopened.leave_and_wait().await.unwrap();
    drop(group);
    std::fs::remove_dir_all(directory).unwrap();
}
