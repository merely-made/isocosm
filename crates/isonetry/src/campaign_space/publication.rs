//! Publication projects authorized working records into two public sections
//! at one World revision. The author log itself never becomes a public section.

use super::*;
use crate::family::FamilyHost;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignPublicationCut {
    pub world_revision: u64,
    pub can_publish: bool,
    pub facts: Vec<CampaignFact>,
    pub published: Vec<CampaignFact>,
    pub candidates: BTreeMap<CampaignDraftTarget, Vec<CampaignDraftCandidate>>,
    pub accepted: BTreeMap<CampaignDraftTarget, CampaignDraftCandidate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignPublishRequest {
    pub revision: u64,
    pub facts: BTreeSet<[u8; 32]>,
    pub choices: Vec<CampaignDraftResolution>,
}

impl<B: Backend> CampaignSpace<B> {
    pub(crate) fn review_publication(
        &self,
        host: &FamilyHost,
        operations: Vec<Operation<CampaignExt>>,
        can_publish: bool,
    ) -> Result<CampaignPublicationCut, String> {
        host.ensure_confirmed()?;
        let world_revision = host.revision()?;
        host.read(|_, sections| {
            let choices = self.reviewed_drafts(sections, world_revision, &operations)?;
            let prior = CampaignFactCheckpoint::from_sections(sections)?;
            let reviewed = facts::fold::<B>(
                self.campaign_id(),
                self.branch_id(),
                operations,
                prior.clone(),
                None,
            )?;
            let published = prior.map_or_else(Vec::new, |cut| cut.facts().to_vec());
            let ids: BTreeSet<_> = published.iter().map(|f| f.id).collect();
            let facts = reviewed
                .facts()
                .iter()
                .filter(|f| !ids.contains(&f.id))
                .cloned()
                .collect();
            Ok(CampaignPublicationCut {
                world_revision,
                can_publish,
                facts,
                published,
                candidates: choices.candidates,
                accepted: choices.accepted,
            })
        })?
    }

    pub(crate) fn publish_reviewed(
        &self,
        host: &FamilyHost,
        operations: Vec<Operation<CampaignExt>>,
        request: CampaignPublishRequest,
    ) -> Result<(), String> {
        host.ensure_confirmed()?;
        let world = host.world();
        let before = world.cut()?;
        if request.revision != host.revision()? {
            return Err("stale campaign publication revision".into());
        }
        if request.facts.is_empty() && request.choices.is_empty() {
            return Err("select a fact or reviewed draft to publish".into());
        }
        world.product_sections(before, |_, sections| {
            let mut next = sections.clone();
            self.prepare_choices(&mut next, request.revision, &operations, &request.choices)?;
            let prior = CampaignFactCheckpoint::from_sections(sections)?;
            let mut selected = facts::fold::<B>(
                self.campaign_id(),
                self.branch_id(),
                operations,
                prior.clone(),
                None,
            )?;
            selected.select(prior.as_ref(), &request.facts)?;
            if !request.facts.is_empty() || prior.as_ref().is_some_and(|old| *old != selected) {
                next.insert(
                    CAMPAIGN_FACT_SECTION.into(),
                    serde_json::to_vec(&selected).map_err(|e| e.to_string())?,
                );
            }
            Ok(((), next))
        })
    }

    pub(crate) fn apply_published_withdrawals(
        &self,
        host: &FamilyHost,
        operations: Vec<Operation<CampaignExt>>,
        votes: Option<(&CampaignSpaceView, &RecognitionContext)>,
    ) -> Result<bool, String> {
        host.ensure_confirmed()?;
        let world = host.world();
        let before = world.cut()?;
        let Some(prior) =
            host.read(|_, sections| CampaignFactCheckpoint::from_sections(sections))??
        else {
            return Ok(false);
        };
        let mut active = facts::fold::<B>(
            self.campaign_id(),
            self.branch_id(),
            operations,
            Some(prior.clone()),
            None,
        )?;
        active.select(Some(&prior), &BTreeSet::new())?;
        if let Some((view, context)) = votes {
            let binding = self
                .confirmed_rule(world)?
                .ok_or("confirm the campaign voting rule before moderation")?;
            if binding.moot_id != context.electorate.group_id
                || binding.campaign_policy != context.policy
            {
                return Err(
                    "the current voting context does not match the confirmed campaign rule".into(),
                );
            }
            active.moderate(view, &binding, context)?;
        }
        if active == prior {
            return Ok(false);
        }
        let bytes = serde_json::to_vec(&active).map_err(|e| e.to_string())?;
        world.product_sections(before, |_, sections| {
            let mut next = sections.clone();
            next.insert(CAMPAIGN_FACT_SECTION.into(), bytes);
            Ok((true, next))
        })
    }
}
