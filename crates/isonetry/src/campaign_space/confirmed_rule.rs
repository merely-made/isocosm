//! An accepted campaign rule is an explicit authoring decision at the sole
//! host, not a default supplied by a pack, a Moot, or its membership.

use cosmograph_host::world::World;

use super::*;
use crate::family::FamilyHost;

pub const CAMPAIGN_RULE_SECTION: &str = "isocosm/confirmed-campaign-rule";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmedRule {
    campaign: [u8; 32],
    branch: [u8; 32],
    binding: CampaignGovernanceBinding,
    proposal: Option<[u8; 32]>,
}

impl<B: Backend> CampaignSpace<B> {
    /// Install the campaign's actual choice while founding. There is no
    /// implicit default: the founding caller must supply a validated rule.
    pub fn confirm_founding_rule(
        &self,
        host: &FamilyHost,
        revision: u64,
        selection: CampaignGovernanceBinding,
    ) -> Result<(), String> {
        self.install_initial_rule(host, revision, selection, None)
    }

    /// Confirm a recognized association to its exact selected rule. A
    /// simultaneous recognized binding remains an explicit governance conflict.
    pub async fn confirm_moot_binding(
        &self,
        host: &FamilyHost,
        revision: u64,
        proposal: [u8; 32],
        selection: &RecognitionPolicy,
        admission: &RecognitionContext,
    ) -> Result<(), String> {
        let view = self
            .materialize()
            .await
            .map_err(|error| error.to_string())?;
        let selected = view
            .governance_admission_status(proposal, admission)
            .map_err(|error| error.to_string())?
            .filter(|status| {
                status.is_bound && &status.proposal.binding.campaign_policy == selection
            })
            .ok_or("the Moot has not recognized this exact campaign association and rule")?;
        for (other, record) in &view.governance_proposals {
            if *other != proposal
                && record.binding.moot_id == admission.electorate.group_id
                && view
                    .governance_admission_status(*other, admission)
                    .map_err(|error| error.to_string())?
                    .is_some_and(|status| {
                        status.is_bound && status.proposal.binding != selected.proposal.binding
                    })
            {
                return Err("resolve competing recognized campaign bindings first".into());
            }
        }
        self.install_initial_rule(host, revision, selected.proposal.binding, Some(proposal))
    }

    pub fn confirmed_rule(
        &self,
        world: &World,
    ) -> Result<Option<CampaignGovernanceBinding>, String> {
        world
            .section(CAMPAIGN_RULE_SECTION)?
            .map(|bytes| {
                let saved: ConfirmedRule =
                    serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
                if saved.campaign != self.campaign_id() || saved.branch != self.branch_id() {
                    return Err("the campaign rule is bound to another campaign or branch".into());
                }
                saved
                    .binding
                    .validate()
                    .map_err(|error| error.to_string())?;
                Ok(saved.binding)
            })
            .transpose()
    }

    fn install_initial_rule(
        &self,
        host: &FamilyHost,
        revision: u64,
        binding: CampaignGovernanceBinding,
        proposal: Option<[u8; 32]>,
    ) -> Result<(), String> {
        binding.validate().map_err(|error| error.to_string())?;
        host.ensure_confirmed()?;
        let world = host.world();
        let before = world.cut()?;
        if host.revision()? != revision {
            return Err("stale campaign rule confirmation".into());
        }
        let rule = ConfirmedRule {
            campaign: self.campaign_id(),
            branch: self.branch_id(),
            binding,
            proposal,
        };
        let bytes = serde_json::to_vec(&rule).map_err(|error| error.to_string())?;
        world.product_sections(before, |_, sections| {
            if sections
                .get(CAMPAIGN_RULE_SECTION)
                .is_some_and(|prior| prior != &bytes)
            {
                return Err(
                    "this campaign already has a confirmed rule; use governed policy change".into(),
                );
            }
            let mut next = sections.clone();
            next.insert(CAMPAIGN_RULE_SECTION.into(), bytes);
            Ok(((), next))
        })
    }
}
