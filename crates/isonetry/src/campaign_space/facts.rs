//! Compacted collaborative facts. A signed working log remains available
//! under its retention policy; only a host-accepted active baseline is read
//! from a campaign checkpoint. Native world history is outside this fold.

use cosmograph_host::save::WorldSave;
#[cfg(any(test, feature = "campaign-p2p-net"))]
use isocosm_campaign::CampaignProposalMode;
use isocosm_campaign::WorldFact;

use super::*;
#[cfg(test)]
use crate::family::FamilyHost;

pub const CAMPAIGN_FACT_SECTION: &str = "isocosm/collaborative-facts";
const FORMAT: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampaignFact {
    pub id: [u8; 32],
    pub author: [u8; 32],
    pub fact: WorldFact,
}

/// A compact accepted baseline for one campaign branch. Tombstones contain
/// only signed fact identifiers, never the withdrawn text. Checkpoint
/// authority is the enclosing World record, not a local recomputed digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampaignFactCheckpoint {
    format: u16,
    campaign: [u8; 32],
    branch: [u8; 32],
    facts: Vec<CampaignFact>,
    tombstones: BTreeSet<[u8; 32]>,
}

impl CampaignFactCheckpoint {
    pub fn from_save(save: &WorldSave) -> Result<Option<Self>, String> {
        Self::from_sections(&save.sections)
    }

    /// Read only the accepted public facts at the caller's sampled table cut.
    pub fn from_sections(sections: &BTreeMap<String, Vec<u8>>) -> Result<Option<Self>, String> {
        sections
            .get(CAMPAIGN_FACT_SECTION)
            .map(|bytes| Self::decode(bytes))
            .transpose()
    }

    // Selected facts and already-public facts only. Never copy a private
    // draft's existence into the public tombstone set.
    #[cfg(feature = "campaign-p2p-net")]
    pub(super) fn select(
        &mut self,
        prior: Option<&Self>,
        selected: &BTreeSet<[u8; 32]>,
    ) -> Result<(), String> {
        let mut public = BTreeSet::new();
        if let Some(prior) = prior {
            public.extend(prior.facts.iter().map(|f| f.id));
            public.extend(prior.tombstones.iter().copied());
        }
        let available: BTreeSet<_> = self.facts.iter().map(|f| f.id).collect();
        if !selected.is_disjoint(&public) || !selected.is_subset(&available) {
            return Err("a selected fact was withdrawn, already published or not admitted".into());
        }
        self.facts
            .retain(|f| public.contains(&f.id) || selected.contains(&f.id));
        self.tombstones.retain(|id| public.contains(id));
        Ok(())
    }

    #[cfg(any(test, feature = "campaign-p2p-net"))]
    pub(super) fn moderate(
        &mut self,
        view: &CampaignSpaceView,
        binding: &CampaignGovernanceBinding,
        context: &RecognitionContext,
    ) -> Result<(), String> {
        for (proposal, record) in &view.proposals {
            let CampaignProposalMode::RetractFact { fact } = record.proposal.mode else {
                continue;
            };
            if self.facts.iter().any(|entry| entry.id == fact)
                && view
                    .recognition_status(*proposal, binding, context)
                    .map_err(|error| error.to_string())?
                    .is_some_and(|status| status.applicable_heads.len() == 1)
            {
                self.tombstones.insert(fact);
            }
        }
        self.facts
            .retain(|fact| !self.tombstones.contains(&fact.id));
        Ok(())
    }

    pub fn facts(&self) -> &[CampaignFact] {
        &self.facts
    }

    pub fn digest(&self) -> String {
        cosmograph::digest(self)
    }

    pub fn is_retracted(&self, id: &[u8; 32]) -> bool {
        self.tombstones.contains(id)
    }

    fn decode(bytes: &[u8]) -> Result<Self, String> {
        let checkpoint: Self = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
        if checkpoint.format != FORMAT {
            return Err("unsupported collaborative fact checkpoint format".into());
        }
        if checkpoint
            .facts
            .windows(2)
            .any(|pair| pair[0].id >= pair[1].id)
            || checkpoint
                .facts
                .iter()
                .any(|fact| checkpoint.is_retracted(&fact.id))
        {
            return Err("invalid collaborative fact checkpoint index".into());
        }
        Ok(checkpoint)
    }
}

#[cfg(test)]
impl<B: Backend> CampaignSpace<B> {
    /// Publish the new active fact baseline through the existing sole writer.
    /// The trusted campaign owner supplies its recognition context when it
    /// evaluates moderation. This may neither change native history nor
    /// disclose a private channel. Old working-log records are untouched.
    pub async fn publish_fact_checkpoint(
        &self,
        host: &FamilyHost,
        recognition: Option<(&CampaignGovernanceBinding, &RecognitionContext)>,
    ) -> Result<CampaignFactCheckpoint, String> {
        host.ensure_confirmed()?;
        let operations = self.operations().await.map_err(|error| error.to_string())?;
        let world = host.world();
        let before = world.cut()?;
        if let Some((binding, context)) = recognition {
            let confirmed = self.confirmed_rule(world)?.ok_or(
                "confirm the campaign's recognition rule before moderating another author's facts",
            )?;
            if &confirmed != binding
                || context.electorate.group_id != confirmed.moot_id
                || context.policy != confirmed.campaign_policy
            {
                return Err("fact moderation does not match the campaign's confirmed rule".into());
            }
        }
        world.product_sections(before, |_, sections| {
            let prior = sections
                .get(CAMPAIGN_FACT_SECTION)
                .map(|bytes| CampaignFactCheckpoint::decode(bytes))
                .transpose()?;
            let campaign = self.campaign_id();
            let branch = self.branch_id();
            let checkpoint = fold::<B>(campaign, branch, operations, prior, recognition)?;
            let bytes = serde_json::to_vec(&checkpoint).map_err(|error| error.to_string())?;
            let mut next = sections.clone();
            next.insert(CAMPAIGN_FACT_SECTION.into(), bytes);
            Ok((checkpoint, next))
        })
    }
}

#[cfg(any(test, feature = "campaign-p2p-net"))]
pub(super) fn fold<B: Backend>(
    campaign: [u8; 32],
    branch: [u8; 32],
    operations: Vec<Operation<CampaignExt>>,
    prior: Option<CampaignFactCheckpoint>,
    recognition: Option<(&CampaignGovernanceBinding, &RecognitionContext)>,
) -> Result<CampaignFactCheckpoint, String> {
    let mut checkpoint = prior.unwrap_or_else(|| CampaignFactCheckpoint {
        format: FORMAT,
        campaign,
        branch,
        facts: Vec::new(),
        tombstones: BTreeSet::new(),
    });
    if checkpoint.campaign != campaign || checkpoint.branch != branch {
        return Err("collaborative fact checkpoint belongs to another campaign or branch".into());
    }
    let mut facts: BTreeMap<_, _> = std::mem::take(&mut checkpoint.facts)
        .into_iter()
        .map(|fact| (fact.id, fact))
        .collect();
    let mut withdrawals = BTreeSet::new();
    for operation in &operations {
        let author = space::stable_author(operation).map_err(|error| error.to_string())?;
        match space::decode_event(operation).map_err(|error| error.to_string())? {
            CampaignCollaborationEvent::FactAuthored { fact, .. } => {
                let id = *operation.hash.as_bytes();
                if !checkpoint.is_retracted(&id) {
                    facts.insert(id, CampaignFact { id, author, fact });
                }
            }
            CampaignCollaborationEvent::FactRetracted { fact, .. } => {
                withdrawals.insert((fact, author));
            }
            _ => {}
        }
    }
    for (fact, author) in withdrawals {
        if facts
            .get(&fact)
            .is_some_and(|record| record.author == author)
        {
            checkpoint.tombstones.insert(fact);
        }
    }
    checkpoint.facts = facts
        .into_values()
        .filter(|fact| !checkpoint.is_retracted(&fact.id))
        .collect();
    if let Some((binding, context)) = recognition {
        let view =
            CampaignSpace::<B>::materialize_from(operations).map_err(|error| error.to_string())?;
        checkpoint.moderate(&view, binding, context)?;
    }
    Ok(checkpoint)
}

#[cfg(test)]
#[path = "fact_tests.rs"]
mod tests;
