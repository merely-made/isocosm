//! The signed draft lane is a working log. A partition may retain an edit
//! that never made the acknowledged group cutoff; the checked view must not
//! project it or count it as an accepted delta.

use std::collections::BTreeMap;

use gemot::moot::{group::wire, MootAccessLevel, MootGroup, MootGroupStore, MootMember};
use p2panda_core::Operation;

use super::*;
use crate::campaign_space::{decode_event, stable_author};

pub(super) struct AuthorHistory {
    group: MootGroup,
    writers: Vec<MootMember>,
    cuts: BTreeMap<[u8; 32], Vec<[u8; 32]>>,
    acknowledgements: BTreeMap<[u8; 32], AuthorRevocationFrontier>,
}

impl AuthorHistory {
    pub(super) async fn load<B: Backend + Clone>(
        store: &MootGroupStore<B>,
        space: &CampaignSpace<B>,
        scope: CampaignAuthorScope,
        operations: &[Operation<CampaignExt>],
    ) -> Result<Self, CampaignSpaceError> {
        let snapshot = store.snapshot().await.map_err(unsettled)?;
        let group = store.group().await.map_err(unsettled)?;
        if snapshot.pending_operations != 0
            || snapshot.auth_heads.is_empty()
            || snapshot.auth_heads != group.auth_heads()
        {
            return Err(refused("the signed author group membership is not settled"));
        }
        let mut cuts = BTreeMap::<_, Vec<_>>::new();
        for operation in store.operations().await.map_err(unsettled)? {
            let hash = *operation.hash.as_bytes();
            // A legacy or differently tagged write loss ends the grant too.
            // Only a matching signed frontier below can preserve old drafts.
            if !group.accepts_change(&hash) {
                continue;
            }
            let record = wire::from_operation(&operation).map_err(unsettled)?;
            if let Some(author) = author_frontier::write_loss(&record.action) {
                let prior = group
                    .members_at_heads(&record.dependencies)
                    .ok_or_else(|| refused("missing membership before author change"))?;
                // Removing an already read-only member is not a second write
                // loss and must not invalidate a previously signed cutoff.
                if can_write(&prior, author) {
                    cuts.entry(author).or_default().push(hash);
                }
            }
        }
        let mut acknowledgements = BTreeMap::new();
        for operation in operations {
            let event = decode_event(operation)?;
            let Some(frontier) = event.revocation() else {
                continue;
            };
            if frontier.scope == scope
                && cuts
                    .get(&frontier.author)
                    .is_some_and(|cuts| cuts.contains(&frontier.removal))
                && frontier
                    .admits_removal(
                        store,
                        stable_author(operation)?,
                        space.campaign_id(),
                        space.branch_id(),
                    )
                    .await
                    .is_ok()
            {
                acknowledgements.insert(frontier.removal, frontier.clone());
            }
        }
        Ok(Self {
            group,
            writers: snapshot.members,
            cuts,
            acknowledgements,
        })
    }

    pub(super) fn admits(
        &self,
        topic: [u8; 32],
        operation: &Operation<CampaignExt>,
        writer: [u8; 32],
    ) -> bool {
        let Some(revision) = &operation.header.extensions.author_revision else {
            return false;
        };
        if revision.topic != topic
            || !self
                .group
                .members_at_heads(&revision.heads)
                .is_some_and(|members| can_write(&members, writer))
        {
            return false;
        }

        let mut retained = false;
        for cut in self.cuts.get(&writer).into_iter().flatten() {
            if self.group.includes_at_heads(&revision.heads, cut) {
                continue;
            }
            if !self
                .acknowledgements
                .get(cut)
                .is_some_and(|frontier| frontier.accepted.contains(operation.hash.as_bytes()))
            {
                return false;
            }
            retained = true;
        }
        retained || can_write(&self.writers, writer)
    }
}

pub(super) fn can_write(members: &[MootMember], writer: [u8; 32]) -> bool {
    members.iter().any(|member| {
        member.member == writer
            && matches!(
                member.access,
                MootAccessLevel::Write | MootAccessLevel::Manage
            )
    })
}

fn refused(message: impl Into<String>) -> CampaignSpaceError {
    CampaignSpaceError::InvalidOperation(message.into())
}

fn unsettled(error: impl std::fmt::Display) -> CampaignSpaceError {
    refused(error.to_string())
}
