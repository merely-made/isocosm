// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What a carve does to the people around it (destructible volumes brief
//! §11.6, Processes 2). A lot owned in a carved hunk's books divides over
//! the pieces the carve left by their shares of the books, each piece with a
//! new id holding a lot keyed from the old, and only the cut's share is
//! debited (the hunks plan's D6); a lot in a hunk taken whole is debited to
//! what the id holds after. Each owner of a debited lot gains one deed
//! against the acting body, a polity's deed going toward each member of its
//! electorate (D7). A carve the owners authorized through a project
//! (`projects/consent.rs`) is work and makes no deed, and neither does a
//! hand outside the fiction (§12.1).

use super::books::divide;
use super::work::{Debit, Worked};
use crate::{
    Result,
    projects::{DecisionPolicy, LotAt, OwnedLot, Owner, StockLot, StockSource},
    schema::*,
    simulation::Simulation,
    social::{DeedKind, vocabulary},
};
use isometer_core::hunk::HunkId;
use std::collections::{BTreeMap, BTreeSet};

/// The deed an owner gains against whoever debited its lot. Recorded where
/// the world's social vocabulary declares it.
pub const LOT_DEBITED: &str = "deed:lot-debited";

/// What a carve did to the lots it met: each lot kept, with its amount and
/// where it lies now; the lots made for pieces with new ids; and the bodies
/// owed a deed.
#[derive(Default)]
pub(super) struct Debited {
    lots: Vec<(Key, u64, LotAt)>,
    made: Vec<OwnedLot>,
    owners: BTreeSet<Id>,
}

/// A divided lot's key on the piece that took id `child`.
fn piece_key(key: &str, child: HunkId) -> Key {
    format!("{key}#{}", child.0)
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

    /// The bodies a deed goes toward for `lot`'s owners, `actor` aside: an
    /// owning body, and each living member of an owning polity's
    /// electorate (D7), by the lot's decision policy for it: its named
    /// representatives, or its members.
    fn owed(&self, lot: &StockLot, actor: Id) -> BTreeSet<Id> {
        let mut out = BTreeSet::new();
        for owner in &lot.owners {
            match owner {
                Owner::Entity(id) => {
                    out.insert(*id);
                },
                Owner::Polity(id) => {
                    let Some(polity) = self.state.polities.get(id).filter(|p| p.ended_by.is_none())
                    else {
                        continue;
                    };
                    let electorate = match lot.collectives.get(id) {
                        Some(DecisionPolicy::Representatives { actors, .. }) => actors,
                        _ => &polity.constitution.members,
                    };
                    out.extend(
                        electorate
                            .iter()
                            .filter(|m| self.state.population.get(**m).is_some_and(|e| e.alive)),
                    );
                },
            }
        }
        out.remove(&actor);
        out
    }

    /// What `w` did to the lots owned in each hunk it took books from, and
    /// the bodies owed a deed.
    pub(super) fn debit_lots(&self, w: &Worked, by: EditBy) -> Result<Debited> {
        let mut out = Debited::default();
        for debit in &w.debited {
            let source = StockSource::Hunk(debit.at.0, debit.at.1);
            let lots: Vec<(&Key, &OwnedLot)> = self
                .state
                .projects
                .ownership
                .iter()
                .filter(|(_, held)| held.current_source() == Some(source))
                .collect();
            let cut = match debit.left.is_empty() {
                true => self.taken(w, debit, &lots, &mut out),
                false => self.divided(debit, &lots, &mut out),
            };
            for (_, held) in lots.iter().filter(|(key, _)| cut.contains(*key)) {
                if let Some(actor) = by.body().filter(|a| !self.authorized(*a, &held.lot.owners)) {
                    out.owners.extend(self.owed(&held.lot, actor));
                }
            }
        }
        Ok(out)
    }

    /// A hunk taken whole or changed under its id: each lot kept to what
    /// the id holds now, in key order. Returns the lots debited.
    fn taken(
        &self,
        w: &Worked,
        debit: &Debit,
        lots: &[(&Key, &OwnedLot)],
        out: &mut Debited,
    ) -> BTreeSet<Key> {
        let now = w
            .books
            .get(&debit.at.0)
            .and_then(|b| b.get(&debit.at.1))
            .cloned()
            .unwrap_or_default();
        let mut claimed: BTreeMap<&str, u64> = BTreeMap::new();
        let mut cut = BTreeSet::new();
        for (key, held) in lots {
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
            let at = match keep {
                0 => LotAt::Closed,
                _ => held.at,
            };
            out.lots.push(((*key).clone(), keep, at));
            cut.insert((*key).clone());
        }
        cut
    }

    /// A carved hunk's lots over the pieces it left (D6): each lot divides
    /// by the cut's and the children's shares of its account in the books
    /// before, a child holding no more than its books do in key order. The
    /// child keeping the id keeps the lot's key, or the first child holding
    /// any of it where none does; every other child's share is a new lot
    /// keyed from the old. Returns the lots debited.
    fn divided(
        &self,
        debit: &Debit,
        lots: &[(&Key, &OwnedLot)],
        out: &mut Debited,
    ) -> BTreeSet<Key> {
        let (site, parent) = debit.at;
        let mut claimed: BTreeMap<(usize, &str), u64> = BTreeMap::new();
        let mut cut = BTreeSet::new();
        for (key, held) in lots {
            let account = held.lot.account.as_str();
            let of = |books: &Ledger| books.get(account).copied().unwrap_or(0);
            let children: Vec<u64> = debit.left.iter().map(|(_, share)| of(share)).collect();
            let before = of(&debit.before);
            let mut weights = vec![before.saturating_sub(children.iter().sum())];
            weights.extend(&children);
            let parts = divide(
                held.lot.amount,
                &weights,
                self.genesis.seed,
                site,
                parent,
                &format!("lot:{key}"),
            );
            let mut kept: Vec<(HunkId, u64)> = Vec::new();
            for (i, (id, _)) in debit.left.iter().enumerate() {
                let so_far = claimed.entry((i, account)).or_default();
                let keep = parts[i + 1].min(children[i].saturating_sub(*so_far));
                *so_far += keep;
                if keep > 0 {
                    kept.push((*id, keep));
                }
            }
            let total: u64 = kept.iter().map(|(_, n)| *n).sum();
            if total < held.lot.amount {
                cut.insert((*key).clone());
            }
            let keeper = kept
                .iter()
                .position(|(id, _)| *id == parent)
                .or((!kept.is_empty()).then_some(0));
            let Some(keeper) = keeper else {
                out.lots.push(((*key).clone(), 0, LotAt::Closed));
                continue;
            };
            let (id, amount) = kept.remove(keeper);
            let at = match id == parent {
                true => held.at,
                false => LotAt::Held(StockSource::Hunk(site, id)),
            };
            if amount != held.lot.amount || at != held.at {
                out.lots.push(((*key).clone(), amount, at));
            }
            for (id, amount) in kept {
                let source = StockSource::Hunk(site, id);
                out.made.push(OwnedLot {
                    lot: StockLot {
                        key: piece_key(key, id),
                        source,
                        amount,
                        ..held.lot.clone()
                    },
                    at: LotAt::Source,
                });
            }
        }
        cut
    }

    /// Writes the lots kept and made, a lot debited to nothing closing,
    /// then records each owed body's deed against the acting body.
    pub(super) fn settle_lots(&mut self, debited: Debited, by: EditBy) -> Result<()> {
        for (key, keep, at) in debited.lots {
            let held = self
                .state
                .projects
                .ownership
                .get_mut(&key)
                .ok_or("a debited lot is absent")?;
            held.lot.amount = keep;
            held.at = at;
        }
        for made in debited.made {
            let key = made.lot.key.clone();
            if self.state.projects.ownership.insert(key, made).is_some() {
                return Err("a divided lot's key is already held".into());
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
