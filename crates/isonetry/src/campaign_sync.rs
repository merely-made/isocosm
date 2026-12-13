//! Host composition of campaign storage with murm space sync.

use muniment::Backend;
use murm_replication::{JoinError, lane_id};
use murm_sync::{IrohOverlay, JoinedSpace, SyncStatus};
use p2panda_core::Operation;
use personae::Ed25519Keypair;

use crate::campaign_space::{
    CampaignCollaborationEvent, CampaignExt, CampaignSpace, CampaignSpaceError,
};

/// The campaign lane's kind, scoped to the campaign id by [`lane_id`].
pub const CAMPAIGN_LANE: &str = "isocosm/campaign/v1";

#[derive(Debug, thiserror::Error)]
pub enum CampaignSyncError {
    #[error("campaign sync: {0}")]
    Sync(String),
    #[error(transparent)]
    Campaign(#[from] CampaignSpaceError),
}

impl From<JoinError> for CampaignSyncError {
    fn from(error: JoinError) -> Self {
        Self::Sync(error.to_string())
    }
}

/// One joined campaign branch. The host owns this pump; campaign semantics
/// remain in [`CampaignSpace`], and endpoint mechanics remain in transport.
pub struct CampaignSyncSession<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    pub space: CampaignSpace<B>,
    joined: JoinedSpace<CampaignExt>,
}

impl<B> CampaignSyncSession<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    pub async fn join(
        transport: &IrohOverlay,
        space: CampaignSpace<B>,
    ) -> Result<Self, CampaignSyncError> {
        let (host, peers) = transport
            .space_parts()
            .ok_or_else(|| CampaignSyncError::Sync("transport gossip is disabled".into()))?;
        let campaign = space.campaign_id();
        let receiving_space = space.clone();
        // JoinedSpace delivers operations decoded from their signed wire
        // header. CampaignSpace applies its own branch and event checks;
        // a connected peer is not thereby in the campaign's electorate.
        let joined = JoinedSpace::join::<_, [u8; 32], _, _>(
            &host,
            &peers,
            lane_id(CAMPAIGN_LANE, campaign),
            space.sync_store(),
            campaign,
            move |operation: Operation<CampaignExt>| {
                let space = receiving_space.clone();
                async move { matches!(space.insert(&operation).await, Ok(true)) }
            },
        )
        .await?;
        Ok(Self { space, joined })
    }

    pub async fn author(
        &self,
        keypair: &Ed25519Keypair,
        event: &CampaignCollaborationEvent,
        parents: Vec<[u8; 32]>,
    ) -> Result<Operation<CampaignExt>, CampaignSyncError> {
        let operation = self.space.author(keypair, event, parents).await?;
        self.joined.publish(operation.clone())?;
        Ok(operation)
    }

    /// Sync activity on the campaign lane.
    pub fn sync_status(&self) -> SyncStatus {
        self.joined.sync_status()
    }

    /// Close the lane and wait until its sessions and store handles are gone.
    pub async fn leave_and_wait(self) -> Result<(), CampaignSyncError> {
        Ok(self.joined.leave_and_wait().await?)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use isocosm_campaign::{CampaignProposal, CampaignProposalMode};
    use mooting::{ElectorateSnapshot, RecognitionContext, RecognitionPolicy};
    use muniment::MemoryBackend;
    use murm_sync::sync_overlay_topic;
    use transport::{IrohTransport, Transport};

    use super::*;
    use crate::campaign_space::{CampaignGovernanceBinding, CampaignSpaceView};

    const CAMPAIGN: [u8; 32] = [0xc1; 32];
    const BRANCH: [u8; 32] = [0xb1; 32];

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
        let alice = CampaignSyncSession::join(
            &alice_transport,
            CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH),
        )
        .await
        .unwrap();
        let alice_key = Ed25519Keypair::from_seed([71; 32]);
        alice
            .author(&alice_key, &proposal("offline"), vec![])
            .await
            .unwrap();

        let bob = CampaignSyncSession::join(
            &bob_transport,
            CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH),
        )
        .await
        .unwrap();
        wait_for_count(&bob, 1).await;

        let bob_key = Ed25519Keypair::from_seed([72; 32]);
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
    async fn concurrent_proposals_converge_without_recognizing_ineligible_endorsements() {
        let (alice_transport, bob_transport) = transports().await;
        let new_space = || CampaignSpace::new(MemoryBackend::new(), CAMPAIGN, BRANCH);
        let alice = CampaignSyncSession::join(&alice_transport, new_space())
            .await
            .unwrap();
        let bob = CampaignSyncSession::join(&bob_transport, new_space())
            .await
            .unwrap();
        let alice_key = Ed25519Keypair::from_seed([81; 32]);
        let bob_key = Ed25519Keypair::from_seed([82; 32]);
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
}
