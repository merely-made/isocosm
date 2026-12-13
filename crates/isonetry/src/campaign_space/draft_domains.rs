//! Draft pack and inventory state. Neither writes live rules or moves stock.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum InventoryField {
    Name,
    Tags,
    Material,
    Condition,
    Location,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryValue {
    Text(Option<String>),
    Tags(BTreeSet<String>),
    Location(Option<cosmograph::schema::Id>),
}

impl InventoryField {
    pub(super) fn validate(self, value: &InventoryValue) -> Result<(), String> {
        match (self, value) {
            (Self::Location, InventoryValue::Location(None | Some(1..))) => Ok(()),
            (Self::Tags, InventoryValue::Tags(tags))
                if tags.iter().all(|tag| !tag.trim().is_empty()) =>
            {
                Ok(())
            },
            (Self::Name, InventoryValue::Text(Some(name))) if !name.trim().is_empty() => Ok(()),
            (Self::Condition | Self::Material, InventoryValue::Text(value))
                if value.as_ref().is_none_or(|text| !text.trim().is_empty()) =>
            {
                Ok(())
            },
            _ => Err("inventory draft value does not match its field".into()),
        }
    }
}

/// An exact new authoring corpus after all reviewed edits at a pack pin have
/// been applied. Publication/installation of an edition remains a separate
/// pinned pack operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackDraftVersion {
    pub pack: String,
    pub records: BTreeMap<String, Vec<u8>>,
    pub hash: String,
}

impl PackDraftVersion {
    pub fn exact(pack: String, records: BTreeMap<String, Vec<u8>>) -> Result<Self, String> {
        if pack.trim().is_empty()
            || records
                .iter()
                .any(|(id, bytes)| id.trim().is_empty() || bytes.is_empty())
        {
            return Err("a pack draft needs a pack id and nonempty addressed records".into());
        }
        let hash = cosmograph::digest(&("isocosm-pack-authoring/v1", &pack, &records));
        Ok(Self {
            pack,
            records,
            hash,
        })
    }
}

impl CampaignDraftCut {
    /// Apply the accepted records at the exact base. Any still-open edits at
    /// that base must be reviewed before issuing a new content address.
    pub fn pack_version(&self, base: &PackDraftVersion) -> Result<PackDraftVersion, String> {
        if PackDraftVersion::exact(base.pack.clone(), base.records.clone())?.hash != base.hash {
            return Err("the supplied pack corpus differs from its exact version".into());
        }
        let matches_base = |target: &CampaignDraftTarget| {
            matches!(target,
            CampaignDraftTarget::PackRecord { pack, base: hash, .. } if pack == &base.pack && hash == &base.hash)
        };
        if self.candidates.keys().any(matches_base) {
            return Err(
                "review the pack's unresolved record edits before issuing a version".into(),
            );
        }
        let mut records = base.records.clone();
        for candidate in self.accepted.values() {
            let CampaignDraftChange::PackRecord {
                pack,
                base: hash,
                record,
                bytes,
            } = &candidate.change
            else {
                continue;
            };
            if pack != &base.pack || hash != &base.hash {
                continue;
            }
            match bytes {
                Some(bytes) => {
                    records.insert(record.clone(), bytes.clone());
                },
                None => {
                    records.remove(record);
                },
            }
        }
        PackDraftVersion::exact(base.pack.clone(), records)
    }

    /// Retain each independently accepted metadata field or equipment slot
    /// and overlay only unambiguous pending values. Competing alternatives
    /// stay in `candidates` for the same reviewed-cut resolution as maps.
    pub fn inventory_preview(&self) -> Vec<CampaignDraftChange> {
        self.preview()
            .into_values()
            .filter_map(|candidate| match &candidate.change {
                change @ (CampaignDraftChange::InventoryField { .. }
                | CampaignDraftChange::EquipmentSlot { .. }) => Some(change.clone()),
                _ => None,
            })
            .collect()
    }
}
