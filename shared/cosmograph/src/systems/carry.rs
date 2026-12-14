// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What a body's systems carry (rulings 560 to 565, 581 and 582), routed by
//! wing-functions: each living part a junction whose cells carry the
//! world's capacity a tick, a conduct cell by its part's cross-section over
//! the reference segment's; attachments joining parent and child both ways;
//! the sources supplying what a process asks by their cells, and each
//! effect part asking its share, all in one operation, so a part carries
//! everything bound for the parts beyond it.

use super::{filling, union};
use crate::{
    Result, anatomy,
    rules::{Measure, Role, Rules},
    schema::*,
};
use std::collections::{BTreeMap, BTreeSet};
use wing_functions::{Edge, FunctionalNetwork, Node, NodeId, NodeKind, PartRef};

const CONDUCT: &str = "function:conduct";
/// An attachment carries whatever its parts can; only cells limit a route.
const OPEN: u64 = u64::MAX / 4;

/// What one process's routes carried.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// What each effect part asked was carried to it, by part.
    pub parts: BTreeMap<PartId, u64>,
    pub total: u64,
}

/// What a part's cells carry a tick (560, 564, 565), nought where the world
/// sets no carriage.
pub fn capacity(h: anatomy::Half, p: &Part, rules: &Rules) -> u64 {
    let full = tissue_capacity(h, p, rules);
    if rules.local_reserve
        && let Some(last) = p.nourishment
    {
        return last.scale(full);
    }
    full
}

// Recovery uses the physical tissue, not yesterday's functional output:
// an unfed part may still be fed through its surviving cells.
fn tissue_capacity(h: anatomy::Half, p: &Part, rules: &Rules) -> u64 {
    let Some(c) = rules.carriage else { return 0 };
    let cells: u64 = p.cells.values().map(|n| u64::from(*n)).sum();
    let conduct = u64::from(p.cells.get(CONDUCT).copied().unwrap_or(0));
    let side = cube_root(rules.body().reference_segment_voxels.max(1));
    let face = u128::from(side * side).max(1);
    let section = anatomy::measure(h, Measure::CrossSection);
    let conducted = u128::from(conduct) * u128::from(c.per_cell) * section / face;
    let plain = u128::from(cells - conduct) * u128::from(c.per_cell);
    u64::try_from(plain + conducted).unwrap_or(u64::MAX)
}

/// The integer cube root: the reference segment's side, its face the
/// cross-section a conduct cell is measured against (25 voxels for
/// Mesocosm's 125, 565's reading).
fn cube_root(n: u64) -> u64 {
    let mut r = (n as f64).cbrt() as u64;
    while (r + 1).saturating_pow(3) <= n {
        r += 1;
    }
    while r > 0 && r.pow(3) > n {
        r -= 1;
    }
    r
}

fn node(id: u32, part: PartId) -> Node {
    Node {
        id: NodeId(id),
        kind: NodeKind::Effect { part: at(part) },
    }
}

fn at(part: PartId) -> PartRef {
    PartRef {
        subject: 0,
        part: part.0,
    }
}

/// What the systems `e` carries naming `function` in `role` carry of
/// `asks`, each effect part's share, in one operation (581). Sources supply
/// the asks' total by their cells of the function, every living part by all
/// its cells; `bitten` is the part a bite landed on. Nothing is carried
/// where no carried system names the function there.
pub fn carry(
    e: &Entity,
    rules: &Rules,
    (function, role): (&str, Role),
    asks: &BTreeMap<PartId, u64>,
    bitten: Option<PartId>,
) -> Result<Carried> {
    let Some(system) = union(e, function, role) else {
        return Ok(Carried::default());
    };
    let sources = filling(e, &system.sources, bitten);
    let effects = filling(e, &system.effects, bitten);
    let wanted: Vec<(PartId, u64)> = asks
        .iter()
        .filter(|(id, n)| **n > 0 && effects.contains(id))
        .map(|(id, n)| (*id, *n))
        .collect();
    let total: u64 = wanted.iter().map(|(_, n)| n).sum();
    let supply = supplies(e, &sources, function, total);
    route(e, rules, &wanted, supply, None)
}

type Amounts = BTreeMap<PartId, u64>;

/// An immutable plan for one member. Only after the debits and deliveries
/// land may the caller replace that member's routes with `Some(routes)`.
/// `None` leaves existing usage untouched, even on a blocked request.
#[derive(Default)]
pub(crate) struct NutrientPlan {
    pub parts: Amounts,
    pub debits: Amounts,
    pub routes: Option<Vec<RouteUse>>,
}

/// The map uses stable part IDs. The network indices live for one call only.
#[derive(Default)]
struct Budget {
    debits: Amounts,
    spent: Amounts,
}

/// Actual stores, rather than synthetic source shares, supply nutrient paths.
/// The receipts name precisely which part ledgers to debit and the junctions
/// used. Direct and fused transfers bypass the network in the caller.
pub(crate) fn nutrients(
    e: &Entity,
    rules: &Rules,
    asks: &Amounts,
    stores: &Amounts,
    tick: Tick,
) -> Result<NutrientPlan> {
    let wanted: Vec<_> = asks
        .iter()
        .filter(|(_, n)| **n != 0)
        .map(|(&id, &n)| (id, n))
        .collect();
    if wanted.is_empty() || stores.values().all(|n| *n == 0) {
        return Ok(NutrientPlan::default());
    }
    let shared = rules.continuity.as_ref().is_some_and(|c| c.work);
    let mut budget = Budget::default();
    if shared && let Some(work) = &e.work {
        for row in work.routes.iter().filter(|r| r.tick == tick) {
            if budget.spent.insert(row.part, row.amount).is_some() {
                return Err("duplicate nutrient junction use".into());
            }
        }
    }
    let supply = stores.iter().map(|(&id, &n)| (id, n)).collect();
    let delivered = route(e, rules, &wanted, supply, Some(&mut budget))?;
    let routes = (shared && delivered.total > 0).then(|| {
        budget
            .spent
            .into_iter()
            .map(|(part, amount)| RouteUse { tick, part, amount })
            .collect()
    });
    Ok(NutrientPlan {
        parts: delivered.parts,
        debits: budget.debits,
        routes,
    })
}

fn route(
    e: &Entity,
    rules: &Rules,
    wanted: &[(PartId, u64)],
    supply: Vec<(PartId, u64)>,
    budget: Option<&mut Budget>,
) -> Result<Carried> {
    let living: Vec<PartId> = e.living().map(|(id, _)| id).collect();
    let index: BTreeMap<PartId, u32> = living
        .iter()
        .enumerate()
        .map(|(i, id)| (*id, u32::try_from(i).unwrap_or(u32::MAX)))
        .collect();
    let (jin, jout) = (|i: u32| 2 * i, |i: u32| 2 * i + 1);
    let mut nodes = vec![];
    let mut edges = vec![];
    let mut junctions = Vec::new();
    for (id, &i) in &index {
        nodes.extend([node(jin(i), *id), node(jout(i), *id)]);
        let room = if let Some(b) = &budget {
            // Losing cells mid-tick can lower capacity below earlier use.
            // Rebuilding this path must not lend back any of that use.
            let spent = b.spent.get(id).copied().unwrap_or_default();
            tissue_capacity(e.extent(*id), &e.parts[id], rules).saturating_sub(spent)
        } else {
            capacity(e.extent(*id), &e.parts[id], rules)
        };
        if room > 0 {
            if budget.is_some() {
                junctions.push((edges.len(), *id));
            }
            edges.push(edge(jin(i), jout(i), room));
        }
        if let Some(&j) = e.parent_of(*id).and_then(|q| index.get(&q)) {
            edges.extend([edge(jout(j), jin(i), OPEN), edge(jout(i), jin(j), OPEN)]);
        }
    }
    if wanted
        .iter()
        .chain(supply.iter())
        .any(|(id, n)| *n > 0 && !index.contains_key(id))
    {
        return Err("missing live carriage endpoint".into());
    }
    let mut next = 2 * u32::try_from(living.len()).unwrap_or(u32::MAX);
    let mut origins = BTreeMap::new();
    for (id, charge) in supply.into_iter().filter(|(_, c)| *c > 0) {
        if budget.is_some() {
            origins.insert(NodeId(next), id);
        }
        nodes.push(Node {
            id: NodeId(next),
            kind: NodeKind::Source {
                part: at(id),
                capacity: charge,
                charge,
            },
        });
        edges.push(edge(next, jin(index[&id]), charge));
        next += 1;
    }
    let mut network = FunctionalNetwork::new(nodes, edges).map_err(|e| e.to_string())?;
    let sites: Vec<(NodeId, u64)> = wanted
        .iter()
        .map(|(id, n)| (NodeId(jout(index[id])), *n))
        .collect();
    let live: BTreeSet<PartRef> = living.iter().map(|id| at(*id)).collect();
    let hops = u32::try_from(network.edges.len()).unwrap_or(u32::MAX);
    let (receipt, used) = network
        .carry_with_usage(&sites, hops, &live)
        .map_err(|e| e.to_string())?;
    if let Some(b) = budget {
        for debit in &receipt.supplied_by {
            b.debits.insert(origins[&debit.source], debit.amount);
        }
        for (edge, part) in junctions {
            if used[edge] > 0 {
                let spent = b.spent.entry(part).or_default();
                *spent = spent
                    .checked_add(used[edge])
                    .ok_or("nutrient route use overflow")?;
            }
        }
    }
    let parts: BTreeMap<PartId, u64> = wanted
        .iter()
        .zip(&receipt.delivered)
        .map(|((id, _), (_, n))| (*id, *n))
        .collect();
    Ok(Carried {
        total: parts
            .values()
            .try_fold(0u64, |sum, n| sum.checked_add(*n))
            .ok_or("carriage total overflow")?,
        parts,
    })
}

fn edge(from: u32, to: u32, capacity: u64) -> Edge {
    Edge {
        from: NodeId(from),
        to: NodeId(to),
        capacity,
    }
}

/// `total` split over the source parts by their cells of `function`, or by
/// all their cells where the sources are every living part, the units left
/// over to the parts first in order.
fn supplies(
    e: &Entity,
    sources: &BTreeSet<PartId>,
    function: &str,
    total: u64,
) -> Vec<(PartId, u64)> {
    let cells = |p: &Part| -> u64 {
        match p.cells.get(function) {
            Some(n) => u64::from(*n),
            None => p.cells.values().map(|n| u64::from(*n)).sum(),
        }
    };
    let weights: Vec<(PartId, u64)> = sources
        .iter()
        .map(|id| (*id, cells(&e.parts[id])))
        .collect();
    let all: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    if all == 0 {
        return vec![];
    }
    let mut out: Vec<(PartId, u64)> = weights
        .iter()
        .map(|(id, w)| (*id, (u128::from(*w) * u128::from(total) / all) as u64))
        .collect();
    let mut left = total - out.iter().map(|(_, n)| n).sum::<u64>();
    for ((_, n), (_, w)) in out.iter_mut().zip(&weights) {
        if left > 0 && *w > 0 {
            *n += 1;
            left -= 1;
        }
    }
    out
}
