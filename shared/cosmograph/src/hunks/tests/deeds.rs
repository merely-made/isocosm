// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A carve of an owned lot in a hunk yields exactly one deed per owner
//! against the carver, none when the owners authorized the work, and none
//! by a table hand (destructible volumes brief §11.6, §12.1).

use super::*;
use crate::hunks::LOT_DEBITED;
use crate::projects::{
    Electorate, LotAt, OwnedLot, Owner, OwnerDecision, Permission, Project, ProjectId, StockLot,
    StockSource,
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
    let p = &f.sim.state.population;
    (0..p.next_id)
        .find(|id| {
            *id != f.actor
                && p.get(*id)
                    .is_some_and(|e| e.alive && e.kingdom != "kingdom:world")
        })
        .expect("a second body")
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
            let lots = &f.sim.state.projects.ownership;
            assert_eq!(
                lots["lot:a"].lot.amount + lots["lot:b"].lot.amount,
                left,
                "seed {seed}: lots kept to what is held"
            );
            let expected = match case {
                "carve" => 1,
                _ => 0,
            };
            assert_eq!(deeds_toward(&f, owner), expected, "seed {seed}, {case}");
        }
    }
}
