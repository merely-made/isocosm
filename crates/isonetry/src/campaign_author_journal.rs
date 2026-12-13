//! Local recovery for a scope's acknowledgement. Its contents are provisional
//! until an effective signed Gemot operation commits the exact preimage.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{AuthorRevocationFrontier, CampaignSyncError};

/// Local storage for a manager gathering an author cutoff. Each file holds one
/// scope's preimage; other scope lists are not part of that file.
pub struct AuthorRevocationJournal {
    directory: PathBuf,
}

const FORMAT: u16 = 1;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PreparedAuthorCut {
    format: u16,
    pub(super) campaign: [u8; 32],
    pub(super) branch: [u8; 32],
    pub(super) topic: [u8; 32],
    pub(super) manager: [u8; 32],
    pub(super) frontier: AuthorRevocationFrontier,
    pub(super) at_ms: u64,
}

impl PreparedAuthorCut {
    pub(super) fn new(
        campaign: [u8; 32],
        branch: [u8; 32],
        topic: [u8; 32],
        manager: [u8; 32],
        frontier: AuthorRevocationFrontier,
        at_ms: u64,
    ) -> Self {
        Self {
            format: FORMAT,
            campaign,
            branch,
            topic,
            manager,
            frontier,
            at_ms,
        }
    }
}

impl AuthorRevocationJournal {
    /// The operator chooses a private existing location alongside the working
    /// log. Nothing in it is shared by the play or authoring transport.
    pub fn open(directory: &Path) -> Result<Self, CampaignSyncError> {
        if !directory.is_dir() {
            return Err(failure("the author-cut journal directory does not exist"));
        }
        Ok(Self {
            directory: directory.to_path_buf(),
        })
    }

    pub(super) fn stage(&self, cut: &PreparedAuthorCut) -> Result<(), CampaignSyncError> {
        let digest = cut.frontier.commitment(cut.campaign, cut.branch)?.digest;
        let path = self.directory.join(format!(
            "{}-{}-{}.author-cut.json",
            hex(cut.topic),
            hex(digest),
            hex(cut.manager)
        ));
        let bytes = serde_json::to_vec(cut).map_err(failure)?;
        use cosmograph_host::file_save::{PublicationError, replace_durable};
        replace_durable(&path, &bytes).map_err(|error| match error {
            PublicationError::NotPublished(error) => failure(error),
            PublicationError::Uncertain(error) => failure(format!(
                "could not confirm durable publication of the author cutoff: {error}"
            )),
        })
    }

    pub(super) fn for_topic(
        &self,
        topic: [u8; 32],
    ) -> Result<Vec<PreparedAuthorCut>, CampaignSyncError> {
        let prefix = format!("{}-", hex(topic));
        let mut cuts = Vec::new();
        for entry in std::fs::read_dir(&self.directory).map_err(failure)? {
            let entry = entry.map_err(failure)?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with(&prefix) || !name.ends_with(".author-cut.json") {
                continue;
            }
            if !entry.file_type().map_err(failure)?.is_file() {
                return Err(failure("invalid author-cut recovery file"));
            }
            let bytes = std::fs::read(entry.path()).map_err(failure)?;
            let cut: PreparedAuthorCut = serde_json::from_slice(&bytes).map_err(failure)?;
            if cut.format != FORMAT || cut.topic != topic || cut.frontier.removal != [0; 32] {
                return Err(failure(
                    "author-cut recovery file belongs to a different format or lane",
                ));
            }
            cuts.push(cut);
        }
        Ok(cuts)
    }
}

fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn failure(error: impl std::fmt::Display) -> CampaignSyncError {
    CampaignSyncError::Sync(error.to_string())
}
