//! The authoring log's document door, independent of per-operation writes.

use std::{
    collections::BTreeSet,
    sync::{Arc, RwLock, Weak},
    time::Duration,
};

use gemot::moot::{MootAccessLevel, MootGroupSnapshot, MootGroupStore};
use muniment::Backend;
use murm_replication::DropRecord;
use murm_sync::{DocumentGate, JoinedSpace, SpaceGate};
use p2panda_core::{Hash, cbor::encode_cbor};
use tokio::sync::Mutex;
use transport::directory::{Directory, Offered};

use super::{CampaignAuthorScope, CampaignExt, CampaignSyncError};

type Readers = Arc<RwLock<BTreeSet<[u8; 32]>>>;

pub(super) struct AuthorDoor<B> {
    group: MootGroupStore<B>,
    group_id: [u8; 32],
    auth_heads: Mutex<Option<Vec<[u8; 32]>>>,
    readers: Readers,
    gate: Arc<DocumentGate>,
}

impl<B: Backend + Clone + Send + Sync + 'static> AuthorDoor<B> {
    pub(super) async fn load(
        group: MootGroupStore<B>,
        present: impl Fn() -> Offered + Send + Sync + 'static,
    ) -> Result<Self, CampaignSyncError> {
        let snapshot = group
            .snapshot()
            .await
            .map_err(|error| CampaignSyncError::Sync(error.to_string()))?;
        let group_id = snapshot.group;
        let auth_heads = (snapshot.pending_operations == 0).then(|| snapshot.auth_heads.clone());
        let readers = Arc::new(RwLock::new(readers_for(snapshot)));
        let witness = readers.clone();
        let gate = Arc::new(DocumentGate::new(
            Directory::new(),
            move |_, root| witness.read().is_ok_and(|readers| readers.contains(root)),
            present,
        ));
        Ok(Self {
            group,
            group_id,
            auth_heads: Mutex::new(auth_heads),
            readers,
            gate,
        })
    }

    pub(super) fn gate(&self) -> Arc<dyn SpaceGate> {
        self.gate.clone()
    }

    /// The desktop imports signed Gemot drops into this store. Shut the
    /// current streams before an import can commit, then admit only readers
    /// of its verified result, including when a batch partially succeeds.
    pub(super) async fn import(
        &self,
        lane: &JoinedSpace<CampaignExt>,
        records: &[DropRecord],
    ) -> Result<(), CampaignSyncError> {
        let mut heads = self.auth_heads.lock().await;
        self.replace_readers(BTreeSet::new());
        lane.rejudge();
        let result = self.group.accept_drop_records(records).await;
        let (revision, readers) = self.read_cut().await;
        *heads = revision;
        self.replace_readers(readers);
        result
            .map(|_| ())
            .map_err(|error| CampaignSyncError::Sync(error.to_string()))
    }

    async fn read_cut(&self) -> (Option<Vec<[u8; 32]>>, BTreeSet<[u8; 32]>) {
        let snapshot = self.group.snapshot().await.ok();
        let heads = snapshot
            .as_ref()
            .filter(|snapshot| snapshot.pending_operations == 0)
            .map(|snapshot| snapshot.auth_heads.clone());
        (heads, snapshot.map_or_else(BTreeSet::new, readers_for))
    }

    fn replace_readers(&self, next: BTreeSet<[u8; 32]>) -> bool {
        self.readers.write().map_or(true, |mut readers| {
            if *readers == next {
                return false;
            }
            *readers = next;
            true
        })
    }

    pub(super) fn topic(
        &self,
        campaign: [u8; 32],
        branch: [u8; 32],
        scope: CampaignAuthorScope,
    ) -> Result<[u8; 32], CampaignSyncError> {
        let bytes = encode_cbor(&(
            "isocosm/author-scope/v1",
            campaign,
            branch,
            scope,
            self.group_id,
        ))
        .map_err(|error| CampaignSyncError::Sync(error.to_string()))?;
        Ok(*Hash::digest(bytes).as_bytes())
    }

    /// No additional runtime. Once the signed membership cut changes, close
    /// already-open sync sessions that fail the new cut as well as new dials.
    pub(super) fn follow(
        self: Arc<Self>,
        lane: Weak<JoinedSpace<CampaignExt>>,
        accepted_frontier: Arc<tokio::sync::Notify>,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_millis(500));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                let admitted_history = tokio::select! {
                    _ = tick.tick() => false,
                    _ = accepted_frontier.notified() => true,
                };
                let Some(lane) = lane.upgrade() else {
                    break;
                };
                let mut heads = self.auth_heads.lock().await;
                let (next_heads, next) = self.read_cut().await;
                let new_cut = *heads != next_heads && next_heads.is_some();
                *heads = next_heads;
                // JoinedSpace catches up when a session opens. Its resync()
                // only waits for activity to settle; it cannot retry an edit
                // received before the signed membership or acknowledgement.
                // Reopen the authoring streams over the same endpoint so the
                // new verified cut decides their backlog. Play stays joined.
                if admitted_history || new_cut {
                    self.replace_readers(BTreeSet::new());
                    lane.rejudge();
                    self.replace_readers(next);
                } else if self.replace_readers(next) {
                    lane.rejudge();
                }
            }
        })
    }
}

pub(super) fn readers_for(snapshot: MootGroupSnapshot) -> BTreeSet<[u8; 32]> {
    if snapshot.auth_heads.is_empty() || snapshot.pending_operations != 0 {
        return BTreeSet::new();
    }
    snapshot
        .members
        .into_iter()
        .filter_map(|member| match member.access {
            MootAccessLevel::Read | MootAccessLevel::Write | MootAccessLevel::Manage => {
                Some(member.member)
            },
            MootAccessLevel::Pull => None,
        })
        .collect()
}
