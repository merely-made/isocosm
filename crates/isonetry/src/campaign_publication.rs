//! The host alone holds the World writer. It also needs a live author grant
//! to promote reviewed content. A player seat or voting role is insufficient.

use super::*;
use crate::campaign_space::{
    CampaignGovernanceBinding, CampaignPublicationCut, CampaignPublishRequest,
};
use crate::family::FamilyHost;
use personae::IdentityProvider;

impl<B: Backend + Clone + Send + Sync + 'static> CampaignSyncSession<B> {
    /// Read only the exact scope this session already serves. Membership and
    /// the effective signed author cut are checked again on every submit.
    pub async fn publication_cut(
        &self,
        reader: &dyn IdentityProvider,
        host: &FamilyHost,
    ) -> Result<CampaignPublicationCut, String> {
        let (operations, can_publish) = self.publishable(Some(reader)).await?;
        self.space.review_publication(host, operations, can_publish)
    }

    /// Commit the complete reviewed request in a single native product change.
    pub async fn publish_as(
        &self,
        writer: &dyn IdentityProvider,
        host: &FamilyHost,
        request: CampaignPublishRequest,
    ) -> Result<(), String> {
        let _gate = self.append_gate.lock().await;
        let (operations, can_publish) = self.publishable(Some(writer)).await?;
        if !can_publish {
            return Err("publishing requires Write or Manage in this author scope".into());
        }
        self.space.publish_reviewed(host, operations, request)
    }

    /// The founding table may record its explicit selection for this campaign.
    /// An editor group cannot select a policy on behalf of a private channel.
    pub fn confirm_founding_rule(
        &self,
        host: &FamilyHost,
        revision: u64,
        binding: CampaignGovernanceBinding,
    ) -> Result<(), String> {
        self.publication_scope()?;
        self.space.confirm_founding_rule(host, revision, binding)
    }

    fn publication_scope(&self) -> Result<CampaignAuthorScope, String> {
        Ok(match self.scope {
            Some(scope @ CampaignAuthorScope::Campaign) => scope,
            Some(scope @ CampaignAuthorScope::Branch(branch))
                if branch == self.space.branch_id() =>
            {
                scope
            }
            _ => return Err("private channel drafts cannot enter a World checkpoint".into()),
        })
    }

    pub fn publication_rule(
        &self,
        host: &FamilyHost,
    ) -> Result<Option<CampaignGovernanceBinding>, String> {
        host.ensure_confirmed()?;
        self.space.confirmed_rule(host.world())
    }

    /// An author's authorized withdrawal removes only an already public fact.
    /// Unselected facts are never promoted by a tick or a reconnect.
    pub async fn reconcile_published_retractions(&self, host: &FamilyHost) -> Result<bool, String> {
        let _gate = self.append_gate.lock().await;
        let (operations, _) = self.publishable(None).await?;
        self.space
            .apply_published_withdrawals(host, operations, None)
    }

    /// A moderator needs a recognized proposal in the campaign's own voting
    /// log. Only its proposal decisions are read; no text is copied from it.
    pub async fn reconcile_published_retractions_with_context(
        &self,
        host: &FamilyHost,
        context: &mooting::RecognitionContext,
        votes: &CampaignSpace<B>,
    ) -> Result<bool, String> {
        if votes.campaign_id() != self.space.campaign_id()
            || votes.branch_id() != self.space.branch_id()
        {
            return Err("the proposal history belongs to another campaign or branch".into());
        }
        let _gate = self.append_gate.lock().await;
        let view = votes.materialize().await.map_err(|e| e.to_string())?;
        let (operations, _) = self.publishable(None).await?;
        self.space
            .apply_published_withdrawals(host, operations, Some((&view, context)))
    }

    pub(super) async fn publishable(
        &self,
        reader: Option<&dyn IdentityProvider>,
    ) -> Result<(Vec<Operation<CampaignExt>>, bool), String> {
        let scope = self.publication_scope()?;
        let group = self
            .authors
            .group(scope)
            .ok_or("unbound publication scope")?;
        let snapshot = group.snapshot().await.map_err(|e| e.to_string())?;
        if snapshot.auth_heads.is_empty() || snapshot.pending_operations != 0 {
            return Err("the signed author group has not settled".into());
        }
        let heads = snapshot.auth_heads.clone();
        let mut can_publish = false;
        if let Some(reader) = reader {
            let root = reader.master_public_key().to_bytes();
            can_publish = author_history::can_write(&snapshot.members, root);
            if !author_gate::readers_for(snapshot).contains(&root) {
                return Err("this identity cannot read the publication scope".into());
            }
        }
        let operations = self
            .admitted_operations()
            .await
            .map_err(|e| e.to_string())?;
        let current = group.snapshot().await.map_err(|e| e.to_string())?;
        if current.pending_operations != 0 || current.auth_heads != heads {
            return Err("membership changed during publication; review the new cut".into());
        }
        Ok((operations, can_publish))
    }
}
