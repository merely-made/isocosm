use super::*;
use cosmograph::{Execution, Founding, Session};
use cosmograph_host::world::World;
use isocosm_campaign::CampaignProposal;
use mooting::ElectorateSnapshot;
use muniment::MemoryBackend;

use crate::family::{FamilyLimits, FamilyReplica, SessionId};

const CAMPAIGN: [u8; 32] = [40; 32];
const BRANCH: [u8; 32] = [41; 32];
const REMOVED_TEXT: &str = "the original wording of the withdrawn draft";

async fn author_fact(
    space: &CampaignSpace<MemoryBackend>,
    author: &Ed25519Keypair,
    text: &str,
) -> [u8; 32] {
    let event = CampaignCollaborationEvent::FactAuthored {
        fact: WorldFact {
            id: "market".into(),
            kind: "draft".into(),
            text: text.into(),
            tags: Vec::new(),
        },
        at_ms: 1,
    };
    *space
        .author(author, &event, Vec::new())
        .await
        .unwrap()
        .hash
        .as_bytes()
}

async fn withdraw(space: &CampaignSpace<MemoryBackend>, author: &Ed25519Keypair, fact: [u8; 32]) {
    space
        .author(
            author,
            &CampaignCollaborationEvent::FactRetracted { fact, at_ms: 2 },
            vec![fact],
        )
        .await
        .unwrap();
}

#[test]
fn retraction_compacts_the_accepted_baseline_without_rewriting_either_log() {
    pollster::block_on(async {
        let genesis = Founding {
            sites: 2,
            population: 4,
            ecology: false,
            ..Default::default()
        }
        .generate()
        .unwrap();
        let world = World::new(Session::new(genesis, Execution::Individuals).unwrap());
        let mut host = FamilyHost::new(SessionId([42; 16]), world).unwrap();
        let original_native = host.world().save().unwrap().native;
        let initial = host.checkpoint().unwrap();
        let mut existing_peer =
            FamilyReplica::install(initial, &[], Execution::Individuals).unwrap();
        let space = CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
        let alice = Ed25519Keypair::from_seed([43; 32]);
        let bob = Ed25519Keypair::from_seed([44; 32]);
        let alice_fact = author_fact(&space, &alice, REMOVED_TEXT).await;
        let bob_fact = author_fact(&space, &bob, "a different description of the market").await;
        let first = space.publish_fact_checkpoint(&host, None).await.unwrap();
        assert_eq!(first.facts().len(), 2);

        withdraw(&space, &bob, alice_fact).await;
        let before = host.sequence();
        assert_eq!(
            space.publish_fact_checkpoint(&host, None).await.unwrap(),
            first
        );
        assert_eq!(
            host.sequence(),
            before,
            "unrecognized withdrawal changes no accepted record"
        );

        withdraw(&space, &alice, alice_fact).await;
        let active = space.publish_fact_checkpoint(&host, None).await.unwrap();
        assert_eq!(host.sequence(), before + 1);
        assert!(active.is_retracted(&alice_fact));
        assert_eq!(
            active
                .facts()
                .iter()
                .map(|fact| fact.id)
                .collect::<Vec<_>>(),
            vec![bob_fact]
        );
        assert!(space.operations().await.unwrap().iter().any(|operation| {
            matches!(space::decode_event(operation), Ok(CampaignCollaborationEvent::FactAuthored { fact, .. }) if fact.text == REMOVED_TEXT)
        }), "the original signed working log retains the fact");
        assert_eq!(host.world().save().unwrap().native, original_native);

        let fresh_baseline = host.checkpoint().unwrap();
        assert!(!String::from_utf8(fresh_baseline.encode().unwrap())
            .unwrap()
            .contains(REMOVED_TEXT));
        let late_peer =
            FamilyReplica::install(fresh_baseline.clone(), &[], Execution::Individuals).unwrap();
        for record in host.drain_records() {
            existing_peer.apply(record).unwrap();
        }
        let existing_save = existing_peer.snapshot().unwrap();
        let late_save = late_peer.snapshot().unwrap();
        assert_eq!(existing_save.save, late_save.save);
        assert_eq!(existing_save.revision, late_save.revision);
        assert_eq!(existing_peer.sequence(), late_peer.sequence());
        assert_eq!(
            CampaignFactCheckpoint::from_save(&late_save.save)
                .unwrap()
                .unwrap()
                .digest(),
            active.digest()
        );

        let resumed = FamilyHost::resume(
            fresh_baseline,
            &[],
            Execution::Individuals,
            FamilyLimits::default(),
        )
        .unwrap();
        let retry = space.publish_fact_checkpoint(&resumed, None).await.unwrap();
        assert_eq!(retry, active);
        assert_eq!(
            resumed.sequence(),
            before + 1,
            "retry does not resurrect or repeat the retraction"
        );
    });
}

#[test]
fn another_authors_fact_requires_the_exact_recognized_proposal() {
    pollster::block_on(async {
        let genesis = Founding {
            sites: 2,
            population: 4,
            ecology: false,
            ..Default::default()
        }
        .generate()
        .unwrap();
        let world = World::new(Session::new(genesis, Execution::Individuals).unwrap());
        let host = FamilyHost::new(SessionId([45; 16]), world).unwrap();
        let space = CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
        let alice = Ed25519Keypair::from_seed([46; 32]);
        let bob = Ed25519Keypair::from_seed([47; 32]);
        let outsider = Ed25519Keypair::from_seed([48; 32]);
        let fact = author_fact(&space, &alice, REMOVED_TEXT).await;
        let binding = CampaignGovernanceBinding {
            moot_id: [49; 32],
            campaign_policy: RecognitionPolicy::Threshold { required: 2 },
        };
        let context = RecognitionContext::new(
            binding.campaign_policy.clone(),
            ElectorateSnapshot::new(
                binding.moot_id,
                [50; 32],
                [alice.public_key().to_bytes(), bob.public_key().to_bytes()],
            ),
        );
        let governance = Some((&binding, &context));
        let proposal = CampaignProposal {
            id: "retract-market".into(),
            title: "Withdraw the market draft".into(),
            content_hash: fact,
            mode: CampaignProposalMode::RetractFact { fact },
        };
        let event = CampaignCollaborationEvent::Proposed { proposal, at_ms: 2 };
        let subject = *space
            .author(&bob, &event, vec![fact])
            .await
            .unwrap()
            .hash
            .as_bytes();
        let endorse = CampaignCollaborationEvent::Endorsed { subject, at_ms: 3 };
        let claim = CampaignCollaborationEvent::RecognitionClaimed {
            proposal: subject,
            context_hash: context.fingerprint().unwrap(),
            resulting_head: [51; 32],
            at_ms: 4,
        };
        space.author(&bob, &endorse, vec![subject]).await.unwrap();
        space
            .author(&outsider, &endorse, vec![subject])
            .await
            .unwrap();
        space.author(&bob, &claim, vec![subject]).await.unwrap();
        assert!(space
            .publish_fact_checkpoint(&host, governance)
            .await
            .is_err());
        space
            .confirm_founding_rule(&host, host.revision().unwrap(), binding.clone())
            .unwrap();
        assert_eq!(
            space
                .publish_fact_checkpoint(&host, governance)
                .await
                .unwrap()
                .facts()
                .len(),
            1
        );
        space.author(&alice, &endorse, vec![subject]).await.unwrap();
        let accepted = space
            .publish_fact_checkpoint(&host, governance)
            .await
            .unwrap();
        assert!(accepted.is_retracted(&fact));
        assert!(accepted.facts().is_empty());
        assert_eq!(
            space.publish_fact_checkpoint(&host, None).await.unwrap(),
            accepted,
            "later policy changes do not undo the accepted tombstone"
        );
    });
}
