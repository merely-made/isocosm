//! The campaign space itself: the store-backed collaboration surface.
//!
//! Split out of `campaign_space.rs` on 2026-07-24; behavior unchanged.

use super::*;

#[derive(Debug, thiserror::Error)]
pub enum CampaignSpaceError {
    #[error("campaign operation is invalid: {0}")]
    InvalidOperation(String),
    #[error("campaign operation addresses another campaign or branch")]
    WrongSpace,
    #[error("campaign proposal is invalid: {0:?}")]
    InvalidProposal(isocosm_campaign::CampaignProposalError),
    #[error("campaign governance proposal is invalid: {0}")]
    InvalidGovernance(CampaignGovernanceError),
    #[error("campaign governance resolution is invalid: {0}")]
    InvalidGovernanceResolution(CampaignGovernanceResolutionError),
    #[error("campaign operation has no body")]
    MissingBody,
    #[error("campaign operation body is malformed")]
    MalformedBody,
    #[error("campaign store: {0}")]
    Store(#[from] StoreError),
}

/// Sign one collaboration event at an author's per-branch log position.
pub fn to_operation(
    keypair: &Ed25519Keypair,
    campaign_id: [u8; 32],
    branch_id: [u8; 32],
    event: &CampaignCollaborationEvent,
    seq_num: u32,
    backlink: Option<[u8; 32]>,
    parents: Vec<[u8; 32]>,
) -> Operation<CampaignExt> {
    let signing_key = SigningKey::from_bytes(&keypair.to_seed());
    let body_bytes = encode_cbor(event).expect("campaign events always CBOR-encode");
    let body = Body::from_bytes(&body_bytes);
    // p2panda 0.7 dropped Header.timestamp. Isocosm orders a branch by
    // seq_num + backlink + parents (a DAG), never the header clock, and the
    // event body still carries at_ms(), so nothing here is lost. Fresh-data
    // prototype: no stored operations to keep hash-stable across the bump.
    //
    // 0.7.1 then made the header's CBOR cache, size and digest private and
    // folded signing into the builder, so the struct-literal + `sign` pair has
    // no equivalent: `build` encodes, signs and caches the digest in one step,
    // and `body` sets payload_size and payload_hash. Same shape as gemot's
    // `to_operation_seed`.
    let header = Header::builder()
        .body(&body_bytes)
        .seq_num(seq_num)
        .backlink(backlink.map(Hash::from))
        .build(
            &signing_key,
            CampaignExt {
                campaign_id,
                branch_id,
                parents,
                author_attestation: None,
                author_revision: None,
            },
        );
    let hash = header.hash();
    Operation {
        hash,
        header,
        body: Some(body),
    }
}

#[cfg(feature = "campaign-p2p-net")]
pub fn campaign_author_salt(campaign: [u8; 32], branch: [u8; 32]) -> Vec<u8> {
    author_salt(campaign, branch)
}

fn author_salt(campaign: [u8; 32], branch: [u8; 32]) -> Vec<u8> {
    let hex = |id: [u8; 32]| {
        id.iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    format!(
        "isocosm/campaign-author/v1/{}/{}",
        hex(campaign),
        hex(branch)
    )
    .into_bytes()
}

pub(crate) fn stable_author(
    operation: &Operation<CampaignExt>,
) -> Result<[u8; 32], CampaignSpaceError> {
    let ext = &operation.header.extensions;
    let signer = operation.header.verifying_key.as_bytes();
    let Some(attestation) = &ext.author_attestation else {
        return Ok(*signer);
    };
    let checked = attestation
        .check(&author_salt(ext.campaign_id, ext.branch_id))
        .map_err(|error| {
            CampaignSpaceError::InvalidOperation(format!("campaign author attestation: {error:?}"))
        })?;
    if checked.derived() != signer {
        return Err(CampaignSpaceError::InvalidOperation(
            "campaign author attestation names another signer".into(),
        ));
    }
    Ok(*checked.master())
}

pub(crate) fn decode_event(
    operation: &Operation<CampaignExt>,
) -> Result<CampaignCollaborationEvent, CampaignSpaceError> {
    let body = operation
        .body
        .as_ref()
        .ok_or(CampaignSpaceError::MissingBody)?;
    decode_cbor_strict(body.to_bytes().as_slice()).map_err(|_| CampaignSpaceError::MalformedBody)
}

/// Backend-neutral campaign store suitable for murm space sync.
#[derive(Clone)]
pub struct CampaignSpace<B> {
    store: MunimentStore<B, CampaignExt>,
    campaign_id: [u8; 32],
    branch_id: [u8; 32],
    topic: [u8; 32],
}

impl<B> CampaignSpace<B>
where
    B: Backend,
{
    pub fn new(backend: B, campaign_id: [u8; 32], branch_id: [u8; 32]) -> Self {
        Self {
            store: MunimentStore::new(backend),
            campaign_id,
            branch_id,
            topic: campaign_id,
        }
    }

    pub fn campaign_id(&self) -> [u8; 32] {
        self.campaign_id
    }

    pub fn branch_id(&self) -> [u8; 32] {
        self.branch_id
    }

    #[cfg(feature = "campaign-p2p-net")]
    pub(crate) fn on_topic(mut self, topic: [u8; 32]) -> Self {
        self.topic = topic;
        self
    }

    fn log_id(&self) -> [u8; 32] {
        if self.topic == self.campaign_id {
            self.branch_id
        } else {
            self.topic
        }
    }

    /// Clone the p2panda-compatible store handle for host-composed space sync.
    pub fn sync_store(&self) -> MunimentStore<B, CampaignExt>
    where
        B: Clone,
    {
        self.store.clone()
    }

    pub async fn insert(
        &self,
        operation: &Operation<CampaignExt>,
    ) -> Result<bool, CampaignSpaceError> {
        validate_operation(operation)
            .map_err(|error| CampaignSpaceError::InvalidOperation(error.to_string()))?;
        if operation.header.extensions.campaign_id != self.campaign_id
            || operation.header.extensions.branch_id != self.branch_id
        {
            return Err(CampaignSpaceError::WrongSpace);
        }
        stable_author(operation)?;
        match decode_event(operation)? {
            CampaignCollaborationEvent::Proposed { proposal, .. } => proposal
                .validate()
                .map_err(CampaignSpaceError::InvalidProposal)?,
            CampaignCollaborationEvent::GovernanceProposed { binding, .. } => binding
                .validate()
                .map_err(CampaignSpaceError::InvalidGovernance)?,
            CampaignCollaborationEvent::GovernanceResolutionProposed { resolution, .. } => {
                resolution
                    .validate()
                    .map_err(CampaignSpaceError::InvalidGovernanceResolution)?
            }
            CampaignCollaborationEvent::FactAuthored { fact, .. }
                if fact.kind.trim().is_empty() || fact.text.trim().is_empty() =>
            {
                return Err(CampaignSpaceError::InvalidOperation(
                    "a public fact needs a kind and text".into(),
                ));
            }
            CampaignCollaborationEvent::FactRetracted { fact, .. } if fact == [0; 32] => {
                return Err(CampaignSpaceError::InvalidOperation(
                    "retraction needs a signed fact id".into(),
                ));
            }
            CampaignCollaborationEvent::DraftProposed { change, .. } => {
                change
                    .validate()
                    .map_err(CampaignSpaceError::InvalidOperation)?;
            }
            #[cfg(feature = "campaign-p2p-net")]
            CampaignCollaborationEvent::AuthorRevoked { frontier, .. } => frontier.validate()?,
            CampaignCollaborationEvent::CounterChanged { counter, delta, .. }
                if counter.trim().is_empty() || delta == 0 =>
            {
                return Err(CampaignSpaceError::InvalidOperation(
                    "counter delta needs an id and a nonzero change".into(),
                ));
            }
            _ => {}
        }

        let fresh = self
            .store
            .insert_indexed_operation(&Topic::from(self.topic), operation, &self.log_id())
            .await?;
        Ok(fresh)
    }

    pub async fn latest(
        &self,
        author: &VerifyingKey,
    ) -> Result<Option<Operation<CampaignExt>>, CampaignSpaceError> {
        Ok(self.store.get_latest_entry(author, &self.log_id()).await?)
    }

    /// Sign and persist one event. A host publishes the returned operation;
    /// space sync handles peers that were offline.
    pub async fn author(
        &self,
        keypair: &Ed25519Keypair,
        event: &CampaignCollaborationEvent,
        parents: Vec<[u8; 32]>,
    ) -> Result<Operation<CampaignExt>, CampaignSpaceError> {
        let author = SigningKey::from_bytes(&keypair.to_seed()).verifying_key();
        let (seq_num, backlink) = match self.latest(&author).await? {
            Some(previous) => (previous.header.seq_num + 1, Some(*previous.hash.as_bytes())),
            None => (0, None),
        };
        let operation = to_operation(
            keypair,
            self.campaign_id,
            self.branch_id,
            event,
            seq_num,
            backlink,
            parents,
        );
        self.insert(&operation).await?;
        Ok(operation)
    }

    #[cfg(feature = "campaign-p2p-net")]
    pub(crate) async fn prepare_as(
        &self,
        identity: std::sync::Arc<dyn personae::IdentityProvider>,
        event: &CampaignCollaborationEvent,
        parents: Vec<[u8; 32]>,
        author_revision: Option<CampaignAuthorRevision>,
    ) -> Result<Operation<CampaignExt>, CampaignSpaceError> {
        use murm_replication::{header_by, Writer};
        let invalid = |error: String| CampaignSpaceError::InvalidOperation(error);
        let salt = author_salt(self.campaign_id, self.branch_id);
        let attestation = identity
            .attest_derived_key(&salt)
            .map_err(|error| invalid(error.to_string()))?;
        let key = Writer::derived(identity, &salt).map_err(|error| invalid(error.to_string()))?;
        let writer = VerifyingKey::from_bytes(&key.public_key())
            .map_err(|error| invalid(error.to_string()))?;
        let (sequence, previous) = match self.latest(&writer).await? {
            Some(previous) => (
                previous
                    .header
                    .seq_num
                    .checked_add(1)
                    .ok_or_else(|| invalid("author log is full".into()))?,
                Some(previous.hash),
            ),
            None => (0, None),
        };
        let bytes = encode_cbor(event).map_err(|error| invalid(error.to_string()))?;
        let header = header_by(
            &key,
            Header::builder()
                .body(&bytes)
                .seq_num(sequence)
                .backlink(previous),
            CampaignExt {
                campaign_id: self.campaign_id,
                branch_id: self.branch_id,
                parents,
                author_attestation: Some(attestation),
                author_revision,
            },
        )
        .map_err(|error| invalid(error.to_string()))?;
        Ok(Operation {
            hash: header.hash(),
            header,
            body: Some(Body::from_bytes(&bytes)),
        })
    }

    pub async fn operations(&self) -> Result<Vec<Operation<CampaignExt>>, CampaignSpaceError> {
        let logs: BTreeMap<VerifyingKey, Vec<[u8; 32]>> =
            self.store.resolve(&Topic::from(self.topic)).await?;
        let mut operations = Vec::new();
        for (author, branches) in logs {
            if !branches.contains(&self.log_id()) {
                continue;
            }
            if let Some(entries) = self
                .store
                .get_log_entries(&author, &self.log_id(), None, None)
                .await?
            {
                operations.extend(entries.into_iter().map(|(operation, _)| operation));
            }
        }
        Ok(operations)
    }

    pub async fn materialize(&self) -> Result<CampaignSpaceView, CampaignSpaceError> {
        Self::materialize_from(self.operations().await?)
    }

    pub(super) fn materialize_from(
        operations: Vec<Operation<CampaignExt>>,
    ) -> Result<CampaignSpaceView, CampaignSpaceError> {
        let mut view = CampaignSpaceView::default();
        for operation in operations {
            let operation_id = *operation.hash.as_bytes();
            let author = stable_author(&operation)?;
            match decode_event(&operation)? {
                CampaignCollaborationEvent::Proposed { proposal, .. } => {
                    view.proposals.insert(
                        operation_id,
                        ProposalRecord {
                            proposal,
                            author,
                            parents: operation.header.extensions.parents,
                        },
                    );
                }
                CampaignCollaborationEvent::Endorsed { subject, .. } => {
                    view.endorsements.entry(subject).or_default().insert(author);
                }
                CampaignCollaborationEvent::GovernanceProposed { binding, .. } => {
                    view.governance_proposals.insert(
                        operation_id,
                        GovernanceProposalRecord {
                            binding,
                            author,
                            parents: operation.header.extensions.parents,
                        },
                    );
                }
                CampaignCollaborationEvent::GovernanceClaimed {
                    proposal,
                    context_hash,
                    ..
                } => {
                    view.governance_claims
                        .entry(proposal)
                        .or_default()
                        .insert(GovernanceClaim {
                            author,
                            context_hash,
                        });
                }
                CampaignCollaborationEvent::GovernanceResolutionProposed { resolution, .. } => {
                    view.governance_resolution_proposals.insert(
                        operation_id,
                        GovernanceResolutionProposalRecord {
                            resolution,
                            author,
                            parents: operation.header.extensions.parents,
                        },
                    );
                }
                CampaignCollaborationEvent::GovernanceResolutionClaimed {
                    proposal,
                    context_hash,
                    ..
                } => {
                    view.governance_resolution_claims
                        .entry(proposal)
                        .or_default()
                        .insert(GovernanceResolutionClaim {
                            author,
                            context_hash,
                        });
                }
                CampaignCollaborationEvent::RecognitionClaimed {
                    proposal,
                    resulting_head,
                    context_hash,
                    ..
                } => {
                    view.recognition_claims
                        .entry(proposal)
                        .or_default()
                        .insert(RecognitionClaim {
                            author,
                            resulting_head,
                            context_hash,
                        });
                }
                // Active text is served from its checkpoint, not this vote
                // and governance fold over the retained log.
                CampaignCollaborationEvent::FactAuthored { .. }
                | CampaignCollaborationEvent::FactRetracted { .. }
                | CampaignCollaborationEvent::DraftProposed { .. }
                | CampaignCollaborationEvent::CounterChanged { .. } => {}
                #[cfg(feature = "campaign-p2p-net")]
                CampaignCollaborationEvent::AuthorRevoked { .. } => {}
            }
        }
        Ok(view)
    }
}
