//! Host composition of campaign storage with murm space sync.

use muniment::Backend;
use murm_replication::{DropRecord, JoinError, lane_id};
use murm_sync::{IrohOverlay, JoinedSpace, SyncHooksList, SyncStatus};
use p2panda_core::{Operation, Topic};
#[cfg(test)]
use personae::Ed25519Keypair;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use crate::campaign_space::{
    CampaignAuthorRevision, CampaignCollaborationEvent, CampaignExt, CampaignSpace,
    CampaignSpaceError,
};

#[path = "campaign_author_admission.rs"]
mod author_admission;
pub use author_admission::{CampaignAuthorAdmission, CampaignAuthorChannel, CampaignAuthorScope};
#[path = "campaign_author_frontier.rs"]
mod author_frontier;
#[path = "campaign_author_gate.rs"]
mod author_gate;
pub use author_frontier::AuthorRevocationFrontier;
#[path = "campaign_author_journal.rs"]
mod author_journal;
pub use author_journal::AuthorRevocationJournal;
#[path = "campaign_author_history.rs"]
mod author_history;
#[path = "campaign_publication.rs"]
mod publication;
#[path = "campaign_revocation.rs"]
mod revocation;

/// The campaign lane's kind, scoped to the campaign id by [`lane_id`].
pub const CAMPAIGN_LANE: &str = "isocosm/campaign/v1";

/// A signed working record for an admitted draft view, not an accepted live
/// world action.
#[derive(Clone, Debug, serde::Serialize)]
pub struct ScopedAuthorRecord {
    pub id: [u8; 32],
    pub author: [u8; 32],
    pub event: CampaignCollaborationEvent,
}

#[derive(Debug, thiserror::Error)]
pub enum CampaignSyncError {
    #[error("campaign sync: {0}")]
    Sync(String),
    #[error(transparent)]
    Campaign(#[from] CampaignSpaceError),
}

impl From<JoinError> for CampaignSyncError {
    fn from(error: JoinError) -> Self {
        Self::Sync(error.to_string())
    }
}

/// One joined campaign branch. The host owns this pump; campaign semantics
/// remain in [`CampaignSpace`], and endpoint mechanics remain in transport.
pub struct CampaignSyncSession<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    space: CampaignSpace<B>,
    authors: CampaignAuthorAdmission<B>,
    joined: Arc<JoinedSpace<CampaignExt>>,
    rejected_authors: Arc<AtomicU64>,
    scope: Option<CampaignAuthorScope>,
    topic: [u8; 32],
    author_door: Option<Arc<author_gate::AuthorDoor<B>>>,
    follower: Option<tokio::task::JoinHandle<()>>,
    append_gate: Arc<tokio::sync::Mutex<()>>,
}

impl<B> CampaignSyncSession<B>
where
    B: Backend + Clone + Send + Sync + 'static,
{
    #[cfg(test)]
    async fn join(
        transport: &IrohOverlay,
        space: CampaignSpace<B>,
        authors: CampaignAuthorAdmission<B>,
    ) -> Result<Self, CampaignSyncError> {
        let campaign = space.campaign_id();
        Self::join_lane(transport, space, authors, campaign, None).await
    }

    /// Open one disclosed authoring scope on an existing overlay. The same
    /// signed author group supplies the live door and per-operation writer
    /// checks. This lane never exports a broader campaign corpus or votes.
    pub async fn join_scoped(
        transport: &IrohOverlay,
        space: CampaignSpace<B>,
        authors: CampaignAuthorAdmission<B>,
        scope: CampaignAuthorScope,
        present: impl Fn() -> transport::directory::Offered + Send + Sync + 'static,
    ) -> Result<Self, CampaignSyncError> {
        let branch = space.branch_id();
        if authors.campaign() != space.campaign_id()
            || match scope {
                CampaignAuthorScope::Campaign => false,
                CampaignAuthorScope::Branch(id)
                | CampaignAuthorScope::Channel { branch: id, .. } => id != branch,
            }
        {
            return Err(CampaignSpaceError::WrongSpace.into());
        }
        let group = authors
            .group(scope)
            .ok_or_else(|| {
                CampaignSyncError::Sync("this lane has no exact author group binding".into())
            })?
            .clone();
        let gate = author_gate::AuthorDoor::load(group, present).await?;
        let topic = gate.topic(space.campaign_id(), branch, scope)?;
        Self::join_lane(
            transport,
            space.on_topic(topic),
            authors,
            topic,
            Some((scope, gate)),
        )
        .await
    }

    async fn join_lane(
        transport: &IrohOverlay,
        space: CampaignSpace<B>,
        authors: CampaignAuthorAdmission<B>,
        topic: [u8; 32],
        scoped: Option<(CampaignAuthorScope, author_gate::AuthorDoor<B>)>,
    ) -> Result<Self, CampaignSyncError> {
        let (host, peers) = transport
            .space_parts()
            .ok_or_else(|| CampaignSyncError::Sync("transport gossip is disabled".into()))?;
        let scope = scoped.as_ref().map(|(scope, _)| *scope);
        let receiving_space = space.clone();
        let receiving_authors = authors.clone();
        let rejected_authors = Arc::new(AtomicU64::new(0));
        let rejections = rejected_authors.clone();
        let append_gate = Arc::new(tokio::sync::Mutex::new(()));
        let incoming = append_gate.clone();
        let accepted_frontier = Arc::new(tokio::sync::Notify::new());
        let history = accepted_frontier.clone();
        // JoinedSpace delivers operations decoded from their signed wire
        // header. CampaignSpace applies its own branch and event checks;
        // a connected peer is not thereby in the campaign's electorate.
        let accept = move |operation: Operation<CampaignExt>| {
            let space = receiving_space.clone();
            let authors = receiving_authors.clone();
            let rejections = rejections.clone();
            let incoming = incoming.clone();
            let history = history.clone();
            async move {
                let _append = incoming.lock().await;
                let admitted = match scope {
                    Some(scope) => check_scoped(&space, &authors, scope, topic, &operation).await,
                    None => authors.check(&operation).await,
                };
                if admitted.is_err() {
                    rejections.fetch_add(1, Ordering::Relaxed);
                    return false;
                }
                let inserted = matches!(space.insert(&operation).await, Ok(true));
                if inserted
                    && crate::campaign_space::decode_event(&operation)
                        .is_ok_and(|event| event.revocation().is_some())
                {
                    history.notify_one();
                }
                inserted
            }
        };
        let lane = lane_id(CAMPAIGN_LANE, topic);
        let (joined, author_door, follower) = match scoped {
            Some((_, gate)) => {
                let gate = Arc::new(gate);
                let joined = Arc::new(
                    JoinedSpace::join_gated::<_, [u8; 32], _, _, _>(
                        &host,
                        &peers,
                        lane,
                        space.sync_store(),
                        topic,
                        accept,
                        SyncHooksList::<Topic>::new(),
                        gate.gate(),
                    )
                    .await?,
                );
                let follower = gate
                    .clone()
                    .follow(Arc::downgrade(&joined), accepted_frontier);
                (joined, Some(gate), Some(follower))
            },
            None => (
                Arc::new(
                    JoinedSpace::join::<_, [u8; 32], _, _>(
                        &host,
                        &peers,
                        lane,
                        space.sync_store(),
                        topic,
                        accept,
                    )
                    .await?,
                ),
                None,
                None,
            ),
        };
        Ok(Self {
            space,
            authors,
            joined,
            rejected_authors,
            scope,
            topic,
            author_door,
            follower,
            append_gate,
        })
    }

    /// Import the selected scope's signed membership drop without leaving
    /// its previous readers connected to a newly changed store.
    pub async fn import_author_membership(
        &self,
        records: &[DropRecord],
    ) -> Result<(), CampaignSyncError> {
        let door = self.author_door.as_ref().ok_or_else(|| {
            CampaignSyncError::Sync("this lane has no signed author group".into())
        })?;
        let _append = self.append_gate.lock().await;
        door.import(&self.joined, records).await
    }

    #[cfg(test)]
    async fn author(
        &self,
        keypair: &Ed25519Keypair,
        event: &CampaignCollaborationEvent,
        parents: Vec<[u8; 32]>,
    ) -> Result<Operation<CampaignExt>, CampaignSyncError> {
        let _append = self.append_gate.lock().await;
        self.authors
            .authorize(
                self.space.campaign_id(),
                self.space.branch_id(),
                keypair.public_key().to_bytes(),
                event,
            )
            .await?;
        let operation = self.space.author(keypair, event, parents).await?;
        self.joined.publish(operation.clone())?;
        Ok(operation)
    }

    /// Author under the stable Personae identity without exporting its key.
    pub async fn author_as(
        &self,
        identity: std::sync::Arc<dyn personae::IdentityProvider>,
        event: &CampaignCollaborationEvent,
        parents: Vec<[u8; 32]>,
    ) -> Result<Operation<CampaignExt>, CampaignSyncError> {
        let _append = self.append_gate.lock().await;
        if event.revocation().is_some() {
            return Err(CampaignSyncError::Sync(
                "use a signed Gemot membership change to freeze author history".into(),
            ));
        }
        if self
            .scope
            .is_some_and(|scope| !self.authors.serves(scope, self.space.branch_id(), event))
        {
            return Err(CampaignSpaceError::WrongSpace.into());
        }
        self.authors
            .authorize(
                self.space.campaign_id(),
                self.space.branch_id(),
                identity.master_public_key().to_bytes(),
                event,
            )
            .await?;
        let revision = match self.scope {
            Some(scope) => {
                let group = self.authors.group(scope).ok_or_else(|| {
                    CampaignSyncError::Sync("the authoring lane has no exact group binding".into())
                })?;
                let snapshot = group
                    .snapshot()
                    .await
                    .map_err(|error| CampaignSyncError::Sync(error.to_string()))?;
                if snapshot.pending_operations != 0
                    || snapshot.auth_heads.is_empty()
                    || !author_history::can_write(
                        &snapshot.members,
                        identity.master_public_key().to_bytes(),
                    )
                {
                    return Err(CampaignSyncError::Sync(
                        "the signed author group is not settled with Write access".into(),
                    ));
                }
                Some(CampaignAuthorRevision {
                    topic: self.topic,
                    heads: snapshot.auth_heads,
                })
            },
            None => None,
        };
        let operation = self
            .space
            .prepare_as(identity, event, parents, revision)
            .await?;
        if let Some(scope) = self.scope {
            check_scoped(&self.space, &self.authors, scope, self.topic, &operation).await?;
        } else {
            self.authors.check(&operation).await?;
        }
        self.space.insert(&operation).await?;
        self.joined.publish(operation.clone())?;
        Ok(operation)
    }

    /// Project local state only for a reader of this exact working scope.
    /// Closing a sync connection does not erase copies already retained.
    pub async fn drafts_as(
        &self,
        identity: &dyn personae::IdentityProvider,
    ) -> Result<Vec<ScopedAuthorRecord>, CampaignSyncError> {
        let group = self
            .scope
            .and_then(|scope| self.authors.group(scope))
            .ok_or_else(|| {
                CampaignSyncError::Sync("this draft view has no exact author group binding".into())
            })?;
        let snapshot = group
            .snapshot()
            .await
            .map_err(|error| CampaignSyncError::Sync(error.to_string()))?;
        let revision = snapshot.auth_heads.clone();
        let reader = identity.master_public_key().to_bytes();
        if !author_gate::readers_for(snapshot).contains(&reader) {
            return Err(CampaignSyncError::Sync(
                "this identity cannot read this authoring scope".into(),
            ));
        }
        let mut records = Vec::new();
        for operation in self.admitted_operations().await? {
            let event = crate::campaign_space::decode_event(&operation)?;
            records.push(ScopedAuthorRecord {
                id: *operation.hash.as_bytes(),
                author: crate::campaign_space::stable_author(&operation)?,
                event,
            });
        }
        let current = group
            .snapshot()
            .await
            .map_err(|error| CampaignSyncError::Sync(error.to_string()))?;
        if current.auth_heads != revision {
            return Err(CampaignSyncError::Sync(
                "author group changed while assembling the draft view".into(),
            ));
        }
        if !author_gate::readers_for(current).contains(&reader) {
            return Err(CampaignSyncError::Sync(
                "this identity cannot read this authoring scope".into(),
            ));
        }
        Ok(records)
    }

    pub fn rejected_authors(&self) -> u64 {
        self.rejected_authors.load(Ordering::Relaxed)
    }

    pub fn topic(&self) -> [u8; 32] {
        self.topic
    }

    pub async fn publish_counters(
        &self,
        host: &crate::family::FamilyHost,
    ) -> Result<crate::campaign_space::CounterCheckpoint, CampaignSyncError> {
        let _gate = self.append_gate.lock().await;
        let (operations, _) = self
            .publishable(None)
            .await
            .map_err(CampaignSyncError::Sync)?;
        self.space
            .publish_counter_operations(host, operations)
            .map_err(CampaignSyncError::Sync)
    }

    async fn admitted_operations(&self) -> Result<Vec<Operation<CampaignExt>>, CampaignSpaceError> {
        use crate::campaign_space::{decode_event, stable_author};
        let Some(scope) = self.scope else {
            return Err(CampaignSpaceError::WrongSpace);
        };
        let group = self
            .authors
            .group(scope)
            .ok_or(CampaignSpaceError::WrongSpace)?;
        let operations = self.space.operations().await?;
        let history =
            author_history::AuthorHistory::load(group, &self.space, scope, &operations).await?;
        let mut admitted = Vec::new();
        for operation in operations {
            let event = decode_event(&operation)?;
            if event.revocation().is_none()
                && self.authors.serves(scope, self.space.branch_id(), &event)
                && history.admits(self.topic, &operation, stable_author(&operation)?)
            {
                admitted.push(operation);
            }
        }
        Ok(admitted)
    }

    /// Sync activity on the campaign lane.
    pub fn sync_status(&self) -> SyncStatus {
        self.joined.sync_status()
    }

    /// Close the lane and wait until its sessions and store handles are gone.
    pub async fn leave_and_wait(self) -> Result<(), CampaignSyncError> {
        if let Some(follower) = self.follower {
            follower.abort();
            let _ = follower.await;
        }
        let joined = Arc::try_unwrap(self.joined)
            .map_err(|_| CampaignSyncError::Sync("authoring lane still has an owner".into()))?;
        Ok(joined.leave_and_wait().await?)
    }
}

async fn check_scoped<B: Backend + Clone>(
    space: &CampaignSpace<B>,
    authors: &CampaignAuthorAdmission<B>,
    scope: CampaignAuthorScope,
    topic: [u8; 32],
    operation: &Operation<CampaignExt>,
) -> Result<(), CampaignSpaceError> {
    use crate::campaign_space::{decode_event, stable_author};
    let ext = &operation.header.extensions;
    if ext.campaign_id != space.campaign_id() || ext.branch_id != space.branch_id() {
        return Err(CampaignSpaceError::WrongSpace);
    }
    let event = decode_event(operation)?;
    if !authors.serves(scope, space.branch_id(), &event) {
        return Err(CampaignSpaceError::WrongSpace);
    }
    let signer = stable_author(operation)?;
    let group = authors
        .group(scope)
        .ok_or_else(|| CampaignSpaceError::InvalidOperation("scope has no author group".into()))?;
    if let Some(frontier) = event.revocation() {
        return frontier
            .admits_removal(group, signer, space.campaign_id(), space.branch_id())
            .await;
    }
    let snapshot = group
        .snapshot()
        .await
        .map_err(|error| CampaignSpaceError::InvalidOperation(error.to_string()))?;
    if snapshot.pending_operations != 0 || snapshot.auth_heads.is_empty() {
        return Err(CampaignSpaceError::InvalidOperation(
            "the signed author group membership is not settled".into(),
        ));
    }
    let revision = ext
        .author_revision
        .as_ref()
        .filter(|revision| revision.topic == topic)
        .ok_or_else(|| {
            CampaignSpaceError::InvalidOperation(
                "the edit is not signed for this draft lane".into(),
            )
        })?;
    if revision.heads == snapshot.auth_heads && author_history::can_write(&snapshot.members, signer)
    {
        return Ok(());
    }
    let operations = space.operations().await?;
    let history = author_history::AuthorHistory::load(group, space, scope, &operations).await?;
    if history.admits(topic, operation, signer) {
        Ok(())
    } else {
        Err(CampaignSpaceError::InvalidOperation(
            "authoring revision or exact accepted draft cutoff does not admit this edit".into(),
        ))
    }
}

#[cfg(test)]
#[path = "campaign_sync_tests.rs"]
mod tests;
