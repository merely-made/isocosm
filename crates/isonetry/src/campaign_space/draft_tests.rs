use super::*;
use cosmograph::{Execution, Founding, Session};
use cosmograph_host::world::World;
use muniment::MemoryBackend;

use crate::family::{FamilyLimits, SessionId};

fn host() -> FamilyHost {
    let genesis = Founding {
        sites: 2,
        population: 4,
        ecology: false,
        ..Default::default()
    }
    .generate()
    .unwrap();
    let world = World::new(Session::new(genesis, Execution::Individuals).unwrap());
    FamilyHost::new(SessionId([69; 16]), world).unwrap()
}

fn campaign() -> CampaignSpace<MemoryBackend> {
    CampaignSpace::new(MemoryBackend::new(), [70; 32], [71; 32])
}

fn cell(at: [i32; 3], kind: &str) -> CampaignDraftChange {
    CampaignDraftChange::MapCell {
        map: "market".into(),
        cell: CellEdit {
            at: cosmograph_overlay::WorldPoint(at),
            kind: kind.into(),
            height: 1,
        },
    }
}

fn dialogue(option: &str, order: u64) -> CampaignDraftChange {
    CampaignDraftChange::DialogueOrder {
        dialogue: "market-day".into(),
        option: option.into(),
        order,
    }
}

async fn draft(
    space: &CampaignSpace<MemoryBackend>,
    author: &Ed25519Keypair,
    change: CampaignDraftChange,
) -> [u8; 32] {
    let event = CampaignCollaborationEvent::DraftProposed { change, at_ms: 1 };
    *space
        .author(author, &event, Vec::new())
        .await
        .unwrap()
        .hash
        .as_bytes()
}

#[test]
fn a_moot_suggestion_only_becomes_a_rule_after_exact_campaign_confirmation() {
    use mooting::ElectorateSnapshot;

    pollster::block_on(async {
        let host = host();
        let space = campaign();
        let holder = Ed25519Keypair::from_seed([100; 32]);
        let moot_id = [101; 32];
        let admission = RecognitionContext::new(
            RecognitionPolicy::AnyEligible,
            ElectorateSnapshot::new(moot_id, [102; 32], [holder.public_key().to_bytes()]),
        );
        let policy = RecognitionPolicy::Unanimous;
        let suggestion = CampaignCollaborationEvent::GovernanceProposed {
            binding: CampaignGovernanceBinding {
                moot_id,
                campaign_policy: policy.clone(),
            },
            at_ms: 1,
        };
        let id = *space
            .author(&holder, &suggestion, Vec::new())
            .await
            .unwrap()
            .hash
            .as_bytes();
        let revision = host.revision().unwrap();
        assert!(
            space
                .confirm_moot_binding(&host, revision, id, &policy, &admission)
                .await
                .is_err()
        );
        for event in [
            CampaignCollaborationEvent::Endorsed {
                subject: id,
                at_ms: 2,
            },
            CampaignCollaborationEvent::GovernanceClaimed {
                proposal: id,
                context_hash: admission.fingerprint().unwrap(),
                at_ms: 3,
            },
        ] {
            space.author(&holder, &event, vec![id]).await.unwrap();
        }
        assert!(
            space
                .confirm_moot_binding(
                    &host,
                    revision,
                    id,
                    &RecognitionPolicy::AnyEligible,
                    &admission
                )
                .await
                .is_err()
        );
        assert_eq!(host.sequence(), 0);
        space
            .confirm_moot_binding(&host, revision, id, &policy, &admission)
            .await
            .unwrap();
        assert_eq!(
            space
                .confirmed_rule(host.world())
                .unwrap()
                .unwrap()
                .campaign_policy,
            policy
        );
        assert_eq!(host.sequence(), 1);
    });
}

#[test]
fn pack_records_and_inventory_fields_preserve_collisions_and_issue_exact_versions() {
    pollster::block_on(async {
        let host = host();
        let space = campaign();
        let alice = Ed25519Keypair::from_seed([92; 32]);
        let bob = Ed25519Keypair::from_seed([93; 32]);
        let base = PackDraftVersion::exact(
            "world".into(),
            [
                ("road".into(), b"kind = 'soil'".to_vec()),
                ("sign".into(), b"text = 'market'".to_vec()),
            ]
            .into(),
        )
        .unwrap();
        let edit = |record: &str, bytes: &[u8]| CampaignDraftChange::PackRecord {
            pack: base.pack.clone(),
            base: base.hash.clone(),
            record: record.into(),
            bytes: Some(bytes.to_vec()),
        };
        let road = edit("road", b"kind = 'stone'");
        let road_id = draft(&space, &alice, road.clone()).await;
        draft(&space, &bob, edit("road", b"kind = 'sand'")).await;
        let sign = edit("sign", b"text = 'square'");
        let sign_id = draft(&space, &bob, sign.clone()).await;
        let edit_item = |item, field, value| CampaignDraftChange::InventoryField {
            item: ItemId::new(item),
            field,
            value,
        };
        let name = edit_item(
            "sword",
            InventoryField::Name,
            InventoryValue::Text(Some("old sword".into())),
        );
        let location = edit_item(
            "sword",
            InventoryField::Location,
            InventoryValue::Location(Some(52)),
        );
        let boot = edit_item(
            "boot",
            InventoryField::Location,
            InventoryValue::Location(Some(52)),
        );
        draft(&space, &alice, name.clone()).await;
        draft(&space, &alice, location.clone()).await;
        draft(
            &space,
            &bob,
            edit_item(
                "sword",
                InventoryField::Location,
                InventoryValue::Location(Some(53)),
            ),
        )
        .await;
        draft(&space, &bob, boot.clone()).await;
        let open = space.draft_cut(&host).await.unwrap();
        assert_eq!(open.candidates[&road.target()].len(), 2);
        assert_eq!(open.candidates[&location.target()].len(), 2);
        assert_eq!(open.inventory_preview(), [boot, name]);
        assert!(open.pack_version(&base).is_err());
        let selections = [(road, road_id), (sign, sign_id)].map(|(change, chosen)| {
            let target = change.target();
            CampaignDraftResolution {
                reviewed: open.candidates[&target]
                    .iter()
                    .map(|candidate| candidate.id)
                    .collect(),
                target,
                chosen,
            }
        });
        space
            .resolve_drafts(&host, open.world_revision, &selections)
            .await
            .unwrap();
        let cut = space.draft_cut(&host).await.unwrap();
        let version = cut.pack_version(&base).unwrap();
        assert_ne!(version.hash, base.hash);
        assert_eq!(version.records["road"], b"kind = 'stone'");
        assert_eq!(version.records["sign"], b"text = 'square'");
        let mut mismatched = base;
        mismatched.records.clear();
        assert!(cut.pack_version(&mismatched).is_err());
    });
}

#[test]
fn accepted_unbounded_deltas_count_once_and_outsider_or_stale_deltas_do_not_count() {
    use mooting::ElectorateSnapshot;
    pollster::block_on(async {
        let mut host = host();
        let before = host.world().save().unwrap().native;
        let space = campaign();
        let alice = Ed25519Keypair::from_seed([94; 32]);
        let bob = Ed25519Keypair::from_seed([95; 32]);
        let outsider = Ed25519Keypair::from_seed([96; 32]);
        let policy = RecognitionPolicy::Unanimous;
        let binding = CampaignGovernanceBinding {
            moot_id: [97; 32],
            campaign_policy: policy.clone(),
        };
        let context = RecognitionContext::new(
            policy.clone(),
            ElectorateSnapshot::new(
                binding.moot_id,
                [98; 32],
                [alice.public_key().to_bytes(), bob.public_key().to_bytes()],
            ),
        );
        let fingerprint = context.fingerprint().unwrap();
        for (author, delta, context) in [
            (&alice, 7, fingerprint),
            (&bob, -2, fingerprint),
            (&alice, 100, [11; 32]),
            (&outsider, -100, fingerprint),
        ] {
            let event = CampaignCollaborationEvent::CounterChanged {
                counter: "stories".into(),
                delta,
                context,
                at_ms: 1,
            };
            let signed = space.author(author, &event, Vec::new()).await.unwrap();
            assert!(!space.insert(&signed).await.unwrap());
        }
        assert!(
            space.publish_counters(&host, &context).await.is_err(),
            "a suggestion is not a confirmed rule"
        );
        space
            .confirm_founding_rule(&host, host.revision().unwrap(), binding.clone())
            .unwrap();
        assert_eq!(
            space
                .publish_counters(&host, &context)
                .await
                .unwrap()
                .value("stories"),
            5
        );
        let sequence = host.sequence();
        let saved = host.checkpoint().unwrap();
        assert_eq!(saved.world.native, before);
        let reopened =
            FamilyHost::resume(saved, &[], Execution::Individuals, FamilyLimits::default())
                .unwrap();
        let changed = RecognitionContext::new(
            policy,
            ElectorateSnapshot::new(binding.moot_id, [99; 32], [bob.public_key().to_bytes()]),
        );
        assert_eq!(
            space
                .publish_counters(&reopened, &changed)
                .await
                .unwrap()
                .value("stories"),
            5
        );
        assert_eq!(reopened.sequence(), sequence);
        assert_eq!(
            CounterCheckpoint::from_save(&reopened.world().save().unwrap())
                .unwrap()
                .unwrap()
                .value("stories"),
            5
        );
    });
}

#[test]
fn separate_map_cells_merge_and_competing_cells_require_the_reviewed_cut() {
    pollster::block_on(async {
        let mut host = host();
        let native = host.world().save().unwrap().native;
        let local = campaign();
        let other = campaign();
        let alice = Ed25519Keypair::from_seed([72; 32]);
        let bob = Ed25519Keypair::from_seed([73; 32]);
        let alice_cell = cell([2, 3, 0], "stone");
        let bob_cell = cell([5, 7, 0], "grass");
        let alice_id = draft(&local, &alice, alice_cell.clone()).await;
        draft(&local, &bob, bob_cell.clone()).await;
        let open = local.draft_cut(&host).await.unwrap();
        assert_eq!(open.map_cells("market").len(), 2);
        let choice = CampaignDraftResolution {
            target: alice_cell.target(),
            reviewed: [alice_id].into(),
            chosen: alice_id,
        };
        let alternative = draft(&local, &bob, cell([2, 3, 0], "clay")).await;
        assert!(
            local
                .resolve_drafts(&host, open.world_revision, &[choice.clone()])
                .await
                .unwrap_err()
                .contains("alternatives changed")
        );
        assert_eq!(host.sequence(), 0);
        let conflicted = local.draft_cut(&host).await.unwrap();
        assert_eq!(conflicted.map_cells("market")[0].at.0, [5, 7, 0]);
        assert_eq!(conflicted.candidates[&choice.target].len(), 2);
        for operation in local.operations().await.unwrap().iter().rev() {
            other.insert(operation).await.unwrap();
        }
        assert_eq!(other.draft_cut(&host).await.unwrap(), conflicted);

        let resolved = CampaignDraftResolution {
            reviewed: [alice_id, alternative].into(),
            ..choice
        };
        local
            .resolve_drafts(&host, conflicted.world_revision, &[resolved.clone()])
            .await
            .unwrap();
        assert!(
            local
                .resolve_drafts(&host, conflicted.world_revision, &[resolved])
                .await
                .unwrap_err()
                .contains("stale")
        );
        let after = host.world().save().unwrap();
        assert_eq!(after.native, native);
        assert_eq!(accepted_drafts(&after).unwrap()[0].id, alice_id);
        let uninterrupted = local.draft_cut(&host).await.unwrap();
        assert_eq!(uninterrupted.map_cells("market").len(), 2);
        let checkpoint = host.checkpoint().unwrap();
        let recovered = FamilyHost::resume(
            checkpoint,
            &[],
            Execution::Individuals,
            FamilyLimits::default(),
        )
        .unwrap();
        assert_eq!(other.draft_cut(&recovered).await.unwrap(), uninterrupted);
    });
}

#[test]
fn dialogue_ids_stay_stable_and_order_conflicts_are_explicit() {
    pollster::block_on(async {
        let host = host();
        let space = campaign();
        let alice = Ed25519Keypair::from_seed([74; 32]);
        let bob = Ed25519Keypair::from_seed([75; 32]);
        let old = draft(&space, &alice, dialogue("ask", 20)).await;
        let bye = draft(&space, &bob, dialogue("leave", 20)).await;
        let open = space.draft_cut(&host).await.unwrap();
        assert!(
            open.dialogue_order("market-day")
                .unwrap_err()
                .contains("share an order key")
        );
        let mid = draft(&space, &bob, dialogue("ask", 10)).await;
        let open = space.draft_cut(&host).await.unwrap();
        assert!(
            open.dialogue_order("market-day")
                .unwrap_err()
                .contains("competing orders")
        );
        let target = dialogue("ask", 0).target();
        let alternatives = [old, mid].into();
        let first = CampaignDraftResolution {
            target,
            reviewed: alternatives,
            chosen: old,
        };
        let second = CampaignDraftResolution {
            target: dialogue("leave", 0).target(),
            reviewed: [bye].into(),
            chosen: bye,
        };
        assert!(
            space
                .resolve_drafts(&host, open.world_revision, &[first.clone(), second.clone()])
                .await
                .is_err()
        );
        assert_eq!(host.sequence(), 0, "a tied order must not partially commit");
        let chosen = CampaignDraftResolution {
            chosen: mid,
            ..first
        };
        space
            .resolve_drafts(&host, open.world_revision, &[chosen, second])
            .await
            .unwrap();
        let accepted = space.draft_cut(&host).await.unwrap();
        assert!(accepted.candidates.is_empty());
        assert_eq!(
            accepted.dialogue_order("market-day").unwrap(),
            ["ask", "leave"]
        );
        assert_eq!(host.sequence(), 1);
    });
}
