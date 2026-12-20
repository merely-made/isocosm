use super::realizes;
use crate::{
    rules::{Fill, Recipe, Role, Rules, Seeding, System},
    schema::*,
};
use std::collections::{BTreeMap, BTreeSet};

pub fn founded(e: &Entity, rules: &Rules) -> BTreeMap<Key, System> {
    let realized = rules.systems.iter().filter(|(_, s)| realizes(e, s));
    realized.map(|(k, s)| (k.clone(), s.clone())).collect()
}

pub fn take_up(e: &mut Entity, rules: &Rules, before: &Entity) {
    for (k, s) in &rules.systems {
        if !e.systems.contains_key(k) && realizes(e, s) && !realizes(before, s) {
            e.systems.insert(k.clone(), s.clone());
        }
    }
}

fn shift(p: &mut Part, from: &str, to: &str) -> bool {
    let Some(n) = p.cells.get_mut(from).filter(|n| **n > 0) else {
        return false;
    };
    *n -= 1;
    if *n == 0 {
        p.cells.remove(from);
        p.functions.remove(from);
    }
    *p.cells.entry(to.into()).or_default() += 1;
    p.functions.insert(to.into());
    true
}

pub fn inherit(e: &mut Entity) {
    for v in e.varied.clone() {
        let at = e
            .parts
            .keys()
            .copied()
            .find(|id| e.situs(*id) == Some(v.situs));
        if let Some(p) = at.and_then(|id| e.part_mut(&id)) {
            shift(p, &v.from, &v.to);
        }
    }
    e.lay_out();
}

pub fn regrow(part: &mut Part, situs: Option<[u8; 3]>, varied: &[Varied]) {
    for v in varied.iter().filter(|v| situs == Some(v.situs)) {
        shift(part, &v.from, &v.to);
    }
}

fn met([odds, of]: [u32; 2], draw: u64) -> bool {
    odds > 0 && draw % u64::from(of.max(1)) < u64::from(odds)
}

fn pick<T: Clone>(from: &[T], draw: u64) -> Option<T> {
    match from.len() {
        0 => None,
        n => Some(from[(draw % n as u64) as usize].clone()),
    }
}

pub fn vary(child: &mut Entity, rules: &Rules, recipe: &Recipe, seed: u64) -> Option<Varied> {
    let draw = |domain: &str| crate::draw(seed, domain, &[]);
    if !met(recipe.vary, draw("vary")) {
        return None;
    }
    let cells: Vec<(PartId, Key)> = child
        .living()
        .flat_map(|(id, p)| {
            p.cells
                .iter()
                .flat_map(move |(f, n)| std::iter::repeat_n((id, f.clone()), *n as usize))
        })
        .collect();
    let (id, from) = pick(&cells, draw("vary-cell"))?;
    let grown: Vec<Key> = rules
        .functions
        .iter()
        .filter(|(k, f)| f.seeding == Seeding::Grown && **k != from)
        .map(|(k, _)| k.clone())
        .collect();
    let to = pick(&grown, draw("vary-to"))?;
    let situs = child.situs(id)?;
    let half = child.extent(id);
    let part = child.part_mut(&id)?;
    shift(part, &from, &to);
    crate::mosaic::sync(part, half);
    let v = Varied { situs, from, to };
    child.varied.push(v.clone());
    Some(v)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Riff {
    pub system: Key,
    pub role: Role,
    pub swapped: Option<Fill>,
    pub added: Key,
}

pub fn riff(child: &mut Entity, recipe: &Recipe, seed: u64) -> Option<Riff> {
    let draw = |domain: &str| crate::draw(seed, domain, &[]);
    if !met(recipe.riff, draw("riff")) {
        return None;
    }
    let keys: Vec<Key> = child.systems.keys().cloned().collect();
    let system = pick(&keys, draw("riff-system"))?;
    let role = pick(&Role::ALL, draw("riff-role"))?;
    let swap = draw("riff-swap") % 2 == 0;
    let mut riffed = child.systems[&system].clone();
    let expressed: BTreeSet<&Key> = child.living().flat_map(|(_, p)| &p.functions).collect();
    let open: Vec<Key> = expressed
        .into_iter()
        .filter(|f| !riffed.routes(f, role))
        .cloned()
        .collect();
    let added = pick(&open, draw("riff-function"))?;
    let fills = riffed.role_mut(role);
    let listed: Vec<Fill> = fills.iter().cloned().collect();
    let swapped = match swap {
        true => pick(&listed, draw("riff-out")),
        false => None,
    };
    if let Some(out) = &swapped {
        fills.remove(out);
    }
    fills.insert(Fill::Function(added.clone()));
    if !realizes(child, &riffed) {
        return None;
    }
    child.systems.insert(system.clone(), riffed);
    Some(Riff {
        system,
        role,
        swapped,
        added,
    })
}
