//! Signed map-cell and dialogue-order drafts. The working set keeps concurrent
//! alternatives. Only a resolution against the current cut changes the
//! accepted authoring baseline; playing its effects is a separate live intent.

use cosmograph_host::save::WorldSave;
use cosmograph_overlay::vtt::CellEdit;
use isocosm_campaign::{EquipmentSlot, ItemId};

use super::*;
#[cfg(test)]
use crate::family::FamilyHost;

pub const CAMPAIGN_DRAFT_SECTION: &str = "isocosm/collaborative-drafts";
const FORMAT: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CampaignDraftTarget {
    MapCell {
        map: String,
        at: [i32; 3],
    },
    DialogueOption {
        dialogue: String,
        option: String,
    },
    PackRecord {
        pack: String,
        base: String,
        record: String,
    },
    InventoryField {
        item: ItemId,
        field: InventoryField,
    },
    EquipmentSlot {
        wearer: cosmograph::schema::Id,
        slot: EquipmentSlot,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CampaignDraftChange {
    MapCell {
        map: String,
        cell: CellEdit,
    },
    /// This id survives a change of order. An equal key on two different
    /// options is an unresolved tie, not permission to order by arrival.
    DialogueOrder {
        dialogue: String,
        option: String,
        order: u64,
    },
    PackRecord {
        pack: String,
        base: String,
        record: String,
        bytes: Option<Vec<u8>>,
    },
    InventoryField {
        item: ItemId,
        field: InventoryField,
        value: InventoryValue,
    },
    EquipmentSlot {
        wearer: cosmograph::schema::Id,
        slot: EquipmentSlot,
        item: Option<ItemId>,
    },
}

impl CampaignDraftChange {
    pub fn target(&self) -> CampaignDraftTarget {
        match self {
            Self::MapCell { map, cell } => CampaignDraftTarget::MapCell {
                map: map.clone(),
                at: cell.at.0,
            },
            Self::DialogueOrder {
                dialogue, option, ..
            } => CampaignDraftTarget::DialogueOption {
                dialogue: dialogue.clone(),
                option: option.clone(),
            },
            Self::PackRecord {
                pack, base, record, ..
            } => CampaignDraftTarget::PackRecord {
                pack: pack.clone(),
                base: base.clone(),
                record: record.clone(),
            },
            Self::InventoryField { item, field, .. } => CampaignDraftTarget::InventoryField {
                item: item.clone(),
                field: *field,
            },
            Self::EquipmentSlot { wearer, slot, .. } => CampaignDraftTarget::EquipmentSlot {
                wearer: *wearer,
                slot: *slot,
            },
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        match self {
            Self::MapCell { map, cell } if map.trim().is_empty() || cell.kind.trim().is_empty() => {
                Err("map cell draft needs a map id and cell kind".into())
            }
            Self::DialogueOrder {
                dialogue, option, ..
            } if dialogue.trim().is_empty() || option.trim().is_empty() => {
                Err("dialogue order draft needs stable dialogue and option ids".into())
            }
            Self::PackRecord {
                pack,
                base,
                record,
                bytes,
            } if pack.trim().is_empty()
                || record.trim().is_empty()
                || base.len() != 64
                || !base.bytes().all(|byte| byte.is_ascii_hexdigit())
                || bytes.as_ref().is_some_and(Vec::is_empty) =>
            {
                Err("pack edit needs its exact base and an addressed record".into())
            }
            Self::InventoryField { item, field, value } if !item.0.trim().is_empty() => {
                field.validate(value)
            }
            Self::InventoryField { .. } => Err("inventory edit needs a stable item id".into()),
            Self::EquipmentSlot { wearer, item, .. }
                if *wearer == 0 || item.as_ref().is_some_and(|id| id.0.trim().is_empty()) =>
            {
                Err("equipment slot edit needs a wearer and valid item id".into())
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignDraftCandidate {
    pub id: [u8; 32],
    pub author: [u8; 32],
    pub change: CampaignDraftChange,
}

/// Resolution of one target. A new or missing alternative invalidates the
/// reviewed set, even if the World revision did not change while authors worked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignDraftResolution {
    pub target: CampaignDraftTarget,
    pub reviewed: BTreeSet<[u8; 32]>,
    pub chosen: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignDraftCut {
    pub world_revision: u64,
    pub candidates: BTreeMap<CampaignDraftTarget, Vec<CampaignDraftCandidate>>,
    pub accepted: BTreeMap<CampaignDraftTarget, CampaignDraftCandidate>,
}

impl CampaignDraftCut {
    /// Overlay all unambiguous independent edits. A conflicted cell keeps its
    /// earlier accepted value until the sequencer accepts a resolution.
    pub fn map_cells(&self, map: &str) -> Vec<CellEdit> {
        self.preview()
            .into_values()
            .filter_map(|candidate| match &candidate.change {
                CampaignDraftChange::MapCell {
                    map: candidate_map,
                    cell,
                } if candidate_map == map => Some(cell.clone()),
                _ => None,
            })
            .collect()
    }

    /// Read ordered option ids, refusing both competing orders for an option
    /// and same-key ties between options. The cut still carries every alternative.
    pub fn dialogue_order(&self, dialogue: &str) -> Result<Vec<String>, String> {
        if self.candidates.iter().any(|(target, candidates)| {
            matches!(target, CampaignDraftTarget::DialogueOption { dialogue: id, .. } if id == dialogue)
                && unambiguous(candidates).is_none()
        }) {
            return Err("dialogue options have competing orders".into());
        }
        let mut order = BTreeMap::new();
        for candidate in self.preview().into_values() {
            let CampaignDraftChange::DialogueOrder {
                dialogue: id,
                option,
                order: key,
            } = &candidate.change
            else {
                continue;
            };
            if id == dialogue && order.insert(*key, option.clone()).is_some() {
                return Err("dialogue options share an order key".into());
            }
        }
        Ok(order.into_values().collect())
    }

    pub(super) fn preview(&self) -> BTreeMap<&CampaignDraftTarget, &CampaignDraftCandidate> {
        let mut preview: BTreeMap<_, _> = self.accepted.iter().collect();
        preview.extend(self.candidates.iter().filter_map(|(target, candidates)| {
            unambiguous(candidates).map(|candidate| (target, candidate))
        }));
        preview
    }
}

fn unambiguous(candidates: &[CampaignDraftCandidate]) -> Option<&CampaignDraftCandidate> {
    let (first, rest) = candidates.split_first()?;
    rest.iter()
        .all(|candidate| candidate.change == first.change)
        .then_some(first)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AcceptedDrafts {
    format: u16,
    campaign: [u8; 32],
    branch: [u8; 32],
    choices: Vec<CampaignDraftCandidate>,
    resolved: BTreeSet<[u8; 32]>,
}

impl AcceptedDrafts {
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        let saved: Self = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
        if saved.format != FORMAT {
            return Err("unsupported collaborative draft format".into());
        }
        if saved
            .choices
            .windows(2)
            .any(|pair| pair[0].change.target() >= pair[1].change.target())
            || saved
                .choices
                .iter()
                .any(|choice| !saved.resolved.contains(&choice.id))
        {
            return Err("invalid accepted draft index".into());
        }
        Ok(saved)
    }
}

/// A replica or reopened host reads the accepted authoring choices without the
/// original draft log. This API does not install geometry or invoke dialogue.
pub fn accepted_drafts(save: &WorldSave) -> Result<Vec<CampaignDraftCandidate>, String> {
    accepted_drafts_from_sections(&save.sections)
}

/// Read accepted choices without copying a world or opening its author log.
pub fn accepted_drafts_from_sections(
    sections: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<CampaignDraftCandidate>, String> {
    let Some(bytes) = sections.get(CAMPAIGN_DRAFT_SECTION) else {
        return Ok(Vec::new());
    };
    Ok(AcceptedDrafts::decode(bytes)?.choices)
}

#[cfg(any(test, feature = "campaign-p2p-net"))]
impl<B: Backend> CampaignSpace<B> {
    #[cfg(test)]
    pub async fn draft_cut(&self, host: &FamilyHost) -> Result<CampaignDraftCut, String> {
        host.ensure_confirmed()?;
        let operations = self.operations().await.map_err(|error| error.to_string())?;
        host.ensure_confirmed()?;
        let world_revision = host.revision()?;
        let saved =
            self.accepted_drafts(host.world().section(CAMPAIGN_DRAFT_SECTION)?.as_deref())?;
        cut(world_revision, &operations, &saved)
    }

    /// Record reviewed authoring choices through the ordinary host sequencer.
    /// No part of a batch lands if any target or candidate set went stale.
    #[cfg(test)]
    pub async fn resolve_drafts(
        &self,
        host: &FamilyHost,
        expected_revision: u64,
        choices: &[CampaignDraftResolution],
    ) -> Result<(), String> {
        host.ensure_confirmed()?;
        let operations = self.operations().await.map_err(|error| error.to_string())?;
        let revision = host.revision()?;
        if revision != expected_revision {
            return Err("stale collaborative draft revision".into());
        }
        let world = host.world();
        world.product_sections(world.cut()?, |_, sections| {
            let mut next = sections.clone();
            self.prepare_choices(&mut next, revision, &operations, choices)?;
            Ok(((), next))
        })
    }

    #[cfg(feature = "campaign-p2p-net")]
    pub(super) fn reviewed_drafts(
        &self,
        sections: &BTreeMap<String, Vec<u8>>,
        revision: u64,
        operations: &[Operation<CampaignExt>],
    ) -> Result<CampaignDraftCut, String> {
        let saved =
            self.accepted_drafts(sections.get(CAMPAIGN_DRAFT_SECTION).map(Vec::as_slice))?;
        cut(revision, operations, &saved)
    }

    pub(super) fn prepare_choices(
        &self,
        sections: &mut BTreeMap<String, Vec<u8>>,
        revision: u64,
        operations: &[Operation<CampaignExt>],
        choices: &[CampaignDraftResolution],
    ) -> Result<(), String> {
        let mut saved =
            self.accepted_drafts(sections.get(CAMPAIGN_DRAFT_SECTION).map(Vec::as_slice))?;
        let mut view = cut(revision, operations, &saved)?;
        let mut changes = false;
        for choice in choices {
            let candidates = view
                .candidates
                .remove(&choice.target)
                .ok_or("draft target is no longer open")?;
            let current: BTreeSet<_> = candidates.iter().map(|candidate| candidate.id).collect();
            if current != choice.reviewed {
                return Err("draft alternatives changed since review".into());
            }
            let winner = candidates
                .into_iter()
                .find(|candidate| candidate.id == choice.chosen)
                .ok_or("the selected draft is not in the reviewed alternatives")?;
            view.accepted.insert(choice.target.clone(), winner);
            saved.resolved.extend(current);
            changes = true;
        }
        if changes {
            let mut orders = BTreeSet::new();
            let mut equipped = BTreeSet::new();
            for candidate in view.accepted.values() {
                if let CampaignDraftChange::DialogueOrder {
                    dialogue, order, ..
                } = &candidate.change
                {
                    if !orders.insert((dialogue, order)) {
                        return Err("resolve dialogue options to distinct order keys".into());
                    }
                }
                if let CampaignDraftChange::EquipmentSlot {
                    item: Some(item), ..
                } = &candidate.change
                {
                    if !equipped.insert(item) {
                        return Err("resolve the item's conflicting equipment slots".into());
                    }
                }
            }
            saved.choices = view.accepted.into_values().collect();
            sections.insert(
                CAMPAIGN_DRAFT_SECTION.into(),
                serde_json::to_vec(&saved).map_err(|error| error.to_string())?,
            );
        }
        Ok(())
    }

    fn accepted_drafts(&self, bytes: Option<&[u8]>) -> Result<AcceptedDrafts, String> {
        let saved = bytes
            .map(AcceptedDrafts::decode)
            .transpose()?
            .unwrap_or_else(|| AcceptedDrafts {
                format: FORMAT,
                campaign: self.campaign_id(),
                branch: self.branch_id(),
                choices: Vec::new(),
                resolved: BTreeSet::new(),
            });
        if saved.campaign != self.campaign_id() || saved.branch != self.branch_id() {
            return Err(
                "collaborative draft checkpoint belongs to another campaign or branch".into(),
            );
        }
        Ok(saved)
    }
}

#[cfg(any(test, feature = "campaign-p2p-net"))]
fn cut(
    revision: u64,
    operations: &[Operation<CampaignExt>],
    saved: &AcceptedDrafts,
) -> Result<CampaignDraftCut, String> {
    let mut candidates: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for operation in operations {
        let id = *operation.hash.as_bytes();
        if saved.resolved.contains(&id) {
            continue;
        }
        if let CampaignCollaborationEvent::DraftProposed { change, .. } =
            space::decode_event(operation).map_err(|error| error.to_string())?
        {
            candidates
                .entry(change.target())
                .or_default()
                .push(CampaignDraftCandidate {
                    id,
                    author: space::stable_author(operation).map_err(|error| error.to_string())?,
                    change,
                });
        }
    }
    for choices in candidates.values_mut() {
        choices.sort_unstable_by_key(|candidate| candidate.id);
    }
    let accepted = saved
        .choices
        .iter()
        .cloned()
        .map(|candidate| (candidate.change.target(), candidate))
        .collect();
    Ok(CampaignDraftCut {
        world_revision: revision,
        candidates,
        accepted,
    })
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
