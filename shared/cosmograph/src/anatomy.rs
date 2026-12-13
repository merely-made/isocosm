// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A body's matter in its parts (the anatomy brief, rulings 459, 460, 463,
//! 464, 493, 494 and 504). A part with extents keeps its own ledger, its
//! cells and their mass read from its box; a body's own lineage's matter
//! lives in those parts, its totals being readings of them. Takes spread over
//! the parts by what each holds, gives by the room each has below what it
//! may hold, the reserve only in the cells that store, units left over going
//! to the largest remainders in part order. A body with no such part keeps
//! its entity ledger, as bodies did before parts held matter.

use crate::{
    Result,
    meaning::{credit, debit},
    rules::{AccountKind, BodyRules, Measure, Rules},
    schema::*,
};

pub mod root_store;

/// What each part of a body may still take in an act whose carriage bound
/// it (ruling 581): a part not named takes nothing.
pub type Caps = std::collections::BTreeMap<PartId, u64>;

pub(crate) const STORE: &str = "function:store";
pub(crate) const REPRODUCE: &str = "function:reproduce";

/// A part's half-extents, as isometer's document holds them (674).
pub type Half = [i32; 3];

/// Each axis's extent in voxels, `2|h| + 1`.
fn axes(h: Half) -> [u128; 3] {
    h.map(|h| 2 * u128::from(h.unsigned_abs()) + 1)
}

/// The axes longest first.
fn sorted(h: Half) -> [u128; 3] {
    let mut a = axes(h);
    a.sort_unstable_by(|x, y| y.cmp(x));
    a
}

pub fn voxels(h: Half) -> u128 {
    axes(h).iter().product()
}

/// Mesocosm's lattice (ruling 460): along each axis one cell per two voxels
/// of half-extent, plus one, at most four an axis.
pub fn capacity(h: Half) -> u32 {
    let axis = |h: i32| (h.unsigned_abs().max(1) / 2 + 1).clamp(1, 4);
    h.iter().map(|h| axis(*h)).product()
}

/// The cells of a part's lattice it still has: its capacity less those
/// lost for good (706).
pub fn living_cells(h: Half, p: &Part) -> u32 {
    capacity(h).saturating_sub(p.lost.len() as u32)
}

/// The part's adult mass: its voxels priced at the reference mass a
/// segment, at least a milligram.
pub fn ceiling(h: Half, b: BodyRules) -> u64 {
    let priced =
        voxels(h) * u128::from(b.reference_mass_mg) / u128::from(b.reference_segment_voxels.max(1));
    u64::try_from(priced).unwrap_or(u64::MAX).max(1)
}

/// What one cell weighs: the adult mass over the cells.
pub fn cell_mass(h: Half, b: BodyRules) -> u64 {
    (ceiling(h, b) / u64::from(capacity(h))).max(1)
}

pub fn measure(h: Half, m: Measure) -> u128 {
    let [a, b, c] = sorted(h);
    match m {
        Measure::Length => a,
        Measure::Area => a * b,
        Measure::CrossSection => b * c,
        Measure::Volume => a * b * c,
    }
}

/// What `function` takes of a measurement: the part's in proportion to the
/// cells it holds there, floored.
pub fn share_of(h: Half, p: &Part, function: &str, m: Measure) -> u128 {
    let cells = u128::from(p.cells.get(function).copied().unwrap_or(0));
    measure(h, m) * cells / u128::from(capacity(h))
}

/// The part a body senses from most (case 1143): its living part holding
/// the most `function:sense` cells, the lowest id on a tie; `None` where no
/// living part senses. First person's eye sits on it.
pub fn sensing_part(e: &Entity) -> Option<PartId> {
    e.living()
        .filter_map(|(id, p)| p.cells.get("function:sense").copied().filter(|n| *n > 0).map(|n| (n, id)))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|(_, id)| id)
}

/// A part's name (ruling 494): a declared tube or shell, a hollow a box
/// cannot show; otherwise its box read as isometer reads one, refined by
/// the tree, a rod with two or more children a branch and a point between a
/// parent and a child a joint.
pub fn name(e: &Entity, id: PartId) -> Option<&'static str> {
    e.parts.get(&id)?;
    match e.declared(id) {
        "part-shape:tube" => return Some("part-shape:tube"),
        "part-shape:shell" => return Some("part-shape:shell"),
        _ => {},
    }
    let boxed = boxed(e.extent(id));
    let children = e.children_of(id).len();
    Some(match boxed {
        "part-shape:rod" if children >= 2 => "part-shape:branch",
        "part-shape:point" if e.parent_of(id).is_some() && children >= 1 => "part-shape:joint",
        other => other,
    })
}

/// The name a box alone reads, as isometer's classifier reads one.
pub fn boxed(half_extent: [i32; 3]) -> &'static str {
    let h = half_extent.map(|h| h.unsigned_abs().max(1));
    let (max, min) = (h.iter().max().copied(), h.iter().min().copied());
    let (max, min) = (max.unwrap_or(1), min.unwrap_or(1));
    let long = h.iter().filter(|d| **d * 2 >= max).count();
    match long {
        _ if max <= 1 => "part-shape:point",
        1 => "part-shape:rod",
        2 if min * 2 <= max => "part-shape:sheet",
        _ => "part-shape:lump",
    }
}

/// A lineage's own matter accounts: its tissue, reserve and provision.
#[derive(Clone, Debug, Default)]
pub struct Own {
    pub tissue: Option<Key>,
    pub reserve: Option<Key>,
    pub provision: Option<Key>,
}

pub fn own(rules: &Rules, lineage: &str) -> Own {
    let mut own = Own::default();
    for (key, kind) in &rules.accounts {
        let AccountKind::Matter {
            lineage: l,
            reserve,
            provision,
        } = kind
        else {
            continue;
        };
        let slot = match (l == lineage, reserve, provision) {
            (false, ..) => continue,
            (true, true, _) => &mut own.reserve,
            (true, _, true) => &mut own.provision,
            _ => &mut own.tissue,
        };
        slot.get_or_insert_with(|| key.clone());
    }
    own
}

/// Whether `key` is a reserve account.
fn reserve(rules: &Rules, key: &str) -> bool {
    matches!(
        rules.accounts.get(key),
        Some(AccountKind::Matter { reserve: true, .. })
    )
}

/// Whether `key` is a provision account (ruling 518).
fn provision(rules: &Rules, key: &str) -> bool {
    matches!(
        rules.accounts.get(key),
        Some(AccountKind::Matter {
            provision: true,
            ..
        })
    )
}

/// Whether `key` is the body's own lineage's matter and the body has parts
/// to hold it, so it lives in them.
pub fn anatomical(e: &Entity, rules: &Rules, key: &str) -> bool {
    if root_store::contract(e, rules, key).is_some() { return true; }
    let own = matches!(
        rules.accounts.get(key),
        Some(AccountKind::Matter { lineage, .. }) if *lineage == e.lineage
    ) || crate::rules::retained_tissue(e, rules, key);
    own && e.living().any(|(id, _)| e.bodied(id))
}

/// What a part may hold of `key` (rulings 463 and 518): its adult mass in
/// tissue, in reserve its store cells' mass, and in provision its
/// reproduce cells'.
pub fn bound(h: Half, p: &Part, rules: &Rules, key: &str) -> u64 {
    let b = rules.body();
    let cells = |function: &str| u64::from(p.cells.get(function).copied().unwrap_or(0));
    if reserve(rules, key) {
        cells(STORE).saturating_mul(cell_mass(h, b))
    } else if provision(rules, key) {
        cells(REPRODUCE).saturating_mul(cell_mass(h, b))
    } else {
        // A wound lowers the ceiling by the cells it took (706).
        let whole = u128::from(ceiling(h, b));
        let left = u128::from(living_cells(h, p));
        u64::try_from(whole * left / u128::from(capacity(h))).unwrap_or(u64::MAX)
    }
}

/// The parts that can hold matter, living and bodied, in part order, with
/// their half-extents.
fn bodies(e: &Entity) -> impl Iterator<Item = (PartId, Half, &Part)> {
    e.living()
        .filter(|(id, _)| e.bodied(*id))
        .map(|(id, p)| (id, e.extent(id), p))
}

/// What the body holds of `key`: its ledger's and its parts'.
pub fn held(e: &Entity, rules: &Rules, key: &str) -> u64 {
    let own = e.accounts.get(key).copied().unwrap_or(0);
    if !anatomical(e, rules, key) {
        return own;
    }
    bodies(e)
        .map(|(_, _, p)| p.matter.get(key).copied().unwrap_or(0))
        .fold(own, u64::saturating_add)
}

/// How much the body has room for of `key` in its parts.
pub fn room(e: &Entity, rules: &Rules, key: &str) -> u64 {
    room_within(e, rules, key, None)
}

/// The same within `caps`, where a carriage bound the act.
pub fn room_within(e: &Entity, rules: &Rules, key: &str, caps: Option<&Caps>) -> u64 {
    if let Some(room) = root_store::room(e, rules, key, caps) { return room; }
    bodies(e)
        .map(|(id, h, p)| capped(space(h, p, rules, key), id, caps))
        .fold(0, u64::saturating_add)
}

fn capped(room: u64, id: PartId, caps: Option<&Caps>) -> u64 {
    match caps {
        Some(c) => room.min(c.get(&id).copied().unwrap_or(0)),
        None => room,
    }
}

/// What one part has room for of `key`: below what it may hold, its room
/// for tissue shrunk by all the tissue it keeps, of other accounts and
/// other lineages, as an incorporated part keeps its donor's (ruling 544).
pub(crate) fn space(h: Half, p: &Part, rules: &Rules, key: &str) -> u64 {
    let held = p.matter.get(key).copied().unwrap_or(0);
    let room = bound(h, p, rules, key).saturating_sub(held);
    if reserve(rules, key) || provision(rules, key) {
        return room;
    }
    let tissue = p
        .matter
        .iter()
        .filter(|(k, _)| k.as_str() != key && !reserve(rules, k) && !provision(rules, k));
    room.saturating_sub(tissue.map(|(_, v)| *v).fold(0, u64::saturating_add))
}

/// `amount` split by `weights`: each its exact share floored, the units
/// left over to the largest remainders, ties in the order given.
pub(crate) fn apportion(weights: &[(PartId, u64)], amount: u64) -> Vec<(PartId, u64)> {
    let total: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    split_proportional(weights, total, u128::from(amount).min(total))
}

/// Distribute a bill rather than a bounded stock (1339).
pub(crate) fn proportions(weights: &[(PartId, u64)], amount: u64) -> Vec<(PartId, u64)> {
    let total: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    split_proportional(weights, total, u128::from(amount))
}

fn split_proportional(weights: &[(PartId, u64)], total: u128, wanted: u128) -> Vec<(PartId, u64)> {
    if total == 0 {
        return vec![];
    }
    let mut split: Vec<(PartId, u64, u128)> = weights
        .iter()
        .map(|(id, w)| {
            let product = u128::from(*w) * wanted;
            (*id, (product / total) as u64, product % total)
        })
        .collect();
    let assigned: u128 = split.iter().map(|s| u128::from(s.1)).sum();
    let mut order: Vec<usize> = (0..split.len()).collect();
    order.sort_by(|a, b| split[*b].2.cmp(&split[*a].2));
    for &i in order.iter().take((wanted - assigned) as usize) {
        split[i].1 += 1;
    }
    split
        .into_iter()
        .filter(|s| s.1 > 0)
        .map(|s| (s.0, s.1))
        .collect()
}

/// Takes `amount` of the body's own `key` from its parts, by what each
/// holds (ruling 464). `None` where the key does not live in parts.
pub fn take(
    e: &mut Entity,
    rules: &Rules,
    key: &str,
    amount: u64,
) -> Option<Result<Vec<(PartId, u64)>>> {
    take_within(e, rules, key, amount, None)
}

/// The same where a carriage bound the act: what leaves a part frees as
/// much of what it may take in.
pub fn take_within(
    e: &mut Entity,
    rules: &Rules,
    key: &str,
    amount: u64,
    caps: Option<&mut Caps>,
) -> Option<Result<Vec<(PartId, u64)>>> {
    if root_store::contract(e, rules, key).is_some() {
        return root_store::take(e, rules, key, amount, caps);
    }
    if !anatomical(e, rules, key) {
        return None;
    }
    let weights: Vec<(PartId, u64)> = bodies(e)
        .map(|(id, _, p)| (id, p.matter.get(key).copied().unwrap_or(0)))
        .collect();
    let total: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    if total < u128::from(amount) {
        return Some(Err(format!("insufficient {key}")));
    }
    let split = apportion(&weights, amount);
    if let Some(caps) = caps {
        for (id, n) in &split {
            let slot = caps.entry(*id).or_default();
            *slot = slot.saturating_add(*n);
        }
    }
    Some(apply(e, key, &split, debit).map(|()| split))
}

/// Gives `amount` of the body's own `key` to its parts, by the room each
/// has below what it may hold (rulings 463 and 464), none overfilling.
pub fn give(
    e: &mut Entity,
    rules: &Rules,
    key: &str,
    amount: u64,
) -> Option<Result<Vec<(PartId, u64)>>> {
    give_within(e, rules, key, amount, None)
}

/// The same within `caps`, where a carriage bound the act (581), each part
/// taking no more than what reached it.
pub fn give_within(
    e: &mut Entity,
    rules: &Rules,
    key: &str,
    amount: u64,
    mut caps: Option<&mut Caps>,
) -> Option<Result<Vec<(PartId, u64)>>> {
    if root_store::contract(e, rules, key).is_some() {
        return root_store::give(e, rules, key, amount, caps);
    }
    if !anatomical(e, rules, key) {
        return None;
    }
    let weights: Vec<(PartId, u64)> = bodies(e)
        .map(|(id, h, p)| (id, capped(space(h, p, rules, key), id, caps.as_deref())))
        .collect();
    let room: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    if room < u128::from(amount) {
        return Some(Err(format!("no room in the body for {amount} of {key}")));
    }
    let split = apportion(&weights, amount);
    if let Some(caps) = caps.as_deref_mut() {
        for (id, n) in &split {
            let slot = caps.entry(*id).or_default();
            *slot = slot.saturating_sub(*n);
        }
    }
    Some(apply(e, key, &split, credit).map(|()| split))
}

pub(crate) fn take_parts(e: &mut Entity, key: &str, split: &[(PartId, u64)], caps: Option<&mut Caps>) -> Result<()> {
    apply(e, key, split, debit)?;
    if let Some(caps) = caps {
        for &(id, amount) in split {
            let slot = caps.entry(id).or_default();
            *slot = slot.saturating_add(amount);
        }
    }
    Ok(())
}

fn apply(
    e: &mut Entity,
    key: &str,
    split: &[(PartId, u64)],
    f: fn(&mut Ledger, &str, u64) -> Result<()>,
) -> Result<()> {
    for (id, amount) in split {
        let part = e.part_mut(id).ok_or("routed part missing")?;
        f(&mut part.matter, key, *amount)?;
    }
    Ok(())
}

/// Whether a bite can reach part `id` (1110): a living plant's parts above
/// ground, those whose lowest point stands at or above its root's top, its
/// root and what lies level with it being underground; every part of an
/// animal or a carcass. Read for now only of a plant whose root stores
/// (1114); other bodied worlds keep their bites as recorded.
pub fn exposed(e: &Entity, id: PartId) -> bool {
    if !e.alive || e.kingdom != "kingdom:flora" {
        return true;
    }
    let Some(b) = &e.body else { return true };
    if !e.parts.get(&b.root).is_some_and(|p| p.cells.contains_key(STORE)) {
        return true;
    }
    let top = |p: PartId| b.world_offset(p).zip(b.part(p)).map(|(at, part)| at[1] + 2 * part.half_extent[1]);
    match (b.world_offset(id), top(b.root)) {
        (Some(at), Some(ground)) => id != b.root && at[1] >= ground,
        _ => true,
    }
}

/// The part a bite lands on (ruling 459): drawn by what each holds of the
/// accounts the meal names, `draw` choosing among them. `None` where the
/// body keeps no matter in parts.
pub fn bitten(e: &Entity, of: &[Key], draw: u64) -> Option<PartId> {
    bite(e, of, draw, |id| exposed(e, id))
}

/// The native draw with saved geometric exposure (1110). Unopted bodies
/// take exactly the historical draw above.
pub(crate) fn bitten_with_rules(e: &Entity, rules: &Rules, of: &[Key], draw: u64) -> Option<PartId> {
    match root_store::ground(e, rules) {
        Some(y) => bite(e, of, draw, |id| root_store::above(e, id, y)),
        None => bitten(e, of, draw),
    }
}

fn bite(e: &Entity, of: &[Key], draw: u64, exposed: impl Fn(PartId) -> bool) -> Option<PartId> {
    let weights: Vec<(PartId, u64)> = bodies(e)
        .filter(|(id, _, _)| exposed(*id))
        .map(|(id, _, p)| {
            let edible = of.iter().filter_map(|k| p.matter.get(k)).sum::<u64>();
            (id, edible)
        })
        .collect();
    let total: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    if total == 0 {
        return None;
    }
    let mut point = u128::from(draw) % total;
    for (id, w) in weights {
        if point < u128::from(w) {
            return Some(id);
        }
        point -= u128::from(w);
    }
    None
}

/// Every account the body holds, its parts' matter summed in: what its
/// planning and its totals read.
pub fn books(e: &Entity) -> Ledger {
    let mut books = e.accounts.clone();
    for p in e.parts.values() {
        for (k, v) in &p.matter {
            let slot = books.entry(k.clone()).or_default();
            *slot = slot.saturating_add(*v);
        }
    }
    books
}
