use crate::{
    Result,
    meaning::{credit, debit},
    rules::{AccountKind, BodyRules, Measure, Rules},
    schema::*,
};

pub mod root_store;

pub type Caps = std::collections::BTreeMap<PartId, u64>;

pub(crate) const STORE: &str = "function:store";
pub(crate) const REPRODUCE: &str = "function:reproduce";

pub type Half = [i32; 3];

fn axes(h: Half) -> [u128; 3] {
    h.map(|h| 2 * u128::from(h.unsigned_abs()) + 1)
}

fn sorted(h: Half) -> [u128; 3] {
    let mut a = axes(h);
    a.sort_unstable_by(|x, y| y.cmp(x));
    a
}

pub fn voxels(h: Half) -> u128 {
    axes(h).iter().product()
}

pub fn capacity(h: Half) -> u32 {
    let axis = |h: i32| (h.unsigned_abs().max(1) / 2 + 1).clamp(1, 4);
    h.iter().map(|h| axis(*h)).product()
}

pub fn living_cells(h: Half, p: &Part) -> u32 {
    capacity(h).saturating_sub(p.lost.len() as u32)
}

pub fn ceiling(h: Half, b: BodyRules) -> u64 {
    let priced =
        voxels(h) * u128::from(b.reference_mass_mg) / u128::from(b.reference_segment_voxels.max(1));
    u64::try_from(priced).unwrap_or(u64::MAX).max(1)
}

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

pub fn share_of(h: Half, p: &Part, function: &str, m: Measure) -> u128 {
    let cells = u128::from(p.cells.get(function).copied().unwrap_or(0));
    measure(h, m) * cells / u128::from(capacity(h))
}

pub fn sensing_part(e: &Entity) -> Option<PartId> {
    e.living()
        .filter_map(|(id, p)| p.cells.get("function:sense").copied().filter(|n| *n > 0).map(|n| (n, id)))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|(_, id)| id)
}

/// Names that cannot be reconstructed from the occupied box alone.
pub(crate) fn declared_shape(shape:&str)->Option<&'static str>{
    match shape.strip_prefix("part-shape:").unwrap_or(shape) {
        "tube" => Some("part-shape:tube"),
        "shell" => Some("part-shape:shell"),
        "snout" => Some("part-shape:snout"),
        "jaw" => Some("part-shape:jaw"),
        "ear" => Some("part-shape:ear"),
        "horn" => Some("part-shape:horn"),
        "wing" => Some("part-shape:wing"),
        "fin" => Some("part-shape:fin"),
        "crest" => Some("part-shape:crest"),
        "pincer" => Some("part-shape:pincer"),
        "branch" => Some("part-shape:branch"),
        "joint" => Some("part-shape:joint"),
        _=>None,
    }
}

pub fn name(e: &Entity, id: PartId) -> Option<&'static str> {
    e.parts.get(&id)?;
    if let Some(name)=declared_shape(e.declared(id)) {return Some(name)}
    let boxed = boxed(e.extent(id));
    let children = e.children_of(id).len();
    Some(match boxed {
        "part-shape:rod" if children >= 2 => "part-shape:branch",
        "part-shape:point" if e.parent_of(id).is_some() && children >= 1 => "part-shape:joint",
        other => other,
    })
}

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

fn reserve(rules: &Rules, key: &str) -> bool {
    matches!(
        rules.accounts.get(key),
        Some(AccountKind::Matter { reserve: true, .. })
    )
}

fn provision(rules: &Rules, key: &str) -> bool {
    matches!(
        rules.accounts.get(key),
        Some(AccountKind::Matter {
            provision: true,
            ..
        })
    )
}

pub fn anatomical(e: &Entity, rules: &Rules, key: &str) -> bool {
    if root_store::contract(e, rules, key).is_some() { return true; }
    let own = matches!(
        rules.accounts.get(key),
        Some(AccountKind::Matter { lineage, .. }) if *lineage == e.lineage
    ) || crate::rules::retained_tissue(e, rules, key);
    own && e.living().any(|(id, _)| e.bodied(id))
}

pub fn bound(h: Half, p: &Part, rules: &Rules, key: &str) -> u64 {
    let b = rules.body();
    let cells = |function: &str| u64::from(p.cells.get(function).copied().unwrap_or(0));
    if reserve(rules, key) {
        cells(STORE).saturating_mul(cell_mass(h, b))
    } else if provision(rules, key) {
        cells(REPRODUCE).saturating_mul(cell_mass(h, b))
    } else {
        let whole = u128::from(ceiling(h, b));
        let left = u128::from(living_cells(h, p));
        u64::try_from(whole * left / u128::from(capacity(h))).unwrap_or(u64::MAX)
    }
}

fn bodies(e: &Entity) -> impl Iterator<Item = (PartId, Half, &Part)> {
    e.living()
        .filter(|(id, _)| e.bodied(*id))
        .map(|(id, p)| (id, e.extent(id), p))
}

pub fn held(e: &Entity, rules: &Rules, key: &str) -> u64 {
    let own = e.accounts.get(key).copied().unwrap_or(0);
    if !anatomical(e, rules, key) {
        return own;
    }
    bodies(e)
        .map(|(_, _, p)| p.matter.get(key).copied().unwrap_or(0))
        .fold(own, u64::saturating_add)
}

pub fn room(e: &Entity, rules: &Rules, key: &str) -> u64 {
    room_within(e, rules, key, None)
}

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

pub(crate) fn apportion(weights: &[(PartId, u64)], amount: u64) -> Vec<(PartId, u64)> {
    let total: u128 = weights.iter().map(|(_, w)| u128::from(*w)).sum();
    split_proportional(weights, total, u128::from(amount).min(total))
}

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

pub fn take(
    e: &mut Entity,
    rules: &Rules,
    key: &str,
    amount: u64,
) -> Option<Result<Vec<(PartId, u64)>>> {
    take_within(e, rules, key, amount, None)
}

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

pub fn give(
    e: &mut Entity,
    rules: &Rules,
    key: &str,
    amount: u64,
) -> Option<Result<Vec<(PartId, u64)>>> {
    give_within(e, rules, key, amount, None)
}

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

pub(crate) fn bite_spread(e: &Entity, rules: &Rules) -> Option<(u128, u128)> {
    if !e.living().any(|(id, _)| e.bodied(id)) {
        return None;
    }
    let mut spread = (0u128, 0u128);
    for (_, _, p) in bodies(e).filter(|(id, _, _)| exposed(e, *id)) {
        let held: u128 = p.matter.iter().filter(|(k, _)| crate::meaning::matter(rules, k)).map(|(_, v)| u128::from(*v)).sum();
        spread = (spread.0 + held * held, spread.1 + held);
    }
    Some(spread)
}

pub fn bitten(e: &Entity, of: &[Key], draw: u64) -> Option<PartId> {
    bite(e, of, draw, |id| exposed(e, id))
}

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
