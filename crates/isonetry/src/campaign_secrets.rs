//! A campaign-private channel freezes its audience from Gemot's signed group
//! membership. The electorate used to recognize proposals is a separate record.

use std::collections::BTreeSet;

use gemot::moot::{MootAccessLevel, MootGroupSnapshot, MootGroupStore, MootGroupStoreError};
use muniment::Backend;
use serde::{Deserialize, Serialize};

/// Private capability metadata. This is not a public operation or a delivery
/// lane. Keep it with the channel's private data, not with the campaign log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampaignSecretMembership {
    campaign_id: [u8; 32],
    channel: String,
    group: [u8; 32],
    readers: BTreeSet<[u8; 32]>,
    auth_heads: BTreeSet<[u8; 32]>,
}

impl CampaignSecretMembership {
    /// The Gemot group store to open when restoring this channel's private metadata.
    pub const fn group_id(&self) -> [u8; 32] {
        self.group
    }

    /// Bind a campaign channel to its selected group and freeze its readers
    /// at the store's verified signed frontier.
    pub async fn capture<B: Backend + Clone>(
        campaign_id: [u8; 32],
        channel: String,
        group: &MootGroupStore<B>,
    ) -> Result<Self, CampaignSecretMembershipError> {
        let snapshot = group.snapshot().await?;
        if campaign_id == [0; 32] || channel.trim().is_empty() || snapshot.group == [0; 32] {
            return Err(CampaignSecretMembershipError::InvalidChannel);
        }
        let group = snapshot.group;
        let (readers, auth_heads) = audience(snapshot)?;
        if readers.is_empty() {
            return Err(CampaignSecretMembershipError::EmptyAudience);
        }
        Ok(Self {
            campaign_id,
            channel,
            group,
            readers,
            auth_heads,
        })
    }

    /// Check a disclosure to an authenticated Personae root. A projection
    /// seat, transport key or replica grant is not proof of that root's
    /// membership. If the signed group cut changed, require the owner to
    /// freeze a new audience rather than automatically admitting new readers.
    pub async fn authorize_disclosure<B: Backend + Clone>(
        &self,
        campaign_id: [u8; 32],
        channel: &str,
        recipient_root: [u8; 32],
        group: &MootGroupStore<B>,
    ) -> Result<(), CampaignSecretMembershipError> {
        if campaign_id != self.campaign_id || channel != self.channel {
            return Err(CampaignSecretMembershipError::WrongChannel);
        }
        let snapshot = group.snapshot().await?;
        if snapshot.group != self.group {
            return Err(CampaignSecretMembershipError::WrongGroup);
        }
        let (readers, auth_heads) = audience(snapshot)?;
        if auth_heads != self.auth_heads || readers != self.readers {
            return Err(CampaignSecretMembershipError::StaleAudience);
        }
        if !readers.contains(&recipient_root) {
            return Err(CampaignSecretMembershipError::ReaderNotAdmitted);
        }
        Ok(())
    }
}

fn audience(
    snapshot: MootGroupSnapshot,
) -> Result<(BTreeSet<[u8; 32]>, BTreeSet<[u8; 32]>), CampaignSecretMembershipError> {
    if snapshot.auth_heads.is_empty() || snapshot.pending_operations != 0 {
        return Err(CampaignSecretMembershipError::UnsettledMembership);
    }
    let readers = snapshot
        .members
        .into_iter()
        .filter_map(|member| match member.access {
            MootAccessLevel::Read | MootAccessLevel::Write | MootAccessLevel::Manage => {
                Some(member.member)
            },
            MootAccessLevel::Pull => None,
        })
        .collect();
    Ok((readers, snapshot.auth_heads.into_iter().collect()))
}

#[derive(Debug, thiserror::Error)]
pub enum CampaignSecretMembershipError {
    #[error("invalid campaign, channel or Gemot group identifier")]
    InvalidChannel,
    #[error("the secret is bound to another campaign or channel")]
    WrongChannel,
    #[error("the secret channel is bound to another Gemot group")]
    WrongGroup,
    #[error("the signed group membership is not settled")]
    UnsettledMembership,
    #[error("the Gemot group has no admitted readers")]
    EmptyAudience,
    #[error("Gemot membership has changed since this audience was frozen")]
    StaleAudience,
    #[error("this identity is not an admitted reader of the secret channel")]
    ReaderNotAdmitted,
    #[error(transparent)]
    Group(#[from] MootGroupStoreError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use gemot::moot::{MootMember, MootMembershipAction};
    use muniment::MemoryBackend;
    use personae::Ed25519Keypair;

    const CAMPAIGN: [u8; 32] = [0xca; 32];
    const GROUP: [u8; 32] = [0xcb; 32];
    const CHANNEL: &str = "campaign-secrets";
    const FOUNDER: [u8; 32] = [1; 32];
    const READER: [u8; 32] = [2; 32];
    const PULL: [u8; 32] = [3; 32];

    async fn signed_group(id: [u8; 32]) -> MootGroupStore<MemoryBackend> {
        let group = MootGroupStore::in_memory(id);
        let founder = Ed25519Keypair::from_seed(FOUNDER).public_key().to_bytes();
        group
            .author_seed(
                FOUNDER,
                MootMembershipAction::Create {
                    initial_members: vec![
                        MootMember {
                            member: founder,
                            access: MootAccessLevel::Manage,
                        },
                        MootMember {
                            member: READER,
                            access: MootAccessLevel::Read,
                        },
                        MootMember {
                            member: PULL,
                            access: MootAccessLevel::Pull,
                        },
                    ],
                },
            )
            .await
            .unwrap();
        group
    }

    #[test]
    fn an_unresolved_membership_dependency_blocks_disclosure_but_a_rejected_action_does_not() {
        use gemot::moot::{MootMembershipRecord, group::wire::to_operation_seed};

        pollster::block_on(async {
            let group = signed_group(GROUP).await;
            let audience = CampaignSecretMembership::capture(CAMPAIGN, CHANNEL.into(), &group)
                .await
                .unwrap();
            let head = group.snapshot().await.unwrap().auth_heads;
            let source = MootGroupStore::in_memory(GROUP);
            for operation in group.operations().await.unwrap() {
                assert!(source.accept(&operation).await.unwrap());
            }
            let unauthorized = to_operation_seed(
                [4; 32],
                GROUP,
                &MootMembershipRecord {
                    action: MootMembershipAction::Remove { member: READER },
                    dependencies: head.clone(),
                    author_attestation: None,
                },
                0,
                None,
            );
            assert!(group.accept(&unauthorized).await.unwrap());
            let rejected = group.snapshot().await.unwrap();
            assert_eq!(
                (rejected.rejected_operations, rejected.pending_operations),
                (1, 0)
            );
            audience
                .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                .await
                .unwrap();

            let manager_seed = [5; 32];
            let manager = Ed25519Keypair::from_seed(manager_seed)
                .public_key()
                .to_bytes();
            let missing = source
                .author_seed(
                    FOUNDER,
                    MootMembershipAction::Add {
                        member: manager,
                        access: MootAccessLevel::Manage,
                    },
                )
                .await
                .unwrap();
            let remove = source
                .author_seed(
                    manager_seed,
                    MootMembershipAction::Remove { member: READER },
                )
                .await
                .unwrap();
            assert!(group.accept(&remove).await.unwrap());
            let partial = group.snapshot().await.unwrap();
            assert_eq!(partial.auth_heads, head);
            assert_eq!(partial.pending_operations, 1);
            assert!(partial.members.iter().any(|member| member.member == READER));
            assert!(matches!(
                audience
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                    .await,
                Err(CampaignSecretMembershipError::UnsettledMembership)
            ));
            assert!(matches!(
                CampaignSecretMembership::capture(CAMPAIGN, CHANNEL.into(), &group).await,
                Err(CampaignSecretMembershipError::UnsettledMembership)
            ));

            assert!(group.accept(&missing).await.unwrap());
            assert_eq!(group.snapshot().await.unwrap().pending_operations, 0);
            assert!(matches!(
                audience
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                    .await,
                Err(CampaignSecretMembershipError::StaleAudience)
            ));
        });
    }

    #[test]
    fn freezes_the_group_and_signed_reader_revision_and_checks_each_disclosure() {
        pollster::block_on(async {
            let group = signed_group(GROUP).await;
            let audience = CampaignSecretMembership::capture(CAMPAIGN, CHANNEL.into(), &group)
                .await
                .unwrap();
            let bytes = serde_json::to_vec(&audience).unwrap();
            let audience: CampaignSecretMembership = serde_json::from_slice(&bytes).unwrap();
            assert!(
                audience
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                    .await
                    .is_ok()
            );
            assert!(matches!(
                audience
                    .authorize_disclosure(CAMPAIGN, CHANNEL, PULL, &group)
                    .await,
                Err(CampaignSecretMembershipError::ReaderNotAdmitted)
            ));
            assert!(matches!(
                audience
                    .authorize_disclosure(CAMPAIGN, "another-channel", READER, &group)
                    .await,
                Err(CampaignSecretMembershipError::WrongChannel)
            ));
            let other = signed_group([0xcc; 32]).await;
            assert!(matches!(
                audience
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &other)
                    .await,
                Err(CampaignSecretMembershipError::WrongGroup)
            ));

            // A signed change to Pull-only membership does not change readers,
            // but it still invalidates the frozen signed revision.
            group
                .author_seed(FOUNDER, MootMembershipAction::Remove { member: PULL })
                .await
                .unwrap();
            assert!(matches!(
                audience
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                    .await,
                Err(CampaignSecretMembershipError::StaleAudience)
            ));
            let updated = CampaignSecretMembership::capture(CAMPAIGN, CHANNEL.into(), &group)
                .await
                .unwrap();
            group
                .author_seed(FOUNDER, MootMembershipAction::Remove { member: READER })
                .await
                .unwrap();
            assert!(matches!(
                updated
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                    .await,
                Err(CampaignSecretMembershipError::StaleAudience)
            ));
            let updated = CampaignSecretMembership::capture(CAMPAIGN, CHANNEL.into(), &group)
                .await
                .unwrap();
            assert!(matches!(
                updated
                    .authorize_disclosure(CAMPAIGN, CHANNEL, READER, &group)
                    .await,
                Err(CampaignSecretMembershipError::ReaderNotAdmitted)
            ));
        });
    }
}
