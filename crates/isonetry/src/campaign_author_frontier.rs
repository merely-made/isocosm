//! Recovery of acknowledged work from a revoked author. A historical
//! membership revision by itself can never authorize a newly backdated edit.

use std::collections::{BTreeMap, BTreeSet};

use gemot::moot::{MootAccessLevel, MootGroupStore, MootMembershipAction, group::wire};
use muniment::Backend;
use p2panda_core::{Hash, Operation, cbor::encode_cbor};
use serde::{Deserialize, Serialize};

use super::CampaignAuthorScope;
use crate::campaign_space::{
    CampaignCollaborationEvent, CampaignExt, CampaignSpaceError, decode_event, stable_author,
};

pub(super) const PURPOSE: &str = "isocosm-author-frontier/v1";

/// Carried by one signed author-lane operation from the persona that signed
/// the corresponding accepted Gemot removal. `heads` names the last kept
/// operation per key. `accepted` lets a late receiver validate old records
/// before insertion even when they arrive before the rest of that key's log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorRevocationFrontier {
    pub scope: CampaignAuthorScope,
    pub group: [u8; 32],
    pub group_revision: Vec<[u8; 32]>,
    pub removal: [u8; 32],
    pub author: [u8; 32],
    pub heads: Vec<([u8; 32], [u8; 32])>,
    pub accepted: BTreeSet<[u8; 32]>,
    /// Opaque leaf digests for the other scopes in the same group cutoff.
    /// Neither their addresses nor their held operation ids travel here.
    pub siblings: BTreeSet<[u8; 32]>,
}

impl AuthorRevocationFrontier {
    pub(super) fn capture(
        scope: CampaignAuthorScope,
        group: [u8; 32],
        group_revision: Vec<[u8; 32]>,
        author: [u8; 32],
        operations: &[Operation<CampaignExt>],
    ) -> Result<Self, CampaignSpaceError> {
        let mut accepted = BTreeSet::new();
        let mut latest = BTreeMap::new();
        for operation in operations {
            if stable_author(operation)? != author
                || decode_event(operation)?.revocation().is_some()
            {
                continue;
            }
            let id = *operation.hash.as_bytes();
            accepted.insert(id);
            let key = *operation.header.verifying_key.as_bytes();
            let position = operation.header.seq_num;
            let tail = latest.entry(key).or_insert((position, id));
            if position > tail.0 {
                *tail = (position, id);
            }
        }
        let heads = latest.into_iter().map(|(key, (_, id))| (key, id)).collect();
        Ok(Self {
            scope,
            group,
            group_revision,
            removal: [0; 32],
            author,
            heads,
            accepted,
            siblings: BTreeSet::new(),
        })
    }

    pub(crate) fn validate(&self) -> Result<(), CampaignSpaceError> {
        if [self.group, self.removal, self.author].contains(&[0; 32])
            || self.group_revision.is_empty()
            || self
                .group_revision
                .windows(2)
                .any(|pair| pair[0] >= pair[1])
            || self.heads.windows(2).any(|pair| pair[0].0 >= pair[1].0)
            || self.heads.iter().any(|(_, id)| !self.accepted.contains(id))
            || self.heads.is_empty() != self.accepted.is_empty()
        {
            return Err(refusal("malformed acknowledged author frontier"));
        }
        Ok(())
    }

    /// The actual signed Gemot action commits this digest. The hash of that
    /// operation cannot be in the preimage, since it includes the digest.
    pub(super) fn commitment(
        &self,
        campaign: [u8; 32],
        branch: [u8; 32],
    ) -> Result<wire::MembershipCommitment, CampaignSpaceError> {
        let leaf = self.leaf(campaign, branch)?;
        let mut leaves = self.siblings.clone();
        if !leaves.insert(leaf) {
            return Err(refusal(
                "the author frontier repeats its own scope commitment",
            ));
        }
        let bytes = encode_cbor(&(PURPOSE, "group", self.group, self.author, leaves))
            .map_err(|error| refusal(error.to_string()))?;
        Ok(wire::MembershipCommitment {
            purpose: PURPOSE.into(),
            digest: *Hash::digest(bytes).as_bytes(),
        })
    }

    pub(super) fn leaf(
        &self,
        campaign: [u8; 32],
        branch: [u8; 32],
    ) -> Result<[u8; 32], CampaignSpaceError> {
        let bytes = encode_cbor(&(
            PURPOSE,
            campaign,
            branch,
            self.scope,
            self.group,
            &self.group_revision,
            self.author,
            &self.heads,
            &self.accepted,
        ))
        .map_err(|error| refusal(error.to_string()))?;
        Ok(*Hash::digest(bytes).as_bytes())
    }

    pub(super) async fn admits_removal<B: Backend + Clone>(
        &self,
        group: &MootGroupStore<B>,
        manager: [u8; 32],
        campaign: [u8; 32],
        branch: [u8; 32],
    ) -> Result<(), CampaignSpaceError> {
        self.validate()?;
        let snapshot = group
            .snapshot()
            .await
            .map_err(|error| refusal(error.to_string()))?;
        if snapshot.group != self.group
            || snapshot.auth_heads.is_empty()
            || snapshot.pending_operations != 0
        {
            return Err(refusal(
                "the author frontier does not name this settled author group",
            ));
        }
        // Retention and even a known ancestry edge are insufficient when
        // Gemot's strong-remove resolver suppresses a membership action.
        let current = group
            .group()
            .await
            .map_err(|error| refusal(error.to_string()))?;
        if !current.accepts_evidence(&self.removal) {
            return Err(refusal(
                "the frontier's signed removal is not effective Gemot evidence",
            ));
        }
        let operation = group
            .get(&Hash::from(self.removal))
            .await
            .map_err(|error| refusal(error.to_string()))?
            .ok_or_else(|| refusal("author group is missing the signed cutoff action"))?;
        let record =
            wire::from_operation(&operation).map_err(|error| refusal(error.to_string()))?;
        let mut dependencies = record.dependencies;
        dependencies.sort_unstable();
        let signer = wire::to_group_operation(&operation)
            .map_err(|error| refusal(error.to_string()))?
            .author
            .0;
        let commitment = self.commitment(campaign, branch)?;
        if operation.header.extensions.moot_id != self.group
            || signer != manager
            || operation.header.extensions.commitment.as_ref() != Some(&commitment)
            || write_loss(&record.action) != Some(self.author)
            || self.group_revision != dependencies
        {
            return Err(refusal(
                "the frontier does not match the signed removal and its issuer",
            ));
        }
        Ok(())
    }
}

pub(super) fn write_loss(action: &MootMembershipAction) -> Option<[u8; 32]> {
    match action {
        MootMembershipAction::Remove { member }
        | MootMembershipAction::Demote {
            member,
            access: MootAccessLevel::Read | MootAccessLevel::Pull,
        } => Some(*member),
        _ => None,
    }
}

impl CampaignCollaborationEvent {
    pub(crate) fn revocation(&self) -> Option<&AuthorRevocationFrontier> {
        match self {
            Self::AuthorRevoked { frontier, .. } => Some(frontier),
            _ => None,
        }
    }
}

fn refusal(message: impl Into<String>) -> CampaignSpaceError {
    CampaignSpaceError::InvalidOperation(message.into())
}
