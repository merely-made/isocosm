// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A body developed from its lineage's recipe (rulings 478, 510, 511 and
//! 531), as Mesocosm develops one. A child draws its soma by its seed: each
//! tagma's segment count drifts within its variance, and a segment's borne
//! kind may develop absent at the recipe's odds, never a kind that feeds,
//! senses or fixes. The soma develops into parts: segments flush one behind
//! another along their tagma's run, borne kinds flush on the segment at the
//! tagma's socket, a lateral socket mirrored where the plan is bilateral.
//! What the parts hold is the birth's to give.

use crate::{
    Result,
    geometry::{Body, Frame},
    rules::{Anchor, Development, Facing, Recipe, Rules, Slot, Symmetry, Tagma, Template, PARTNER_FACING, PARTNER_SLOT},
    schema::*,
};
use serde::{Deserialize, Serialize};

/// What a child drew from its recipe: each tagma's segment count, and the
/// segments, by tagma and index, whose borne kind is absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Soma {
    pub segments: Vec<u8>,
    pub absent: Vec<(u8, u8)>,
    /// The seed it was drawn by, which the child's riff and its varied
    /// cell draw by too (573, 578).
    #[serde(default)]
    pub seed: u64,
}

/// Kinds a child never lacks (531's reading): those that feed, sense or fix.
const NEVER_ABSENT: [&str; 3] = ["function:intake", "function:sense", "function:fix"];

fn present(t: &Template) -> bool {
    NEVER_ABSENT
        .iter()
        .any(|f| t.cells.get(*f).copied().unwrap_or(0) > 0)
}

/// Whether a tagma bears something its child may draw absent: it bears a
/// kind that neither feeds, senses nor fixes, and no chain kind does
/// (case 1208).
pub(crate) fn may_lack(rules: &Rules, t: &Tagma) -> bool {
    let borne = t.bears.as_ref().and_then(|k| rules.kinds.get(k));
    t.per_segment != 0
        && borne.is_some_and(|b| !present(b))
        && !t.chain.iter().any(|l| rules.kinds.get(&l.kind).is_some_and(present))
}

/// The absences a child records: those it drew, where the world's drift
/// reads them, else none, so other worlds hash as before (case 1208).
pub(crate) fn recorded(rules: &Rules, soma: &Soma) -> Vec<(u8, u8)> {
    if rules.directing().drift { soma.absent.clone() } else { vec![] }
}

/// The soma `seed` draws from `recipe`.
pub fn soma(rules: &Rules, recipe: &Recipe, seed: u64) -> Soma {
    let draw = |domain: &str, i: usize| crate::draw(seed, domain, &[i as u64]);
    let mut segments = vec![];
    let mut absent = vec![];
    for (i, t) in recipe.tagmata.iter().enumerate() {
        let spread = i32::from(t.variance.unwrap_or(recipe.variance));
        let drift = match spread {
            0 => 0,
            s => (draw("soma-drift", i) % (2 * s as u64 + 1)) as i32 - s,
        };
        let count = (i32::from(t.segments) + drift).clamp(1, 255) as u8;
        segments.push(count);
        let [odds, of] = recipe.absence;
        if !may_lack(rules, t) || odds == 0 {
            continue;
        }
        if draw("soma-absent", i) % u64::from(of) < u64::from(odds) {
            let at = draw("soma-absent-at", i) % u64::from(count);
            absent.push((i as u8, at as u8));
        }
    }
    Soma {
        segments,
        absent,
        seed,
    }
}

/// Draw only the alternative counts licensed by the developed lineage.
pub fn lineage_soma(rules: &Rules, d: &Development, seed: u64) -> Soma {
    let mut drawn = soma(rules, &d.recipe, seed);
    if let Some(grammar) = &d.grammar {
        for (index, count) in drawn.segments.iter_mut().enumerate() {
            if let Some(plan) = grammar.partition(index) {
                *count = if crate::draw(seed, "organ-partition", &[index as u64]) % 2 == 0 { 1 } else { plan.pieces };
            }
        }
    }
    drawn
}

/// A part of `t` at `situs`, attached to `parent` at `offset`, holding
/// nothing: its geometry and its physiology.
fn part(t: &Template, situs: [u8; 3], parent: Option<PartId>, offset: [i32; 3]) -> (Frame, Part) {
    let cells: std::collections::BTreeMap<Key, u32> = t
        .cells
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(f, n)| (f.clone(), *n))
        .collect();
    let frame = Frame {
        parent,
        half_extent: t.half_extent,
        offset,
        situs: Some(situs),
        shape: t.shape.clone(),
    };
    let part = Part {
        functions: cells.keys().cloned().collect(),
        cells,
        port: t.port,
        graft_origin: None,
        nourishment: None,
        ..Default::default()
    };
    (frame, part)
}

/// The pivot-to-pivot offset that sets a child of half-extent `child`
/// flush against a parent of `parent` along `facing`.
pub fn flush(parent: [i32; 3], child: [i32; 3], facing: Facing) -> [i32; 3] {
    let (axis, sign) = facing.axis();
    let mut offset = [0; 3];
    offset[axis] = sign * (parent[axis].abs() + child[axis].abs());
    offset
}

/// The body `soma` develops into, root first, holding nothing.
pub fn develop(rules: &Rules, d: &Development, soma: &Soma) -> Result<Body> {
    develop_of(&rules.kinds, d, soma)
}

/// As [`develop`], from the kinds alone: what a founding has before it has
/// rules, so a founder can be grown and read while it is still being drawn.
pub fn develop_of(kinds: &std::collections::BTreeMap<Key, Template>, d: &Development, soma: &Soma) -> Result<Body> {
    let recipe = &d.recipe;
    if soma.segments.len() != recipe.tagmata.len() {
        return Err("a soma drawn from another recipe".into());
    }
    let kind = |k: &Key| kinds.get(k).ok_or(format!("unknown kind {k}"));
    // Each part in id order, its id its index.
    let mut parts: Vec<(Frame, Part)> = vec![];
    // Each tagma's segments, by part id, for later tagmata to branch from.
    let mut spines: Vec<Vec<PartId>> = vec![];
    let mut last: Option<PartId> = None;
    let next = |parts: &Vec<(Frame, Part)>| PartId(parts.len() as u32);
    for (i, t) in recipe.tagmata.iter().enumerate() {
        let mut spine = vec![];
        if let Some(plan) = d.grammar.as_ref().and_then(|g| g.partition(i)) {
            let count = soma.segments[i];
            plan.validate(t.facing)?;
            if count != 1 && count != plan.pieces {
                return Err(format!("organ {i} can grow in one or {} pieces", plan.pieces));
            }
            let parent_run = t.parent.and_then(|p| spines.get(usize::from(p))).ok_or("partition needs a bearer")?;
            let parent = match t.anchor {
                Anchor::Base => parent_run[0],
                Anchor::Middle => parent_run[parent_run.len()/2],
                Anchor::Tip => parent_run[parent_run.len()-1],
            };
            let bearer = parts[parent.0 as usize].0.half_extent;
            let segment = kind(&t.segment)?;
            let mut organ = segment.clone();
            organ.half_extent = if count == 1 { plan.whole } else { plan.piece };
            let axis = plan.axis;
            plan.admits(segment, bearer)?;
            for cells in organ.cells.values_mut() { *cells /= u32::from(count); }
            for s in 0..count {
                let mut offset = flush(bearer, organ.half_extent, t.facing);
                offset[axis] = plan.offsets(count, s);
                let id = next(&parts);
                parts.push(part(&organ, [i as u8, s, 0], Some(parent), offset));
                spine.push(id);
                last = Some(id);
            }
            spines.push(spine);
            continue;
        }
        for s in 0..soma.segments[i] {
            let segment = kind(t.segment_kind(s))?;
            let parent = match (spine.last(), t.parent) {
                (Some(prev), _) => Some(*prev),
                (None, Some(p)) => {
                    let from: &Vec<PartId> = &spines[usize::from(p)];
                    Some(match t.anchor {
                        Anchor::Base => from[0],
                        Anchor::Middle => from[from.len() / 2],
                        Anchor::Tip => from[from.len() - 1],
                    })
                },
                (None, None) => last,
            };
            let offset = match parent {
                Some(p) => flush(
                    parts[p.0 as usize].0.half_extent,
                    segment.half_extent,
                    t.facing,
                ),
                None => [0; 3],
            };
            let id = next(&parts);
            parts.push(part(segment, [i as u8, s, 0], parent, offset));
            spine.push(id);
            last = Some(id);
            if let (0, Some(Slot { kept: Some(partner) })) = (s, &t.slot) {
                let kept = kind(partner)?;
                let offset = flush(segment.half_extent, kept.half_extent, PARTNER_FACING);
                parts.push(part(kept, [i as u8, 0, PARTNER_SLOT], Some(id), offset));
            }
            let Some(bears) = &t.bears else { continue };
            if soma.absent.contains(&(i as u8, s)) {
                continue;
            }
            let borne = kind(bears)?;
            let (run, _) = t.facing.axis();
            let sockets = Symmetry::sockets(t.symmetry, &d.policy, t.socket, run);
            let mut slot = 0u8;
            for ordinal in 0..t.per_segment {
                let along = (2 * i32::from(ordinal) + 1 - i32::from(t.per_segment))
                    * borne.half_extent[run].abs().max(1);
                for socket in &sockets {
                    let mut offset = flush(segment.half_extent, borne.half_extent, *socket);
                    offset[run] += along;
                    slot = slot.checked_add(1).filter(|s| *s < PARTNER_SLOT).ok_or("too many borne parts")?;
                    if t.chain.is_empty() {
                        parts.push(part(borne, [i as u8, s, slot], Some(id), offset));
                    } else {
                        let mut parent = id;
                        let mut previous = *socket;
                        for (link_index, link) in t.chain.iter().enumerate() {
                            let template = kind(&link.kind)?;
                            let host = parts[parent.0 as usize].0.half_extent;
                            let facing = link.facing.facing(*socket);
                            let mut at = flush(host, template.half_extent, facing);
                            if link_index == 0 {
                                at[run] += along;
                            } else {
                                slot = slot.checked_add(1).ok_or("too many chain links")?;
                                if link.distal {
                                    let (axis, sign) = previous.axis();
                                    if axis != facing.axis().0 {
                                        at[axis] += sign * host[axis].abs();
                                    }
                                }
                            }
                            let child = next(&parts);
                            parts.push(part(template, [i as u8, s, slot], Some(parent), at));
                            parent = child;
                            previous = facing;
                        }
                    }
                }
            }
        }
        spines.push(spine);
    }
    let frames: Vec<Frame> = parts.iter().map(|(f, _)| f.clone()).collect();
    let doc = crate::geometry::assemble(&frames)?;
    let parts = parts
        .into_iter()
        .enumerate()
        .map(|(i, (f, mut p))| {
            for declared in &d.tracts {
                crate::mosaic::declare(&mut p, &f, declared);
            }
            crate::mosaic::sync(&mut p, f.half_extent);
            (PartId(i as u32), p)
        })
        .collect();
    Ok(Body { doc, parts })
}
