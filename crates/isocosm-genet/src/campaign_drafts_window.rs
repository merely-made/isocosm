//! Turning admitted scoped records into the local review model, and accepted
//! campaign records into read-only cards on an admitted ordinary table.

use std::collections::{BTreeMap, BTreeSet};

use chirograph::ContentHash;
use cosmograph_host::endpoint::disclosure::{card, value, Item};
use isocosm_campaign::ItemId;
use isocosm_views::{DraftAlternative, DraftFactRow, DraftPane, DraftPublish, DraftReviewGroup};
use isonetry::{
    campaign_space::{
        accepted_drafts_from_sections, CampaignCollaborationEvent, CampaignDraftCandidate,
        CampaignDraftChange, CampaignDraftResolution, CampaignDraftTarget, CampaignFactCheckpoint,
        CampaignPublicationCut, CampaignPublishRequest, InventoryValue,
    },
    campaign_sync::{CampaignAuthorScope, ScopedAuthorRecord},
};

type DraftId = [u8; 32];

#[derive(Default)]
pub(super) struct LocalDrafts {
    pane: Option<DraftPane>,
    changed: bool,
    targets: BTreeMap<DraftId, CampaignDraftTarget>,
}

impl LocalDrafts {
    pub(super) fn clear(&mut self) {
        self.changed |= self.pane.take().is_some();
        self.targets.clear();
    }

    pub(super) fn set(
        &mut self,
        scope: CampaignAuthorScope,
        records: &[ScopedAuthorRecord],
        publication: Option<CampaignPublicationCut>,
    ) {
        let (facts, drafts, accepted, revision) = match publication {
            Some(cut) => {
                let facts = cut
                    .published
                    .into_iter()
                    .map(|fact| DraftFactRow {
                        id: fact.id,
                        kind: fact.fact.kind,
                        text: fact.fact.text,
                        published: true,
                    })
                    .chain(cut.facts.into_iter().map(|fact| DraftFactRow {
                        id: fact.id,
                        kind: fact.fact.kind,
                        text: fact.fact.text,
                        published: false,
                    }))
                    .collect();
                (
                    facts,
                    cut.candidates,
                    cut.accepted,
                    cut.can_publish.then_some(cut.world_revision),
                )
            }
            None => {
                let (facts, drafts) = working(records);
                (facts, drafts, BTreeMap::new(), None)
            }
        };
        let mut shared_keys: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for (target, candidate) in drafts
            .iter()
            .flat_map(|(target, alternatives)| {
                alternatives
                    .iter()
                    .map(move |alternative| (target, alternative))
            })
            .chain(accepted.iter())
        {
            if let Some(key) = conflict_key(&candidate.change) {
                shared_keys.entry(key).or_default().insert(target);
            }
        }
        self.targets.clear();
        let targets: BTreeSet<_> = drafts.keys().chain(accepted.keys()).collect();
        let groups = targets
            .into_iter()
            .filter_map(|target| {
                let candidates = drafts.get(target).map_or(&[][..], Vec::as_slice);
                let published = accepted.get(target);
                let first = candidates.first().or(published)?;
                let alternatives = candidates
                    .iter()
                    .map(|candidate| {
                        self.targets.insert(candidate.id, target.clone());
                        let mut label = description(&candidate.change);
                        if let Some(key) = conflict_key(&candidate.change) {
                            if shared_keys
                                .get(&key)
                                .is_some_and(|targets| targets.len() > 1)
                            {
                                label.push_str(match key {
                                    ConflictKey::Dialogue(_, _) => {
                                        " (order key also used by another option)"
                                    }
                                    ConflictKey::Equipment(_) => {
                                        " (item also placed in another slot)"
                                    }
                                });
                            }
                        }
                        DraftAlternative {
                            id: candidate.id,
                            label,
                        }
                    })
                    .collect();
                Some(DraftReviewGroup {
                    id: first.id,
                    title: target_label(target),
                    alternatives,
                    accepted: published.map(|choice| description(&choice.change)),
                })
            })
            .collect();
        let pane = DraftPane {
            scope: scope_label(scope),
            publish_revision: revision,
            facts,
            groups,
        };
        if self.pane.as_ref() != Some(&pane) {
            self.pane = Some(pane);
            self.changed = true;
        }
    }

    pub(super) fn take(&mut self) -> Option<Option<DraftPane>> {
        std::mem::take(&mut self.changed).then(|| self.pane.clone())
    }

    pub(super) fn publication(
        &self,
        request: DraftPublish,
    ) -> Result<CampaignPublishRequest, String> {
        if self.pane.as_ref().and_then(|pane| pane.publish_revision) != Some(request.revision) {
            return Err("Review the current revision before publishing.".into());
        }
        let choices = request
            .choices
            .into_iter()
            .map(|selection| {
                let target = self
                    .targets
                    .get(&selection.chosen)
                    .cloned()
                    .ok_or("The selected choice is no longer in this scope.")?;
                Ok::<_, String>(CampaignDraftResolution {
                    target,
                    reviewed: selection.reviewed,
                    chosen: selection.chosen,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(CampaignPublishRequest {
            revision: request.revision,
            facts: request.facts,
            choices,
        })
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum ConflictKey<'a> {
    Dialogue(&'a str, u64),
    Equipment(&'a ItemId),
}

fn conflict_key(change: &CampaignDraftChange) -> Option<ConflictKey<'_>> {
    match change {
        CampaignDraftChange::DialogueOrder {
            dialogue, order, ..
        } => Some(ConflictKey::Dialogue(dialogue, *order)),
        CampaignDraftChange::EquipmentSlot {
            item: Some(item), ..
        } => Some(ConflictKey::Equipment(item)),
        _ => None,
    }
}

fn working(
    records: &[ScopedAuthorRecord],
) -> (
    Vec<DraftFactRow>,
    BTreeMap<CampaignDraftTarget, Vec<CampaignDraftCandidate>>,
) {
    let retracted: BTreeSet<_> = records
        .iter()
        .filter_map(|record| match &record.event {
            CampaignCollaborationEvent::FactRetracted { fact, .. } => Some((*fact, record.author)),
            _ => None,
        })
        .collect();
    let mut facts = Vec::new();
    let mut drafts: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for record in records {
        match &record.event {
            CampaignCollaborationEvent::FactAuthored { fact, .. }
                if !retracted.contains(&(record.id, record.author)) =>
            {
                facts.push(DraftFactRow {
                    id: record.id,
                    kind: fact.kind.clone(),
                    text: fact.text.clone(),
                    published: false,
                });
            }
            CampaignCollaborationEvent::DraftProposed { change, .. } => {
                drafts
                    .entry(change.target())
                    .or_default()
                    .push(CampaignDraftCandidate {
                        id: record.id,
                        author: record.author,
                        change: change.clone(),
                    });
            }
            _ => {}
        }
    }
    (facts, drafts)
}

fn scope_label(scope: CampaignAuthorScope) -> String {
    match scope {
        CampaignAuthorScope::Campaign => "Campaign".into(),
        CampaignAuthorScope::Branch(_) => "Current branch".into(),
        CampaignAuthorScope::Channel { channel, .. } => format!("Private {channel:?} channel"),
    }
}

fn target_label(target: &CampaignDraftTarget) -> String {
    match target {
        CampaignDraftTarget::MapCell { map, at: [x, y, z] } => {
            format!("{map}, cell ({x}, {y}, {z})")
        }
        CampaignDraftTarget::DialogueOption { dialogue, option } => format!("{dialogue}: {option}"),
        CampaignDraftTarget::PackRecord { pack, base, record } => {
            format!("{pack}: {record} (base {base})")
        }
        CampaignDraftTarget::InventoryField { item, field } => format!("{}: {field:?}", item.0),
        CampaignDraftTarget::EquipmentSlot { wearer, slot } => format!("{wearer}: {slot:?}"),
    }
}

fn description(change: &CampaignDraftChange) -> String {
    match change {
        CampaignDraftChange::MapCell { cell, .. } => {
            format!("{} at height {}", cell.kind, cell.height)
        }
        CampaignDraftChange::DialogueOrder { order, .. } => format!("Order key {order}"),
        CampaignDraftChange::PackRecord { bytes, .. } => bytes.as_ref().map_or_else(
            || "Remove this record".into(),
            |body| {
                std::str::from_utf8(body).map_or_else(
                    |_| format!("{} binary bytes, {}", body.len(), ContentHash::of(body)),
                    std::borrow::ToOwned::to_owned,
                )
            },
        ),
        CampaignDraftChange::InventoryField { value, .. } => match value {
            InventoryValue::Text(text) => text.clone().unwrap_or_else(|| "Clear field".into()),
            InventoryValue::Tags(tags) => tags.iter().cloned().collect::<Vec<_>>().join(", "),
            InventoryValue::Location(site) => {
                site.map_or_else(|| "No location".into(), |site| format!("Location {site}"))
            }
        },
        CampaignDraftChange::EquipmentSlot { item, .. } => item
            .as_ref()
            .map_or_else(|| "Empty slot".into(), |item| item.0.clone()),
    }
}

pub(crate) fn published_table_cards(
    sections: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<Item>, String> {
    let mut cards = Vec::new();
    if let Some(checkpoint) = CampaignFactCheckpoint::from_sections(sections)? {
        for fact in checkpoint.facts() {
            cards.push(Item {
                id: format!("published-fact:{}", ContentHash(fact.id)),
                card: card(
                    "Campaign fact",
                    vec![
                        value("Kind", &fact.fact.kind),
                        value("Fact", &fact.fact.text),
                    ],
                    &[],
                ),
                actions: Vec::new(),
            });
        }
    }
    for choice in accepted_drafts_from_sections(sections)? {
        cards.push(Item {
            id: format!("published-choice:{}", ContentHash(choice.id)),
            card: card(
                "Published choice",
                vec![
                    value("Record", target_label(&choice.change.target())),
                    value("Choice", description(&choice.change)),
                ],
                &[],
            ),
            actions: Vec::new(),
        });
    }
    Ok(cards)
}
