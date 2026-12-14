// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Behavioral drift (1292, 1301, 1340). A member contributes its seeded
//! draw on every boundary and only its new learning at the culture share.
//! The command carries the weights, remainders and exact batch identity.

use super::{BTreeMap, Key, LineagePolicy, Simulation, Tick, mean, weights};
use crate::{directing::policy::Absorption, lineage::continuity::BoundaryInput, schema::Id};

const SCALE: i128 = 1 << 32;

/// Quantize the weighted shift in 2^-32 steps, preserving the low bits even
/// for large populations whose numerator times SCALE would exceed i128.
fn scaled(sum: i128, total: i128) -> i128 {
    if let Some(product) = sum.checked_mul(SCALE) {
        return mean(product, total, 0);
    }
    let mut q = sum.div_euclid(total);
    let mut r = sum.rem_euclid(total);
    for _ in 0..32 {
        r *= 2;
        q = 2 * q + i128::from(r >= total);
        if r >= total { r -= total; }
    }
    q + i128::from(2 * r > total || (2 * r == total && sum < 0))
}

struct Pool {
    total: i128,
    absorb: [u32; 2],
    drives: BTreeMap<u32, i128>,
    acts: BTreeMap<Key, i128>,
}

impl Pool {
    /// Round once after combining the seeded and acquired shifts. A tie
    /// stays toward the held weight. A bound cannot bank surplus pressure.
    fn next(&self, held: i128, bound: i128, draws: i128, learned: i128, carry: &mut i64) -> i128 {
        let [n, d] = self.absorb.map(i128::from);
        let numerator = (draws - self.total * held) * d + learned * n;
        let shift = scaled(numerator, self.total * d) + i128::from(*carry);
        let next = held + mean(shift, SCALE, 0);
        let bounded = next.clamp(-bound, bound);
        let rest = shift - (bounded - held) * SCALE;
        *carry = if (bounded == bound && rest > 0) || (bounded == -bound && rest < 0) {
            0
        } else { rest as i64 };
        bounded
    }
}

/// The line's weighted policy, including fractional movement. A fresh
/// batch is logged even when its positive and negative changes cancel.
pub fn policy(sim: &Simulation, lineage: &str, since: Tick) -> Option<LineagePolicy> {
    let line = sim.state().lineages.get(lineage)?;
    if line.registry.is_some() { return None; }
    let had = line.policy.as_ref()?;
    let (moved, _) = reduce(sim, lineage, since, had, weights(sim, lineage, since), None)?;
    (moved != *had).then_some(moved)
}

/// The caller has checked that this input describes the current population.
/// The same fixed-point arithmetic applies to inherited and practiced shifts.
pub(crate) fn scoped(sim: &Simulation, input: &BoundaryInput, had: &LineagePolicy)
    -> crate::Result<(LineagePolicy, Vec<Id>)>
{
    reduce(sim, &input.scope.lineage, input.since, had, input.weights().collect(), Some(input))
        .ok_or_else(|| "subclade absorption count overflow".into())
}

fn reduce(
    sim: &Simulation,
    lineage: &str,
    since: Tick,
    had: &LineagePolicy,
    weighed: BTreeMap<Id, u64>,
    input: Option<&BoundaryInput>,
) -> Option<(LineagePolicy, Vec<Id>)> {
    let directing = sim.genesis().rules.directing();
    let size = directing.policy.expression;
    let absorb = directing.learning.map_or([0, 1], |l| l.absorb);
    let groups = &sim.state().population.groups;
    let mut pool = Pool {
        total: 0, absorb, drives: BTreeMap::new(), acts: BTreeMap::new(),
    };
    let mut expressed = Vec::with_capacity(weighed.len());
    let mut evidence = Vec::new();
    for (&id, &weight) in &weighed {
        let body = &groups[&id].entity;
        let w = i128::from(weight);
        pool.total += w;
        expressed.push((w, match body.drawn {
            Some(seed) => had.varied(seed, size),
            None => had.clone(),
        }));
        if absorb[0] != 0 && let Some(k) = sim.learned_of(body).filter(|k| k.has_fresh()) {
            for (&i, &v) in &k.fresh_weights {
                *pool.drives.entry(i).or_default() += w * i128::from(v);
            }
            for (key, &v) in &k.fresh_acts {
                *pool.acts.entry(key.clone()).or_default() += w * i128::from(v);
            }
            evidence.push((id, k.fresh_weights, k.fresh_acts));
        }
    }
    if pool.total == 0 { return Some((had.clone(), Vec::new())); }
    let draws = |get: &dyn Fn(&LineagePolicy) -> i128| {
        expressed.iter().map(|(w, p)| w * get(p)).sum::<i128>()
    };
    let mut moved = had.clone();
    let (wide, narrow) = (i128::from(i16::MAX), i128::from(i8::MAX));
    let residue = &mut moved.residue;
    for (k, w) in moved.drives.iter_mut().enumerate() {
        let earned = pool.drives.get(&(k as u32)).copied().unwrap_or(0);
        *w = pool.next((*w).into(), wide, draws(&|p| p.drives[k].into()), earned,
            residue.drives.entry(k).or_default()) as i16;
    }
    moved.priority = pool.next(had.priority.into(), wide, draws(&|p| p.priority.into()), 0,
        &mut residue.priority) as i16;
    for (i, unit) in moved.hidden.iter_mut().enumerate() {
        let start = unit.len() * i;
        for (j, w) in unit.iter_mut().enumerate() {
            *w = pool.next((*w).into(), narrow, draws(&|p| p.hidden[i][j].into()), 0,
                residue.hidden.entry(start + j).or_default()) as i8;
        }
    }
    for (i, w) in moved.out.iter_mut().enumerate() {
        *w = pool.next((*w).into(), narrow, draws(&|p| p.out[i].into()), 0,
            residue.out.entry(i).or_default()) as i8;
    }
    for (key, &earned) in &pool.acts {
        let w = moved.acts.entry(key.clone()).or_default();
        let held = i128::from(*w);
        *w = pool.next(held, wide, held * pool.total, earned,
            residue.acts.entry(key.clone()).or_default()) as i16;
    }
    moved.acts.retain(|_, w| *w != 0);
    residue.drives.retain(|_, w| *w != 0);
    residue.hidden.retain(|_, w| *w != 0);
    residue.out.retain(|_, w| *w != 0);
    residue.acts.retain(|_, w| *w != 0);
    if !evidence.is_empty() {
        moved.absorption = Some(Absorption {
            count: had.absorption.as_ref().map_or(0, |b| b.count).checked_add(1)?,
            since,
            evidence: match input {
                // This exact preimage is replay authority for older Policy commands.
                None => crate::digest(&(lineage, sim.state().tick, absorb, &weighed, &evidence)),
                Some(input) => crate::digest(&(
                    &input.scope, &input.source, had, since, input.tick, absorb, &weighed, &evidence,
                )),
            },
        });
    }
    Some((moved, evidence.into_iter().map(|(id, _, _)| id).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_substeps_accumulate_and_saturation_clears_excess() {
        let pool = Pool { total: 1, absorb: [1, 4], drives: BTreeMap::new(), acts: BTreeMap::new() };
        for sign in [-1, 1] {
            let mut carry = 0;
            assert_eq!(pool.next(0, 10, 0, sign, &mut carry), 0);
            assert_eq!(pool.next(0, 10, 0, sign, &mut carry), 0);
            assert_eq!(pool.next(0, 10, 0, sign, &mut carry), sign);
            assert_eq!(pool.next(sign, 10, sign, sign, &mut carry), sign);
            assert_eq!(carry, 0);
            assert_eq!(pool.next(sign * 10, 10, sign * 10, sign, &mut carry), sign * 10);
            assert_eq!(carry, 0);
            assert_eq!(scaled(sign << 100, 1 << 98), sign * 4 * SCALE);
        }
    }
}
