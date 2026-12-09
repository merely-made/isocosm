// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What a carve does to the people around it (destructible volumes brief
//! §11.6, Processes 2): a lot owned in a hunk's books is debited down to
//! what the hunk holds after the carve, and each owner of a debited lot
//! gains one deed against the acting body. A carve the owners authorized
//! through a project (`projects/consent.rs`) is work and makes no deed, and
//! neither does a hand outside the fiction (§12.1).

use super::work::Worked;
use crate::{
    Result,
    projects::{LotAt, Owner, StockSource},
    schema::*,
    simulation::Simulation,
    social::{DeedKind, vocabulary},
};
use std::collections::{BTreeMap, BTreeSet};

/// The deed an owner gains against whoever debited its lot. Recorded where
/// the world's social vocabulary declares it.
pub const LOT_DEBITED: &str = "deed:lot-debited";

/// The lots a carve debited, each with what it keeps, and the owners owed
/// a deed.
#[derive(Default)]
pub(super) struct Debited {
    lots: Vec<(Key, u64)>,
    owners: BTreeSet<Id>,
}

impl Simulation {
    /// Whether `actor` works under a project whose owners include all of
    /// `owners` and have authorized it.
    fn authorized(&self, actor: Id, owners: &BTreeSet<Owner>) -> bool {
        self.state
            .projects
            .records
            .values()
            .any(|p| owners.is_subset(&p.owners) && self.project_authorized(p, actor))
    }

    /// The lots owned in each hunk `w` debited, each kept to what the hunk
    /// holds now in key order, and the owners owed a deed.
    pub(super) fn debit_lots(&self, w: &Worked, by: EditBy) -> Result<Debited> {
        let mut out = Debited::default();
        for ((site, hunk), _) in &w.debited {
            let now = w
                .books
                .get(site)
                .and_then(|b| b.get(hunk))
                .cloned()
                .unwrap_or_default();
            let source = StockSource::Hunk(*site, *hunk);
            let mut claimed: BTreeMap<&str, u64> = BTreeMap::new();
            for (key, held) in &self.state.projects.ownership {
                if held.current_source() != Some(source) {
                    continue;
                }
                let account = held.lot.account.as_str();
                let so_far = claimed.entry(account).or_default();
                let left = now
                    .get(account)
                    .copied()
                    .unwrap_or(0)
                    .saturating_sub(*so_far);
                let keep = held.lot.amount.min(left);
                *so_far += keep;
                if keep == held.lot.amount {
                    continue;
                }
                out.lots.push((key.clone(), keep));
                if let Some(actor) = by.body().filter(|a| !self.authorized(*a, &held.lot.owners)) {
                    out.owners
                        .extend(held.lot.owners.iter().filter_map(|o| match o {
                            Owner::Entity(id) if *id != actor => Some(*id),
                            _ => None,
                        }));
                }
            }
        }
        Ok(out)
    }

    /// Writes the debited lots, a lot debited to nothing closing, then
    /// records each owner's deed against the acting body.
    pub(super) fn settle_lots(&mut self, debited: Debited, by: EditBy) -> Result<()> {
        for (key, keep) in debited.lots {
            let held = self
                .state
                .projects
                .ownership
                .get_mut(&key)
                .ok_or("a debited lot is absent")?;
            held.lot.amount = keep;
            if keep == 0 {
                held.at = LotAt::Closed;
            }
        }
        let declared = vocabulary(&self.genesis.rules)
            .deeds
            .contains_key(LOT_DEBITED);
        let (Some(doer), true) = (by.body(), declared) else {
            return Ok(());
        };
        for owner in debited.owners {
            self.record_deed(doer, Some(owner), &DeedKind::new(LOT_DEBITED))?;
        }
        Ok(())
    }
}
