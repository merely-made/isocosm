use crate::{
    Result, anatomy,
    development::{Soma, develop, flush},
    geometry::Frame,
    rules::{Affinity, Development, PARTNER_FACING, PARTNER_SLOT, Policy, Rules, Verdict},
    schema::*,
};
use std::collections::{BTreeMap, BTreeSet};

pub fn placed(e: &Entity) -> BTreeMap<PartId, [i32; 3]> {
    let Some(d) = &e.body else {
        return BTreeMap::new();
    };
    d.parts
        .iter()
        .filter_map(|p| Some((p.id, d.world_pivot(p.id)?)))
        .collect()
}

pub fn free(e: &Entity, placed: &BTreeMap<PartId, [i32; 3]>, at: [i32; 3], half: [i32; 3]) -> bool {
    e.living().all(|(id, _)| {
        let (there, theirs) = (placed[&id], e.extent(id));
        (0..3).any(|i| (at[i] - there[i]).abs() >= half[i].abs() + theirs[i].abs())
    })
}

pub fn seat(
    e: &Entity,
    policy: &Policy,
    parent: PartId,
    half: [i32; 3],
    preferred: Option<[i32; 3]>,
) -> Option<[i32; 3]> {
    let placed = placed(e);
    let base = placed.get(&parent).copied()?;
    let host = e.geo(parent)?.half_extent;
    let tried = preferred.into_iter();
    let facings = policy.candidates(anatomy::boxed(half));
    let flushed = facings.into_iter().map(|f| flush(host, half, f));
    tried.chain(flushed).find(|offset| {
        let at = [0, 1, 2].map(|i| base[i] + offset[i]);
        free(e, &placed, at, half)
    })
}

pub fn resolve(e: &Entity, policy: &Policy, half: [i32; 3]) -> Option<(PartId, [i32; 3])> {
    let placed = placed(e);
    for facing in policy.candidates(anatomy::boxed(half)) {
        for (id, _) in e.living() {
            let offset = flush(e.extent(id), half, facing);
            let at = [0, 1, 2].map(|i| placed[&id][i] + offset[i]);
            if free(e, &placed, at, half) {
                return Some((id, offset));
            }
        }
    }
    None
}

pub(crate) fn target(d: &Development, e: &Entity) -> Vec<u8> {
    let recipe = d.recipe.tagmata.iter().map(|t| t.segments);
    if !e.switched.is_empty() {
        return recipe.collect();
    }
    let drawn = |i: usize| e.soma.get(i).copied();
    recipe
        .enumerate()
        .map(|(i, r)| match (d.anamorphic, drawn(i)) {
            (true, Some(s)) => s.max(r),
            (false, Some(s)) => s,
            (_, None) => r,
        })
        .collect()
}

pub fn lacking(rules: &Rules, d: &Development, e: &Entity) -> Result<Option<(Frame, Part)>> {
    let d = &*crate::switching::staged(d, e);
    let soma = Soma {
        segments: target(d, e),
        absent: vec![],
        seed: 0,
    };
    let ideal = develop(rules, d, &soma)?;
    let held = held(e);
    let alive: BTreeMap<[u8; 3], PartId> = e
        .living()
        .filter_map(|(id, _)| e.situs(id).map(|s| (s, id)))
        .collect();
    for g in ideal.doc.parts.iter() {
        let Some(situs) = g.situs else { continue };
        if held.contains(&situs) {
            continue;
        }
        let parent_situs = g.attachment.and_then(|a| ideal.doc.part(a.parent)?.situs);
        let Some(parent) = parent_situs.and_then(|s| alive.get(&s).copied()) else {
            continue;
        };
        let wanted = g.attachment.map(|a| a.offset);
        let Some(offset) = seat(e, &d.policy, parent, g.half_extent, wanted) else {
            continue;
        };
        let frame = Frame {
            parent: Some(parent),
            half_extent: g.half_extent,
            offset,
            situs: Some(situs),
            shape: g.shape.clone(),
        };
        let mut grown = ideal.parts[&g.id].clone();
        crate::systems::regrow(&mut grown, Some(situs), &e.varied);
        return Ok(Some((frame, grown)));
    }
    Ok(None)
}

fn held(e: &Entity) -> BTreeSet<[u8; 3]> {
    e.body
        .iter()
        .flat_map(|d| d.parts.iter().filter_map(|p| p.situs))
        .collect()
}

pub fn lacking_mass(rules: &Rules, d: &Development, e: &Entity) -> u64 {
    let d = &*crate::switching::staged(d, e);
    let soma = Soma {
        segments: target(d, e),
        absent: vec![],
        seed: 0,
    };
    let Ok(ideal) = develop(rules, d, &soma) else {
        return 0;
    };
    let held = held(e);
    let b = rules.body();
    ideal
        .doc
        .parts
        .iter()
        .filter(|p| p.situs.is_some_and(|s| !held.contains(&s)))
        .map(|p| anatomy::ceiling(p.half_extent, b))
        .fold(0, u64::saturating_add)
}

pub fn price(rules: &Rules, kingdom: &str, f: &Frame, p: &Part) -> u64 {
    let cells: u64 = p.cells.values().map(|c| u64::from(*c)).sum();
    let plain = cells.saturating_mul(anatomy::cell_mass(f.half_extent, rules.body()));
    let weighed = crate::rules::weighed(rules, kingdom, p, u128::from(plain));
    u64::try_from(weighed).unwrap_or(u64::MAX)
}

pub struct Whole {
    pub verdict: Verdict,
    pub host: PartId,
    pub offset: [i32; 3],
    pub kind: Option<Key>,
    pub slot: Option<u8>,
}

fn free_slot(e: &Entity, d: &Development, half: [i32; 3]) -> Option<(u8, PartId, [i32; 3])> {
    let placed = placed(e);
    d.recipe.tagmata.iter().enumerate().find_map(|(i, t)| {
        t.slot.as_ref().filter(|s| s.kept.is_none())?;
        let host = e.living().map(|(id, _)| id).find(|id| e.situs(*id) == Some([i as u8, 0, 0]))?;
        let offset = flush(e.extent(host), half, PARTNER_FACING);
        let at = [0, 1, 2].map(|a| placed[&host][a] + offset[a]);
        free(e, &placed, at, half).then_some((i as u8, host, offset))
    })
}

pub fn whole(
    (eater, prey): (&Entity, &Entity),
    part: PartId,
    (mine, theirs): (&Development, &Development),
    affinity: &Affinity,
) -> Option<Whole> {
    prey.parts.get(&part)?;
    if !prey.children_of(part).is_empty() {
        return None;
    }
    let verdict = affinity.verdict(theirs.domain, mine.domain);
    if verdict == Verdict::Refused {
        return None;
    }
    let partner = free_slot(eater, mine, prey.extent(part));
    let (host, offset) = match &partner {
        Some((_, host, offset)) => (*host, *offset),
        None => resolve(eater, &mine.policy, prey.extent(part))?,
    };
    let kind = prey.situs(part).and_then(|[t, s, slot]| theirs.recipe.tagmata.get(usize::from(t))?.kind_at(s, slot));
    Some(Whole {
        verdict,
        host,
        offset,
        kind,
        slot: partner.map(|(tagma, ..)| tagma),
    })
}

pub fn take_whole(
    eater: &mut Entity,
    prey: &mut Entity,
    part: PartId,
    w: &Whole,
) -> Option<PartId> {
    let (mut frame, mut moved) = prey.take_part(part)?;
    if prey.living().next().is_none() {
        prey.alive = false;
    }
    frame.parent = Some(w.host);
    frame.offset = w.offset;
    frame.situs = w.slot.map(|t| [t, 0, PARTNER_SLOT]);
    if w.verdict == Verdict::Adapter && w.slot.is_none() {
        moved.cells.clear();
        moved.functions.clear();
        for allocation in moved.losses.values_mut() {
            *allocation = None;
        }
    }
    eater.add_part(&frame, moved).ok()
}
