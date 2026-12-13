//! The signed Gemot authority for campaign editing. Recognition claims and
//! endorsements remain independent and are evaluated by the voting policy.

use std::collections::BTreeMap;

use gemot::moot::{MootAccessLevel, MootGroupStore};
use muniment::Backend;
use p2panda_core::Operation;
use serde::{Deserialize, Serialize};

use super::{CampaignCollaborationEvent, CampaignExt, CampaignSpaceError};
use crate::campaign_space::{decode_event, stable_author};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampaignAuthorChannel {
    Proposals,
    Facts,
    Maps,
    Dialogue,
    Packs,
    Inventory,
    Counters,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampaignAuthorScope {
    Campaign,
    Branch([u8; 32]),
    Channel {
        branch: [u8; 32],
        channel: CampaignAuthorChannel,
    },
}

/// Local binding configuration, not remotely mutable campaign content. Peers
/// authenticate the selected signed group independently. A narrower explicit
/// binding takes precedence; a denied member cannot fall back to a wider one.
#[derive(Clone)]
pub struct CampaignAuthorAdmission<B> {
    campaign: [u8; 32],
    groups: BTreeMap<CampaignAuthorScope, MootGroupStore<B>>,
}

impl<B: Backend + Clone> CampaignAuthorAdmission<B> {
    pub fn new(campaign: [u8; 32]) -> Self {
        Self {
            campaign,
            groups: BTreeMap::new(),
        }
    }

    pub fn bind(
        &mut self,
        scope: CampaignAuthorScope,
        group: MootGroupStore<B>,
    ) -> Result<(), CampaignSpaceError> {
        if self.groups.contains_key(&scope) {
            return Err(refusal("authoring scope already has a group binding"));
        }
        self.groups.insert(scope, group);
        Ok(())
    }

    pub(super) async fn check(
        &self,
        operation: &Operation<CampaignExt>,
    ) -> Result<(), CampaignSpaceError> {
        let event = decode_event(operation)?;
        let scope = &operation.header.extensions;
        let author = stable_author(operation)?;
        self.authorize(scope.campaign_id, scope.branch_id, author, &event)
            .await
    }

    pub(super) async fn authorize(
        &self,
        campaign: [u8; 32],
        branch: [u8; 32],
        author: [u8; 32],
        event: &CampaignCollaborationEvent,
    ) -> Result<(), CampaignSpaceError> {
        if campaign != self.campaign {
            return Err(CampaignSpaceError::WrongSpace);
        }
        let Some(channel) = channel(event) else {
            return Ok(());
        };
        let group = self
            .effective(branch, channel)
            .and_then(|scope| self.groups.get(&scope))
            .ok_or_else(|| refusal("this authoring scope has no signed Gemot group binding"))?;
        let snapshot = group
            .snapshot()
            .await
            .map_err(|error| refusal(error.to_string()))?;
        if snapshot.auth_heads.is_empty() || snapshot.pending_operations != 0 {
            return Err(refusal("the signed author group membership is not settled"));
        }
        if !snapshot.members.iter().any(|member| {
            member.member == author
                && matches!(
                    member.access,
                    MootAccessLevel::Write | MootAccessLevel::Manage
                )
        }) {
            return Err(refusal(
                "this identity has no Write or Manage access in the signed author group",
            ));
        }
        Ok(())
    }

    pub(super) fn group(&self, scope: CampaignAuthorScope) -> Option<&MootGroupStore<B>> {
        self.groups.get(&scope)
    }

    pub(super) fn campaign(&self) -> [u8; 32] {
        self.campaign
    }

    pub(super) async fn scopes_for_group(
        &self,
        id: [u8; 32],
    ) -> Result<Vec<CampaignAuthorScope>, CampaignSpaceError> {
        let mut scopes = Vec::new();
        for (&scope, group) in &self.groups {
            if group
                .snapshot()
                .await
                .map_err(|error| refusal(error.to_string()))?
                .group
                == id
            {
                scopes.push(scope);
            }
        }
        Ok(scopes)
    }

    fn effective(
        &self,
        branch: [u8; 32],
        channel: CampaignAuthorChannel,
    ) -> Option<CampaignAuthorScope> {
        [
            CampaignAuthorScope::Channel { branch, channel },
            CampaignAuthorScope::Branch(branch),
            CampaignAuthorScope::Campaign,
        ]
        .into_iter()
        .find(|scope| self.groups.contains_key(scope))
    }

    pub(super) fn serves(
        &self,
        scope: CampaignAuthorScope,
        branch: [u8; 32],
        event: &CampaignCollaborationEvent,
    ) -> bool {
        if let Some(frontier) = event.revocation() {
            return frontier.scope == scope;
        }
        channel(event).and_then(|channel| self.effective(branch, channel)) == Some(scope)
    }
}

fn channel(event: &CampaignCollaborationEvent) -> Option<CampaignAuthorChannel> {
    use crate::campaign_space::CampaignDraftChange as Draft;
    use CampaignAuthorChannel as Channel;
    use CampaignCollaborationEvent as Event;

    Some(match event {
        Event::Proposed { .. } => Channel::Proposals,
        Event::FactAuthored { .. } | Event::FactRetracted { .. } => Channel::Facts,
        Event::DraftProposed { change, .. } => match change {
            Draft::MapCell { .. } => Channel::Maps,
            Draft::DialogueOrder { .. } => Channel::Dialogue,
            Draft::PackRecord { .. } => Channel::Packs,
            Draft::InventoryField { .. } | Draft::EquipmentSlot { .. } => Channel::Inventory,
        },
        Event::CounterChanged { .. } => Channel::Counters,
        Event::AuthorRevoked { .. }
        | Event::Endorsed { .. }
        | Event::RecognitionClaimed { .. }
        | Event::GovernanceProposed { .. }
        | Event::GovernanceClaimed { .. }
        | Event::GovernanceResolutionProposed { .. }
        | Event::GovernanceResolutionClaimed { .. } => return None,
    })
}

fn refusal(message: impl Into<String>) -> CampaignSpaceError {
    CampaignSpaceError::InvalidOperation(message.into())
}
