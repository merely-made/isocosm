//! A Gemot membership operation commits one group-wide cutoff assembled
//! from separately held authoring scopes. Each scope discloses its own list.

use std::collections::{BTreeMap, BTreeSet};

use gemot::moot::{
    group::wire::MembershipCommitmentRequest, MootAccessLevel, MootMembershipAction,
};
use personae::IdentityProvider;

use super::*;
use author_journal::PreparedAuthorCut;

impl<B: Backend + Clone + Send + Sync + 'static> CampaignSyncSession<B> {
    /// Save the manager's exact acknowledged cut for each bound lane. This
    /// does not change membership. Gemot approves the returned request and
    /// distributes its signed result over its normal membership lane.
    pub async fn stage_author_cut(
        &self,
        other_scopes: &[&Self],
        manager: &dyn IdentityProvider,
        action: MootMembershipAction,
        at_ms: u64,
        journal: &AuthorRevocationJournal,
    ) -> Result<MembershipCommitmentRequest, CampaignSyncError> {
        let scope = self
            .scope
            .ok_or_else(|| refusal("a revocation needs an exact author scope"))?;
        let group = self
            .authors
            .group(scope)
            .ok_or_else(|| refusal("the author scope has no signed group"))?;
        let revoked = author_frontier::write_loss(&action)
            .ok_or_else(|| refusal("this membership change does not remove Write access"))?;
        let snapshot = group.snapshot().await.map_err(store_error)?;
        let manager_id = manager.master_public_key().to_bytes();
        if snapshot.auth_heads.is_empty()
            || snapshot.pending_operations != 0
            || !snapshot.members.iter().any(|member| {
                member.member == revoked
                    && matches!(
                        member.access,
                        MootAccessLevel::Write | MootAccessLevel::Manage
                    )
            })
        {
            return Err(refusal(
                "the current signed group does not give this identity Write access",
            ));
        }
        if !snapshot
            .members
            .iter()
            .any(|member| member.member == manager_id && member.access == MootAccessLevel::Manage)
        {
            return Err(refusal(
                "the signed group does not give this identity Manage access",
            ));
        }
        let mut lanes = BTreeMap::new();
        let mut required = BTreeSet::new();
        for lane in std::iter::once(self).chain(other_scopes.iter().copied()) {
            let Some(scope) = lane.scope else {
                return Err(refusal("all cutoffs must have an exact scope"));
            };
            let bound = lane
                .authors
                .group(scope)
                .ok_or_else(|| refusal("a scope has no signed group"))?;
            let observed = bound.snapshot().await.map_err(store_error)?;
            if observed.group != snapshot.group
                || observed.auth_heads != snapshot.auth_heads
                || observed.pending_operations != 0
            {
                return Err(refusal(
                    "the scopes must share the same signed author group and cut",
                ));
            }
            let campaign = lane.space.campaign_id();
            let key = (campaign, lane.space.branch_id(), scope);
            if lanes.insert(key, (lane, bound)).is_some() {
                return Err(refusal("a scope was supplied twice"));
            }
            required.extend(
                lane.authors
                    .scopes_for_group(snapshot.group)
                    .await?
                    .into_iter()
                    .map(|scope| (campaign, scope)),
            );
        }
        let supplied: BTreeSet<_> = lanes
            .keys()
            .map(|(campaign, _, scope)| (*campaign, *scope))
            .collect();
        if !required.is_subset(&supplied) {
            return Err(refusal(
                "collect every scoped draft log bound to this group before revoking",
            ));
        }

        // Match a consistent lock order across shared-group revocations. A
        // working op cannot slip between the captured frontier and the cut.
        let mut guards = Vec::with_capacity(lanes.len());
        for (lane, _) in lanes.values() {
            guards.push(lane.append_gate.lock().await);
        }
        let mut prepared = Vec::with_capacity(lanes.len());
        let mut leaves = BTreeSet::new();
        for (&(campaign, branch, scope), (lane, bound)) in &lanes {
            let observed = bound.snapshot().await.map_err(store_error)?;
            if observed.auth_heads != snapshot.auth_heads || observed.pending_operations != 0 {
                return Err(refusal("author group changed while collecting its cutoff"));
            }
            let operations = lane.admitted_operations().await?;
            let frontier = AuthorRevocationFrontier::capture(
                scope,
                snapshot.group,
                snapshot.auth_heads.clone(),
                revoked,
                &operations,
            )?;
            let leaf = frontier.leaf(campaign, branch)?;
            if !leaves.insert(leaf) {
                return Err(refusal("two author scopes produced the same commitment"));
            }
            prepared.push((lane, frontier, leaf));
        }
        let mut commitment = None;
        for (lane, mut frontier, leaf) in prepared {
            frontier.siblings = leaves
                .iter()
                .copied()
                .filter(|other| *other != leaf)
                .collect();
            let cut = PreparedAuthorCut::new(
                lane.space.campaign_id(),
                lane.space.branch_id(),
                lane.topic,
                manager_id,
                frontier,
                at_ms,
            );
            // This is recovery data, not authority. Do not sign the actual
            // membership change until all of its preimages are on disk.
            journal.stage(&cut)?;
            commitment = Some(cut.frontier.commitment(cut.campaign, cut.branch)?);
        }
        Ok(MembershipCommitmentRequest {
            moot_id: snapshot.group,
            manager: manager_id,
            auth_heads: snapshot.auth_heads,
            action,
            commitment: commitment.ok_or_else(|| refusal("no scoped author cutoff"))?,
        })
    }

    /// Retry a staged acknowledgement on the exact same draft lane. The
    /// journal cannot authorize an edit without matching effective Gemot
    /// history, and accepting it does not apply another membership change.
    pub async fn restore_author_cuts(
        &self,
        journal: &AuthorRevocationJournal,
        manager: Arc<dyn IdentityProvider>,
    ) -> Result<Vec<Operation<CampaignExt>>, CampaignSyncError> {
        let scope = self
            .scope
            .ok_or_else(|| refusal("a recovery needs an exact author scope"))?;
        let group = self
            .authors
            .group(scope)
            .ok_or_else(|| refusal("the author scope has no signed group"))?;
        let _append = self.append_gate.lock().await;
        let accepted = group.group().await.map_err(store_error)?;
        let membership = group.operations().await.map_err(store_error)?;
        let mut recovered = Vec::new();
        for cut in journal.for_topic(self.topic)? {
            if cut.manager != manager.master_public_key().to_bytes()
                || cut.campaign != self.space.campaign_id()
                || cut.branch != self.space.branch_id()
                || cut.frontier.scope != scope
            {
                continue;
            }
            let digest = cut.frontier.commitment(cut.campaign, cut.branch)?;
            for action in &membership {
                let hash = *action.hash.as_bytes();
                if action.header.extensions.commitment.as_ref() != Some(&digest)
                    || !accepted.accepts_evidence(&hash)
                {
                    continue;
                }
                let mut proof = cut.frontier.clone();
                proof.removal = hash;
                if proof
                    .admits_removal(group, cut.manager, cut.campaign, cut.branch)
                    .await
                    .is_ok()
                {
                    recovered.push(
                        self.complete_author_cut(cut.clone(), hash, manager.clone())
                            .await?,
                    );
                }
            }
        }
        Ok(recovered)
    }

    async fn complete_author_cut(
        &self,
        cut: PreparedAuthorCut,
        membership: [u8; 32],
        manager: Arc<dyn IdentityProvider>,
    ) -> Result<Operation<CampaignExt>, CampaignSyncError> {
        let mut frontier = cut.frontier;
        frontier.removal = membership;
        let scope = frontier.scope;
        for operation in self.space.operations().await? {
            let event = crate::campaign_space::decode_event(&operation)?;
            if event.revocation() == Some(&frontier) {
                check_scoped(&self.space, &self.authors, scope, self.topic, &operation).await?;
                self.joined.publish(operation.clone())?;
                return Ok(operation);
            }
        }
        let event = CampaignCollaborationEvent::AuthorRevoked {
            frontier,
            at_ms: cut.at_ms,
        };
        let operation = self
            .space
            .prepare_as(manager, &event, Vec::new(), None)
            .await?;
        check_scoped(&self.space, &self.authors, scope, self.topic, &operation).await?;
        self.space.insert(&operation).await?;
        self.joined.publish(operation.clone())?;
        Ok(operation)
    }
}

fn refusal(error: &str) -> CampaignSyncError {
    CampaignSyncError::Sync(error.into())
}
fn store_error(error: gemot::moot::MootGroupStoreError) -> CampaignSyncError {
    CampaignSyncError::Sync(error.to_string())
}
