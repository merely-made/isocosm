use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gemot::moot::MootStoreFile;
use isonetry::{
    campaign_space::{CampaignGovernanceBinding, CampaignSpace},
    family::FamilyHost,
};
use mooting::RecognitionPolicy;
use muniment::RedbBackend;
use serde::Deserialize;

use super::communities::recognised;
use super::{AuthoringPort, id, now_ms};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RecognitionFiles {
    pub(super) moot_store: PathBuf,
    pub(super) proposal_log: PathBuf,
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum ReviewedRule {
    Founding {
        moot: String,
        campaign_policy: RecognitionPolicy,
    },
    Binding {
        moot: String,
        proposal: String,
        revision: u64,
        admission_policy: RecognitionPolicy,
        campaign_policy: RecognitionPolicy,
    },
}

impl ReviewedRule {
    pub(super) fn read(path: &Path) -> Result<Self, String> {
        let file = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        toml::from_str(&file).map_err(|error| error.to_string())
    }
}

impl AuthoringPort {
    fn vote_stores(&mut self) -> Result<&(MootStoreFile, CampaignSpace<RedbBackend>), String> {
        if self.recognition.is_none() {
            let files = self
                .recognition_files
                .as_ref()
                .ok_or("No voting Moot or proposal store is configured.")?;
            if !files.moot_store.is_file() || !files.proposal_log.is_file() {
                return Err("Recognition requires both existing Moot and proposal stores.".into());
            }
            let moot =
                MootStoreFile::at_path(&files.moot_store).map_err(|error| error.to_string())?;
            let backend =
                RedbBackend::open(&files.proposal_log).map_err(|error| error.to_string())?;
            self.recognition = Some((
                moot,
                CampaignSpace::new(backend, self.campaign, self.branch),
            ));
        }
        self.recognition
            .as_ref()
            .ok_or_else(|| "The voting stores are unavailable.".into())
    }

    pub(super) async fn confirm_reviewed_rule(
        &mut self,
        host: &FamilyHost,
        founded_here: bool,
        review: ReviewedRule,
    ) -> Result<(), String> {
        let cut = self.session.publication_cut(&*self.signer, host).await?;
        if !cut.can_publish {
            return Err("This window cannot confirm the campaign rule.".into());
        }
        match review {
            ReviewedRule::Founding {
                moot,
                campaign_policy,
            } => {
                if !founded_here {
                    return Err(
                        "A founding rule can only be confirmed when creating a new table ledger."
                            .into(),
                    );
                }
                self.session.confirm_founding_rule(
                    host,
                    cut.world_revision,
                    CampaignGovernanceBinding {
                        moot_id: id(&moot)?,
                        campaign_policy,
                    },
                )
            }
            ReviewedRule::Binding {
                moot,
                proposal,
                revision,
                admission_policy,
                campaign_policy,
            } => {
                let moot_id = id(&moot)?;
                let proposal = id(&proposal)?;
                let (moot, votes) = self.vote_stores()?;
                let roster = moot
                    .roster(moot_id)
                    .await
                    .map_err(|error| error.to_string())?;
                let context = roster.recognition_context(moot_id, admission_policy);
                votes
                    .confirm_moot_binding(host, revision, proposal, &campaign_policy, &context)
                    .await
            }
        }
    }

    pub(super) async fn reconcile_recognized(&mut self, host: &FamilyHost) -> Result<(), String> {
        if self.recognition_files.is_none() {
            return Ok(());
        }
        let Some(rule) = self.session.publication_rule(host)? else {
            return Err("This campaign has no confirmed recognition rule.".into());
        };
        self.vote_stores()?;
        let (moot, votes) = self
            .recognition
            .as_ref()
            .ok_or("The voting stores are unavailable.")?;
        let roster = moot
            .roster(rule.moot_id)
            .await
            .map_err(|error| error.to_string())?;
        let now = Instant::now();
        let due = self.next_listing.is_none_or(|next| next <= now);
        if let Some(list) = self.communities.as_mut().filter(|_| due) {
            self.next_listing = Some(now + Duration::from_secs(5));
            let mut authors = Vec::new();
            if let Some((_, group)) = self.groups.iter().find(|(id, _)| *id == rule.moot_id) {
                let group = group.group().await.map_err(|error| error.to_string())?;
                authors = group.member_snapshots();
            }
            let root = self.signer.master_public_key().to_bytes();
            if let Some(note) = recognised(rule.moot_id, root, &roster, &authors, now_ms()) {
                list.tell(note);
            }
        }
        let context = roster.recognition_context(rule.moot_id, rule.campaign_policy);
        self.session
            .reconcile_published_retractions_with_context(host, &context, votes)
            .await?;
        Ok(())
    }
}
