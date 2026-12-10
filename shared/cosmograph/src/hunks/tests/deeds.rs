// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A carve of an owned lot in a hunk yields exactly one deed per owner
//! against the carver, none when the owners authorized the work, and none
//! by a table hand (destructible volumes brief §11.6, §12.1); the lot
//! divides over the pieces by their shares of the books, only the cut
//! debited (the hunks plan's D6); and a polity's deed goes toward each
//! member of its electorate (D7). Each beside a control.

use super::*;
use crate::hunks::LOT_DEBITED;
use crate::projects::{
    DecisionPolicy, Electorate, LotAt, OwnedLot, Owner, OwnerDecision, Permission, Project,
    ProjectId, StockLot, StockSource,
};
use crate::social::{DeedRule, RECORDED, Vocabulary, processes};
use std::collections::{BTreeMap, BTreeSet};

fn social(g: &mut crate::simulation::Genesis) {
    let deeds = RECORDED
        .iter()
        .chain([&LOT_DEBITED])
        .map(|k| {
            (
                k.to_string(),
                DeedRule {
                    trust: -1,
                    affinity: -1,
                    phrase: k.to_string(),
                },
            )
        })
        .collect();
    let v = Vocabulary {
        crafts: BTreeSet::new(),
        deeds,
    };
    g.rules.processes.extend(processes(&v));
    g.rules.social = Some(v);
}

/// A living body other than the carver.
fn owner(f: &Fixture) -> Id {
    others(f, 1)[0]
}

/// `n` living bodies other than the carver.
fn others(f: &Fixture, n: usize) -> Vec<Id> {
    let p = &f.sim.state.population;
    let found: Vec<Id> = (0..p.next_id)
        .filter(|id| {
            *id != f.actor
                && p.get(*id)
                    .is_some_and(|e| e.alive && e.kingdom != "kingdom:world")
        })
        .take(n)
        .collect();
    assert_eq!(found.len(), n, "too few bodies");
    found
}

/// A resting block of rock `size` at a drawn place, and where it lies.
fn block(f: &mut Fixture, seed: u64, size: [u32; 3]) -> (HunkId, [i64; 3]) {
    let content = HunkContent::from_fn(size, |_| f.rock);
    let at = [
        20 + draw(seed, "x", 20) as i64,
        f.top + 1,
        20 + draw(seed, "z", 20) as i64,
    ];
    let id = f.put(
        &content,
        at,
        Rest::Resting {
            on: Support::Ground,
        },
        None,
    );
    (id, at)
}

/// Lot `key` of `amount` stone in hunk `id`, owned by `owners`.
fn own(f: &mut Fixture, key: &str, id: HunkId, amount: u64, owners: &[Owner]) {
    let lot = StockLot {
        key: key.into(),
        source: StockSource::Hunk(f.site, id),
        account: STONE.into(),
        amount,
        owners: owners.iter().copied().collect(),
        collectives: BTreeMap::new(),
    };
    f.sim.state.projects.ownership.insert(
        key.into(),
        OwnedLot {
            lot,
            at: LotAt::Source,
        },
    );
}

fn deeds_toward(f: &Fixture, toward: Id) -> usize {
    f.sim
        .state
        .events
        .values()
        .filter(|e| e.process == LOT_DEBITED && e.object == Some(toward))
        .count()
}

/// A project of `owner`'s whose owner has authorized `worker`.
fn consent(f: &mut Fixture, owner: Id, worker: Id) {
    let electorate = Electorate::Individuals {
        actors: BTreeSet::from([owner]),
        approvals: 1,
        constitution: None,
    };
    let decision = OwnerDecision {
        owner: Owner::Entity(owner),
        electorate,
        actors: BTreeSet::from([owner]),
        action: None,
    };
    let project = Project {
        definition: "project:test".into(),
        recipe: "recipe:test".into(),
        maker: worker,
        authority: owner,
        site: f.site,
        reserved: Ledger::new(),
        construction: Ledger::new(),
        progress: 0,
        steps: 1,
        authorized: BTreeSet::from([worker]),
        output: None,
        carrier: None,
        inputs: Vec::new(),
        owners: BTreeSet::from([Owner::Entity(owner)]),
        collectives: BTreeMap::new(),
        permissions: BTreeMap::from([(
            worker,
            Permission {
                granted: true,
                round: 1,
                proof: vec![decision],
                proposal: None,
                decisions: Vec::new(),
            },
        )]),
    };
    f.sim.state.projects.records.insert(ProjectId(1), project);
}

#[test]
fn a_carved_lot_yields_one_deed_per_owner_none_with_consent_none_by_a_table_hand() {
    for seed in 130..133 {
        for case in ["carve", "consent", "seat"] {
            let mut f = world_with(seed, social);
            let owner = owner(&f);
            let content = HunkContent::from_fn([4, 2, 2], |_| f.rock);
            let at = [
                20 + draw(seed, "x", 20) as i64,
                f.top + 1,
                20 + draw(seed, "z", 20) as i64,
            ];
            let id = f.put(
                &content,
                at,
                Rest::Resting {
                    on: Support::Ground,
                },
                None,
            );
            let whole = f.books(id)[STONE];
            for (key, amount) in [("lot:a", whole / 2), ("lot:b", whole / 4)] {
                let lot = StockLot {
                    key: key.into(),
                    source: StockSource::Hunk(f.site, id),
                    account: STONE.into(),
                    amount,
                    owners: BTreeSet::from([Owner::Entity(owner)]),
                    collectives: BTreeMap::new(),
                };
                f.sim.state.projects.ownership.insert(
                    key.into(),
                    OwnedLot {
                        lot,
                        at: LotAt::Source,
                    },
                );
            }
            if case == "consent" {
                let actor = f.actor;
                consent(&mut f, owner, actor);
            }
            let by = match case {
                "seat" => EditBy::Seat(9),
                _ => EditBy::Actor(f.actor),
            };
            // Cut three of the four columns: the kept piece holds a quarter.
            let cut = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: at,
                    max: [at[0] + 3, at[1] + 2, at[2] + 2],
                },
            };
            f.sim.edit_as(f.site, cut, by, MatterTo::Carver).unwrap();
            f.holds();
            let left = f.books(id).get(STONE).copied().unwrap_or(0);
            assert_eq!(left, whole / 4, "seed {seed}");
            // Each lot keeps the kept piece's share of it: a quarter.
            let lots = &f.sim.state.projects.ownership;
            assert_eq!(
                (lots["lot:a"].lot.amount, lots["lot:b"].lot.amount),
                (whole / 8, whole / 16),
                "seed {seed}: each lot keeps its share of what is held"
            );
            let expected = match case {
                "carve" => 1,
                _ => 0,
            };
            assert_eq!(deeds_toward(&f, owner), expected, "seed {seed}, {case}");
        }
    }
}

#[test]
fn a_lot_divides_over_the_pieces_by_their_book_shares_and_only_the_cut_is_debited() {
    for seed in 140..143 {
        for case in ["carve", "seat"] {
            let mut f = world_with(seed, social);
            let owner = owner(&f);
            let (id, at) = block(&mut f, seed, [6, 2, 2]);
            let whole = f.books(id)[STONE];
            own(&mut f, "lot:a", id, whole / 2, &[Owner::Entity(owner)]);
            own(&mut f, "lot:b", id, whole / 4, &[Owner::Entity(owner)]);
            let by = match case {
                "seat" => EditBy::Seat(9),
                _ => EditBy::Actor(f.actor),
            };
            // Cut the middle third: two pieces of a third each stay.
            let cut = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: [at[0] + 2, at[1], at[2]],
                    max: [at[0] + 4, at[1] + 2, at[2] + 2],
                },
            };
            f.sim.edit_as(f.site, cut, by, MatterTo::Carver).unwrap();
            f.holds();
            let pieces: Vec<HunkId> = f.table().hunks.keys().copied().collect();
            assert_eq!(pieces.len(), 2, "seed {seed}");
            assert!(pieces.contains(&id), "seed {seed}: one piece keeps the id");
            let other = *pieces.iter().find(|p| **p != id).unwrap();
            let lots = &f.sim.state.projects.ownership;
            for (key, amount) in [("lot:a", whole / 2), ("lot:b", whole / 4)] {
                let kept = &lots[key];
                let made = &lots[&format!("{key}#{}", other.0)];
                assert_eq!(kept.current_source(), Some(StockSource::Hunk(f.site, id)));
                assert_eq!(
                    made.current_source(),
                    Some(StockSource::Hunk(f.site, other))
                );
                assert_eq!(made.lot.owners, kept.lot.owners);
                assert_eq!(
                    (kept.lot.amount, made.lot.amount),
                    (amount / 3, amount / 3),
                    "seed {seed}, {key}: a third each, the cut's third debited"
                );
            }
            // No piece's lots claim more than its books hold.
            for piece in pieces {
                let claimed: u64 = lots
                    .values()
                    .filter(|l| l.current_source() == Some(StockSource::Hunk(f.site, piece)))
                    .map(|l| l.lot.amount)
                    .sum();
                assert!(claimed <= f.books(piece)[STONE], "seed {seed}");
            }
            let expected = match case {
                "carve" => 1,
                _ => 0,
            };
            assert_eq!(deeds_toward(&f, owner), expected, "seed {seed}, {case}");
        }
    }
}

#[test]
fn a_carve_of_a_politys_lot_yields_a_deed_toward_each_electorate_member() {
    const POLITY: Id = 900_000;
    for seed in 150..153 {
        for case in ["members", "representatives", "ended"] {
            let mut f = world_with(seed, social);
            let bodies = others(&f, 3);
            let (id, at) = block(&mut f, seed, [4, 2, 2]);
            let whole = f.books(id)[STONE];
            own(&mut f, "lot:hall", id, whole, &[Owner::Polity(POLITY)]);
            // The carver is a member too, and gains no deed toward itself.
            let members: BTreeSet<Id> = bodies[..2].iter().copied().chain([f.actor]).collect();
            f.sim.state.polities.insert(
                POLITY,
                Polity {
                    constitution: Constitution {
                        members,
                        governance: "governance:test".into(),
                        focus: BTreeSet::new(),
                        support_account: STONE.into(),
                        host: None,
                        founded_by: "test".into(),
                    },
                    accounts: Ledger::new(),
                    ended_by: (case == "ended").then(|| "test".into()),
                    authored: None,
                },
            );
            if case == "representatives" {
                let lot = &mut f
                    .sim
                    .state
                    .projects
                    .ownership
                    .get_mut("lot:hall")
                    .unwrap()
                    .lot;
                lot.collectives.insert(
                    POLITY,
                    DecisionPolicy::Representatives {
                        actors: BTreeSet::from([bodies[0]]),
                        approvals: 1,
                    },
                );
            }
            let cut = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: at,
                    max: [at[0] + 2, at[1] + 2, at[2] + 2],
                },
            };
            f.sim
                .edit_as(f.site, cut, EditBy::Actor(f.actor), MatterTo::Carver)
                .unwrap();
            f.holds();
            assert_eq!(
                f.sim.state.projects.ownership["lot:hall"].lot.amount,
                whole / 2,
                "seed {seed}, {case}: the lot is debited whoever owns it"
            );
            let toward: Vec<usize> = bodies.iter().map(|b| deeds_toward(&f, *b)).collect();
            let expected = match case {
                "members" => vec![1, 1, 0],
                "representatives" => vec![1, 0, 0],
                _ => vec![0, 0, 0],
            };
            assert_eq!(toward, expected, "seed {seed}, {case}");
            assert_eq!(deeds_toward(&f, f.actor), 0, "seed {seed}, {case}");
        }
    }
}
