//! Authorized, signed deltas for collaborative unbounded counters. Live stock
//! and other bounded quantities remain native host actions.

use cosmograph_host::save::WorldSave;

use super::*;
use crate::family::FamilyHost;

pub const CAMPAIGN_COUNTER_SECTION: &str = "isocosm/collaborative-counters";
const FORMAT: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CounterCheckpoint {
    format: u16,
    campaign: [u8; 32],
    branch: [u8; 32],
    counted: BTreeSet<[u8; 32]>,
    values: BTreeMap<String, i128>,
}

impl CounterCheckpoint {
    pub fn from_save(save: &WorldSave) -> Result<Option<Self>, String> {
        save.sections
            .get(CAMPAIGN_COUNTER_SECTION)
            .map(|bytes| Self::decode(bytes))
            .transpose()
    }

    pub fn value(&self, name: &str) -> i128 {
        self.values.get(name).copied().unwrap_or_default()
    }

    fn decode(bytes: &[u8]) -> Result<Self, String> {
        let checkpoint: Self = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
        if checkpoint.format != FORMAT {
            return Err("unsupported collaborative counter checkpoint".into());
        }
        Ok(checkpoint)
    }
}

impl<B: Backend> CampaignSpace<B> {
    /// Fold the scoped authoring lane after its independent writer checks.
    /// An electorate is not an author group. Previously counted work remains
    /// accepted even after an author loses permission to submit new deltas.
    #[cfg(test)]
    pub(crate) async fn publish_counters(
        &self,
        host: &FamilyHost,
    ) -> Result<CounterCheckpoint, String> {
        let operations = self.operations().await.map_err(|error| error.to_string())?;
        self.publish_counter_operations(host, operations)
    }

    #[cfg(any(test, feature = "campaign-p2p-net"))]
    pub(crate) fn publish_counter_operations(
        &self,
        host: &FamilyHost,
        operations: Vec<Operation<CampaignExt>>,
    ) -> Result<CounterCheckpoint, String> {
        host.ensure_confirmed()?;
        let world = host.world();
        world.product_sections(world.cut()?, |_, sections| {
            let mut checkpoint = sections
                .get(CAMPAIGN_COUNTER_SECTION)
                .map(|bytes| CounterCheckpoint::decode(bytes))
                .transpose()?
                .unwrap_or_else(|| CounterCheckpoint {
                    format: FORMAT,
                    campaign: self.campaign_id(),
                    branch: self.branch_id(),
                    counted: BTreeSet::new(),
                    values: BTreeMap::new(),
                });
            if checkpoint.campaign != self.campaign_id() || checkpoint.branch != self.branch_id() {
                return Err("counter checkpoint belongs to another campaign or branch".into());
            }
            for operation in operations {
                let CampaignCollaborationEvent::CounterChanged { counter, delta, .. } =
                    space::decode_event(&operation).map_err(|error| error.to_string())?
                else {
                    continue;
                };
                if !checkpoint.counted.insert(*operation.hash.as_bytes()) {
                    continue;
                }
                let total = checkpoint.values.entry(counter).or_default();
                *total = total
                    .checked_add(i128::from(delta))
                    .ok_or("collaborative counter cannot be represented")?;
            }
            let mut next = sections.clone();
            next.insert(
                CAMPAIGN_COUNTER_SECTION.into(),
                serde_json::to_vec(&checkpoint).map_err(|error| error.to_string())?,
            );
            Ok((checkpoint, next))
        })
    }
}
