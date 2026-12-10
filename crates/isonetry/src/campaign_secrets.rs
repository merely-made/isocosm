//! Campaign secret audiences bound to channel membership.
//!
//! Secret bodies stay out of the public campaign and tactical logs. This
//! module records which channel audience may receive them, freezing the
//! membership projection its caller supplies by its membership revision. What
//! supplies that projection now that Murm's cabals are gone is an open
//! question (`design_docs/2026-10-28_session_network_plan.md`, Questions for
//! Mark).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// A frozen Murm audience for one campaign-private channel.
///
/// This record is private capability metadata. Do not publish it into the
/// public campaign space: the cabal id is its gossip routing topic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignSecretMembership {
    pub campaign_id: [u8; 32],
    pub cabal_id: [u8; 32],
    pub channel: String,
    /// Per-cabal author keys currently admitted to this secret channel.
    pub members: BTreeSet<[u8; 32]>,
    /// Murm's commitment to the latest signed membership state per author.
    pub membership_revision: [u8; 32],
}

impl CampaignSecretMembership {
    /// Freeze a channel's membership projection for campaign use.
    pub fn capture(
        campaign_id: [u8; 32],
        cabal_id: [u8; 32],
        channel: String,
        members: BTreeSet<[u8; 32]>,
        membership_revision: [u8; 32],
    ) -> Result<Self, CampaignSecretMembershipError> {
        let binding = Self {
            campaign_id,
            cabal_id,
            channel,
            members,
            membership_revision,
        };
        binding.validate()?;
        Ok(binding)
    }

    pub fn validate(&self) -> Result<(), CampaignSecretMembershipError> {
        if self.campaign_id == [0; 32] {
            return Err(CampaignSecretMembershipError::MissingCampaign);
        }
        if self.cabal_id == [0; 32] {
            return Err(CampaignSecretMembershipError::MissingCabal);
        }
        if self.channel.is_empty() {
            return Err(CampaignSecretMembershipError::MissingChannel);
        }
        if self.members.is_empty() {
            return Err(CampaignSecretMembershipError::EmptyAudience);
        }
        if self.members.contains(&[0; 32]) {
            return Err(CampaignSecretMembershipError::MissingMember);
        }
        Ok(())
    }

    /// Check that a newly read membership projection is exactly the frozen
    /// audience.
    pub fn verify_current(
        &self,
        channel: &str,
        members: &BTreeSet<[u8; 32]>,
        membership_revision: &[u8; 32],
    ) -> Result<(), CampaignSecretMembershipError> {
        self.validate()?;
        if channel != self.channel
            || *membership_revision != self.membership_revision
            || *members != self.members
        {
            return Err(CampaignSecretMembershipError::StaleAudience);
        }
        Ok(())
    }

    pub fn contains(&self, author: &[u8; 32]) -> bool {
        self.members.contains(author)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CampaignSecretMembershipError {
    #[error("campaign secret membership has no campaign id")]
    MissingCampaign,
    #[error("campaign secret membership has no Murm cabal id")]
    MissingCabal,
    #[error("campaign secret membership has no Murm channel")]
    MissingChannel,
    #[error("campaign secret membership has no members")]
    EmptyAudience,
    #[error("campaign secret membership contains an empty author key")]
    MissingMember,
    #[error("Murm secret membership has changed since this audience was frozen")]
    StaleAudience,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_secret_audience_freezes_murm_membership_revision() {
        let channel = "campaign-secrets";
        let members = BTreeSet::from([[1; 32], [2; 32]]);
        let binding = CampaignSecretMembership::capture(
            [0xca; 32],
            [0xcb; 32],
            channel.to_owned(),
            members.clone(),
            [9; 32],
        )
        .unwrap();
        assert!(binding.contains(&[1; 32]));
        binding.verify_current(channel, &members, &[9; 32]).unwrap();

        assert_eq!(
            binding.verify_current(channel, &BTreeSet::from([[2; 32]]), &[10; 32]),
            Err(CampaignSecretMembershipError::StaleAudience)
        );
    }

    #[test]
    fn campaign_secret_audience_cannot_be_empty() {
        assert_eq!(
            CampaignSecretMembership::capture(
                [0xca; 32],
                [0xcb; 32],
                "campaign-secrets".to_owned(),
                BTreeSet::new(),
                [9; 32],
            ),
            Err(CampaignSecretMembershipError::EmptyAudience)
        );
    }
}
