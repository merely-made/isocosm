//! A transfer is an accepted control record in the existing World journal.

#[cfg(feature = "family-net")]
use super::FamilyHost;

pub(super) const LEASE_SECTION: &str = "isonetry:sequencer-handoff";

#[cfg(feature = "family-net")]
impl FamilyHost {
    pub(crate) fn handoff_head(&self) -> (u64, String) {
        (self.sequence(), self.journal.head_digest())
    }

    pub(crate) fn kept_handoff(&self) -> Result<Option<Vec<u8>>, String> {
        self.world.section(LEASE_SECTION)
    }

    pub(crate) fn frozen_handoff(&self) -> Result<Option<Vec<u8>>, String> {
        if self.journal.handoff_frozen() {
            self.kept_handoff()
        } else {
            Ok(None)
        }
    }

    pub(crate) fn publish_handoff(&self, head: (u64, &str), signed: Vec<u8>) -> Result<(), String> {
        if self.sequence() != head.0 || self.journal.head_digest() != head.1 {
            return Err("the handoff no longer names the last accepted record".into());
        }
        self.journal.publish_handoff(|| {
            self.world
                .product_sections(self.world.cut()?, |_, sections| {
                    let mut next = sections.clone();
                    next.insert(LEASE_SECTION.into(), signed);
                    Ok(((), next))
                })
        })
    }

    pub(crate) fn activate_verified_handoff(&self, signed: &[u8]) -> Result<(), String> {
        if self.kept_handoff()?.as_deref() != Some(signed) {
            return Err("the opened ledger did not accept this signed handoff".into());
        }
        self.journal.activate_handoff()
    }
}
