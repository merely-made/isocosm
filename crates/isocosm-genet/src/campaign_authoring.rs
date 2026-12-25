use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use gemot::moot::{MootAccessLevel, MootGroupFileStore, MootMembershipAction, MootStoreFile};
use graphshell_host::invitation::Signer;
use isocosm_views::{DraftPane, DraftPublish};
use isonetry::{
    campaign_space::{CampaignCollaborationEvent, CampaignSpace, campaign_author_salt},
    campaign_sync::{
        AuthorRevocationJournal, CampaignAuthorAdmission, CampaignAuthorChannel,
        CampaignAuthorScope, CampaignSyncSession,
    },
    family::FamilyHost,
};
use muniment::RedbBackend;
use serde::Deserialize;
use transport::directory::{Offered, Presented};

use crate::family_table::{
    host_net::{read_json, write_json},
    invite::{TABLE_LABEL, now_ms},
};

#[path = "campaign_drafts_window.rs"]
mod window;
pub(crate) use window::published_table_cards;
#[path = "campaign_governance_review.rs"]
mod governance;
use governance::{RecognitionFiles, ReviewedRule};
#[path = "campaign_communities.rs"]
mod communities;
pub(crate) use communities::Communities;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    campaign: String,
    branch: String,
    scope: Scope,
    log: PathBuf,
    group: Vec<Group>,
    recovery: Option<PathBuf>,
    recognition: Option<RecognitionFiles>,
    #[serde(default)]
    peer_tickets: Vec<String>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
enum Scope {
    Common(CommonScope),
    Channel(CampaignAuthorChannel),
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CommonScope {
    Campaign,
    Branch,
}

impl Scope {
    fn at(self, branch: [u8; 32]) -> CampaignAuthorScope {
        match self {
            Self::Common(CommonScope::Campaign) => CampaignAuthorScope::Campaign,
            Self::Common(CommonScope::Branch) => CampaignAuthorScope::Branch(branch),
            Self::Channel(channel) => CampaignAuthorScope::Channel { branch, channel },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    scope: Scope,
    id: String,
    store: PathBuf,
    updates: Option<PathBuf>,
    log: Option<PathBuf>,
}

struct Binding {
    scope: CampaignAuthorScope,
    id: [u8; 32],
    store: PathBuf,
    updates: Option<PathBuf>,
    log: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StageCut {
    member: String,
    loss: WriteLoss,
    request: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum WriteLoss {
    Remove,
    Read,
    Pull,
}

impl WriteLoss {
    fn action(self, member: [u8; 32]) -> MootMembershipAction {
        match self {
            Self::Remove => MootMembershipAction::Remove { member },
            Self::Read => MootMembershipAction::Demote {
                member,
                access: MootAccessLevel::Read,
            },
            Self::Pull => MootMembershipAction::Demote {
                member,
                access: MootAccessLevel::Pull,
            },
        }
    }
}

pub(crate) struct AuthoringOptions {
    campaign: [u8; 32],
    branch: [u8; 32],
    scope: CampaignAuthorScope,
    bindings: Vec<Binding>,
    edit: Option<CampaignCollaborationEvent>,
    output: Option<PathBuf>,
    peer_tickets: Vec<String>,
    recovery: Option<AuthorRevocationJournal>,
    cut: Option<(MootMembershipAction, PathBuf)>,
    recognition: Option<RecognitionFiles>,
    rule: Option<ReviewedRule>,
    communities: Option<Communities>,
}

impl AuthoringOptions {
    pub(crate) fn read(
        path: &Path,
        edit: Option<&Path>,
        output: Option<PathBuf>,
        cut: Option<&Path>,
    ) -> Result<Self, String> {
        let file = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let configuration: Configuration =
            toml::from_str(&file).map_err(|error| error.to_string())?;
        let campaign = id(&configuration.campaign)?;
        let branch = id(&configuration.branch)?;
        let scope = configuration.scope.at(branch);
        let directory = path.parent().unwrap_or_else(|| Path::new("."));
        let log = directory.join(configuration.log);
        let mut bindings = Vec::new();
        for group in configuration.group {
            let store = directory.join(group.store);
            if !store.is_file() {
                return Err(format!(
                    "no signed Gemot membership store at {}",
                    store.display()
                ));
            }
            bindings.push(Binding {
                scope: group.scope.at(branch),
                id: id(&group.id)?,
                store,
                updates: group.updates.map(|path| directory.join(path)),
                log: group
                    .log
                    .map_or_else(|| log.clone(), |path| directory.join(path)),
            });
        }
        if !bindings.iter().any(|binding| binding.scope == scope) {
            return Err("the selected authoring scope has no exact Gemot group binding".into());
        }
        let recovery = configuration
            .recovery
            .map(|path| AuthorRevocationJournal::open(&directory.join(path)))
            .transpose()
            .map_err(|error| error.to_string())?;
        let cut = cut
            .map(|path| {
                let directory = path.parent().unwrap_or_else(|| Path::new("."));
                let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
                let cut: StageCut = toml::from_str(&source).map_err(|error| error.to_string())?;
                Ok::<_, String>((
                    cut.loss.action(id(&cut.member)?),
                    directory.join(cut.request),
                ))
            })
            .transpose()?;
        if cut.is_some() && recovery.is_none() {
            return Err("staging an author cutoff needs a private recovery directory".into());
        }
        Ok(Self {
            campaign,
            branch,
            scope,
            bindings,
            edit: edit.map(read_json).transpose()?,
            output,
            peer_tickets: configuration.peer_tickets,
            recovery,
            cut,
            recognition: configuration.recognition.map(|paths| RecognitionFiles {
                moot_store: directory.join(paths.moot_store),
                proposal_log: directory.join(paths.proposal_log),
            }),
            rule: None,
            communities: None,
        })
    }

    pub(crate) fn review_rule(&mut self, path: &Path) -> Result<(), String> {
        self.rule = Some(ReviewedRule::read(path)?);
        Ok(())
    }

    pub(crate) fn has_rule_review(&self) -> bool {
        self.rule.is_some()
    }

    pub(crate) fn signing_salt(&self) -> Option<String> {
        (self.edit.is_some() || self.recovery.is_some()).then(|| {
            String::from_utf8(campaign_author_salt(self.campaign, self.branch))
                .expect("the campaign salt is ASCII")
        })
    }

    pub(crate) async fn attach(
        self,
        transport: &murm_sync::IrohOverlay,
        signer: Arc<dyn Signer + Send + Sync>,
    ) -> Result<AuthoringPort, String> {
        let mut policy = CampaignAuthorAdmission::new(self.campaign);
        let mut groups: BTreeMap<_, MootGroupFileStore> = BTreeMap::new();
        let mut logs = BTreeMap::new();
        let mut updates = Vec::new();
        let selected_membership = self
            .bindings
            .iter()
            .find(|binding| binding.scope == self.scope)
            .map(|binding| (binding.id, binding.store.clone()));
        for binding in self.bindings {
            let key = (binding.id, binding.store);
            let live = selected_membership.as_ref() == Some(&key);
            let group = match groups.entry(key) {
                std::collections::btree_map::Entry::Occupied(found) => found.get().clone(),
                std::collections::btree_map::Entry::Vacant(slot) => {
                    let group = MootGroupFileStore::open(&slot.key().1, slot.key().0)
                        .map_err(|error| error.to_string())?;
                    slot.insert(group.clone());
                    group
                },
            };
            if let Some(path) = binding.updates {
                let mut update = GroupUpdate {
                    group: group.clone(),
                    path,
                    head: None,
                    live,
                };
                update.refresh(None).await?;
                updates.push(update);
            }
            policy
                .bind(binding.scope, group)
                .map_err(|error| error.to_string())?;
            logs.insert(binding.scope, (binding.id, binding.log));
        }
        let (selected_group, selected_path) = logs
            .remove(&self.scope)
            .ok_or("authoring has no working log for the selected scope")?;
        let backend = RedbBackend::open(&selected_path).map_err(|error| error.to_string())?;
        let space = CampaignSpace::new(backend.clone(), self.campaign, self.branch);
        let session =
            join_author_log(transport, signer.clone(), space, policy.clone(), self.scope).await?;
        session
            .drafts_as(&*signer)
            .await
            .map_err(|error| error.to_string())?;
        if let Some(journal) = &self.recovery {
            session
                .restore_author_cuts(journal, signer.clone())
                .await
                .map_err(|error| error.to_string())?;
        }
        let topic = murm_sync::sync_overlay_topic(session.topic());
        for ticket in self.peer_tickets {
            let peer = transport
                .add_peer_ticket(&ticket)
                .await
                .map_err(|error| error.to_string())?;
            transport
                .add_topics(peer, &[topic])
                .await
                .map_err(|error| error.to_string())?;
        }
        if let Some(event) = self.edit {
            let previous = session
                .drafts_as(&*signer)
                .await
                .map_err(|error| error.to_string())?;
            let root = signer.master_public_key().to_bytes();
            if !previous
                .iter()
                .any(|record| record.author == root && record.event == event)
            {
                session
                    .author_as(signer.clone(), &event, Vec::new())
                    .await
                    .map_err(|error| error.to_string())?;
            }
        }
        let mut pending_note = None;
        if let Some((action, path)) = self.cut {
            let journal = self
                .recovery
                .as_ref()
                .ok_or("author cutoff has no recovery directory")?;
            let mut open = BTreeMap::from([(selected_path, backend)]);
            let mut siblings = Vec::new();
            for (scope, (group, path)) in logs {
                if group != selected_group {
                    continue;
                }
                let db = match open.entry(path) {
                    std::collections::btree_map::Entry::Occupied(slot) => slot.get().clone(),
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        let db =
                            RedbBackend::open(slot.key()).map_err(|error| error.to_string())?;
                        slot.insert(db.clone());
                        db
                    },
                };
                let space = CampaignSpace::new(db, self.campaign, self.branch);
                siblings.push(
                    join_author_log(transport, signer.clone(), space, policy.clone(), scope)
                        .await?,
                );
            }
            let request = session
                .stage_author_cut(
                    &siblings.iter().collect::<Vec<_>>(),
                    &*signer,
                    action,
                    now_ms(),
                    journal,
                )
                .await
                .map_err(|error| error.to_string())?;
            write_json(&path, &request)?;
            pending_note = Some(format!(
                "Author cutoff staged for Gemot at {}. Membership has not changed.",
                path.display()
            ));
        }
        Ok(AuthoringPort {
            session,
            signer,
            output: self.output,
            previous: None,
            updates,
            recovery: self.recovery,
            recover_pending: false,
            pending_note,
            window: window::LocalDrafts::default(),
            scope: self.scope,
            campaign: self.campaign,
            branch: self.branch,
            recognition_files: self.recognition,
            recognition: None,
            recognition_error: None,
            next_review: None,
            pending_rule: self.rule,
            groups: groups.into_iter().map(|((id, _), group)| (id, group)).collect(),
            communities: self.communities,
            next_listing: None,
        })
    }
}

pub(crate) struct AuthoringPort {
    session: CampaignSyncSession<RedbBackend>,
    signer: Arc<dyn Signer + Send + Sync>,
    output: Option<PathBuf>,
    previous: Option<chirograph::ContentHash>,
    updates: Vec<GroupUpdate>,
    recovery: Option<AuthorRevocationJournal>,
    recover_pending: bool,
    pending_note: Option<String>,
    window: window::LocalDrafts,
    scope: CampaignAuthorScope,
    campaign: [u8; 32],
    branch: [u8; 32],
    recognition_files: Option<RecognitionFiles>,
    recognition: Option<(MootStoreFile, CampaignSpace<RedbBackend>)>,
    recognition_error: Option<String>,
    next_review: Option<Instant>,
    pending_rule: Option<ReviewedRule>,
    groups: Vec<([u8; 32], MootGroupFileStore)>,
    communities: Option<Communities>,
    next_listing: Option<Instant>,
}

impl AuthoringPort {
    pub(crate) fn topic(&self) -> [u8; 32] {
        murm_sync::sync_overlay_topic(self.session.topic())
    }

    pub(crate) fn take_pending_note(&mut self) -> Option<String> {
        self.pending_note.take()
    }

    pub(crate) fn take_drafts(&mut self) -> Option<Option<DraftPane>> {
        self.window.take()
    }

    pub(crate) async fn confirm_pending_rule(
        &mut self,
        host: &FamilyHost,
        founded_here: bool,
    ) -> Result<(), String> {
        if let Some(review) = self.pending_rule.take() {
            self.confirm_reviewed_rule(host, founded_here, review)
                .await?;
            self.pending_note = Some("Confirmed the campaign recognition rule.".into());
        }
        Ok(())
    }

    pub(crate) async fn publish(
        &mut self,
        host: &FamilyHost,
        request: DraftPublish,
    ) -> Result<(), String> {
        self.refresh_membership().await?;
        let request = self.window.publication(request)?;
        self.session
            .publish_as(&*self.signer, host, request)
            .await?;
        self.next_review = None;
        Ok(())
    }

    async fn refresh_membership(&mut self) -> Result<(), String> {
        for update in &mut self.updates {
            let live = update.live.then_some(&self.session);
            self.recover_pending |= update.refresh(live).await?;
        }
        if self.recover_pending {
            if let Some(journal) = &self.recovery {
                self.session
                    .restore_author_cuts(journal, self.signer.clone())
                    .await
                    .map_err(|error| error.to_string())?;
            }
            self.recover_pending = false;
        }
        Ok(())
    }

    pub(crate) async fn refresh(
        &mut self,
        host: Option<&FamilyHost>,
    ) -> Result<Option<usize>, String> {
        let now = Instant::now();
        if self.next_review.is_some_and(|next| now < next) {
            return Ok(None);
        }
        self.next_review = Some(now + Duration::from_millis(250));
        if let Err(error) = self.refresh_membership().await {
            self.window.clear();
            return Err(error);
        }
        let records = match self.session.drafts_as(&*self.signer).await {
            Ok(records) => records,
            Err(error) => {
                self.window.clear();
                return Err(error.to_string());
            },
        };
        let mut published = None;
        if let Some(host) =
            host.filter(|_| !matches!(self.scope, CampaignAuthorScope::Channel { .. }))
        {
            if let Err(error) = self.session.reconcile_published_retractions(host).await {
                self.window.set(self.scope, &records, None);
                return Err(error);
            }
            let recognition_error = self.reconcile_recognized(host).await.err();
            if self.recognition_error != recognition_error {
                if let Some(error) = &recognition_error {
                    self.pending_note =
                        Some(format!("Could not check recognized retractions: {error}"));
                }
                self.recognition_error = recognition_error;
            }
            match self.session.publication_cut(&*self.signer, host).await {
                Ok(cut) => published = Some(cut),
                Err(error) => {
                    self.window.set(self.scope, &records, None);
                    return Err(error);
                },
            }
        }
        self.window.set(self.scope, &records, published);
        let Some(path) = &self.output else {
            return Ok(None);
        };
        let bytes = serde_json::to_vec_pretty(&records).map_err(|error| error.to_string())?;
        let digest = chirograph::ContentHash::of(&bytes);
        if self.previous == Some(digest) {
            return Ok(None);
        }
        cosmograph_host::file_save::replace(path, &bytes).map_err(|error| error.to_string())?;
        self.previous = Some(digest);
        Ok(Some(records.len()))
    }
}

async fn join_author_log(
    transport: &murm_sync::IrohOverlay,
    signer: Arc<dyn Signer + Send + Sync>,
    space: CampaignSpace<RedbBackend>,
    policy: CampaignAuthorAdmission<RedbBackend>,
    scope: CampaignAuthorScope,
) -> Result<CampaignSyncSession<RedbBackend>, String> {
    CampaignSyncSession::join_scoped(transport, space, policy, scope, move || {
        signer.documents(TABLE_LABEL).map_or_else(
            |_| Offered::Proof(Vec::new()),
            |(persona, device)| Offered::Documents(Presented { persona, device }),
        )
    })
    .await
    .map_err(|error| error.to_string())
}

struct GroupUpdate {
    group: MootGroupFileStore,
    path: PathBuf,
    head: Option<chirograph::ContentHash>,
    live: bool,
}

impl GroupUpdate {
    async fn refresh(
        &mut self,
        live: Option<&CampaignSyncSession<RedbBackend>>,
    ) -> Result<bool, String> {
        if !self.path.exists() {
            return Ok(false);
        }
        let records: Vec<_> = read_json(&self.path)?;
        let encoded = serde_json::to_vec(&records).map_err(|error| error.to_string())?;
        let next = chirograph::ContentHash::of(&encoded);
        if self.head != Some(next) {
            if let Some(live) = live {
                live.import_author_membership(&records)
                    .await
                    .map_err(|error| error.to_string())?;
            } else {
                self.group
                    .accept_drop_records(&records)
                    .await
                    .map_err(|error| error.to_string())?;
            }
            self.head = Some(next);
            return Ok(true);
        }
        Ok(false)
    }
}

fn id(hex: &str) -> Result<[u8; 32], String> {
    chirograph::ContentHash::from_hex(hex)
        .map(|digest| digest.0)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "campaign_authoring_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "campaign_publication_tests.rs"]
mod publication_tests;
