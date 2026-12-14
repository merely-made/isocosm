// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A lineage's policy (case 1051; mesocosm-overlay M3.5): a small integer
//! net scoring the processes the deliberative chooser offers, from the
//! chooser's own terms. A direct path carries the hand-written score, so a
//! founding policy chooses as the methodology always has (D2); a hidden
//! layer reads the same terms and each process's shape. A nudge's sway is
//! added outside it (D3). It proposes among the acts the body and the world
//! admit; the resolvers dispose. Each member chooses by its lineage's policy
//! varied by its own draw (Ecology 1's reroll), and at a boundary the
//! variants of members that prospered are weighed like any revision.

use crate::{
    Result, Session,
    history::Command,
    lineage::boundary::Candidate,
    rng::Rng,
    schema::*,
    simulation::Simulation,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod scoped;
pub use scoped::{PolicyReceipt, ScopedReading, preview, scoped_candidates, scoped_readout};
pub(crate) use scoped::{admit, local_edit, shared_edit};

/// The direct path's weights are in 64ths: 64 carries a term unchanged.
pub const UNIT: i16 = 64;
/// The hidden layer's units.
const HIDDEN: usize = 8;
/// Its inputs: needs, mood, priority, the four shape flags, and a bias.
const INPUTS: usize = 8;
/// Inputs are quantized into `-LIMIT..=LIMIT`; units clamp into `0..=LIMIT`.
const LIMIT: i64 = 32;
/// How much need, in the hand-written score's units, one input step is.
const NEED_STEP: i64 = 100;

/// A lineage's policy: integer weights, so every peer replays it exactly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineagePolicy {
    /// Each of the world's needs' weight on the direct path, in the world's
    /// order, in 64ths: the lineage's drive toward serving it.
    pub drives: Vec<i16>,
    /// Priority's weight on the direct path, in 64ths.
    pub priority: i16,
    /// Each hidden unit's weights over the inputs, the last its bias.
    pub hidden: Vec<[i8; INPUTS]>,
    /// Each hidden unit's weight on the score.
    pub out: Vec<i8>,
    /// Process preferences adopted through culture, in the same 64ths
    /// as a member's act weights. Absent before the first absorption.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub acts: BTreeMap<Key, i16>,
    /// Fractional steps carried to the next boundary, never scored (1301).
    #[serde(default, skip_serializing_if = "Residue::is_empty")]
    pub residue: Residue,
    /// Last batch of practice taken into this lineage (1340).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absorption: Option<Absorption>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Residue {
    pub drives: BTreeMap<usize, i64>,
    pub priority: i64,
    /// The flat position in the input matrix, in unit then input order.
    pub hidden: BTreeMap<usize, i64>,
    pub out: BTreeMap<usize, i64>,
    pub acts: BTreeMap<Key, i64>,
}

impl Residue {
    fn is_empty(&self) -> bool {
        self.priority == 0 && self.drives.is_empty() && self.hidden.is_empty()
            && self.out.is_empty() && self.acts.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Absorption {
    pub count: u64,
    pub since: Tick,
    pub evidence: String,
}

/// What the policy reads of one offered process: the hand-written score's
/// own terms, and the process's shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terms {
    /// Each pressing need the process serves, by its place in the world's
    /// list, at the hand-written weight: its pressure lifted by low mood.
    pub needs: Vec<(usize, i64)>,
    pub mood: i64,
    pub priority: i64,
    /// Whether it moves, hunts, acts on the ground, and has a target.
    pub shape: [bool; 4],
}

impl LineagePolicy {
    /// The policy that scores as the hand-written methodology does (D2).
    pub fn founding(needs: usize) -> Self {
        Self {
            drives: vec![UNIT; needs],
            priority: UNIT,
            hidden: vec![[0; INPUTS]; HIDDEN],
            out: vec![0; HIDDEN],
            acts: BTreeMap::new(),
            residue: Residue::default(),
            absorption: None,
        }
    }

    /// `self` with every weight moved by up to `size` either way, drawn
    /// from `seed`'s stream in a fixed order.
    pub fn varied(&self, seed: u64, size: i16) -> Self {
        if size == 0 {
            return self.clone();
        }
        let mut rng = Rng::from_seed(seed);
        let s = i32::from(size.abs());
        let mut step = |w: i32, bound: i32| (w + rng.range_i32(-s, s)).clamp(-bound, bound);
        let wide = i32::from(i16::MAX);
        let narrow = i32::from(i8::MAX);
        let drives = self.drives.iter().map(|&w| step(w.into(), wide) as i16).collect();
        let priority = step(self.priority.into(), wide) as i16;
        let hidden = self
            .hidden
            .iter()
            .map(|unit| unit.map(|w| step(w.into(), narrow) as i8))
            .collect();
        let out = self.out.iter().map(|&w| step(w.into(), narrow) as i8).collect();
        Self { drives, priority, hidden, out, acts: self.acts.clone(),
            residue: self.residue.clone(), absorption: self.absorption.clone() }
    }

    /// What `t` scores: the direct path, divided once so a founding policy
    /// reproduces the hand-written sum exactly, plus the hidden layer.
    pub fn score(&self, t: &Terms) -> i64 {
        let drive = |k: usize| i64::from(self.drives.get(k).copied().unwrap_or(UNIT));
        let direct: i64 = t.needs.iter().map(|&(k, v)| drive(k) * v).sum::<i64>()
            + i64::from(self.priority) * t.priority;
        direct / i64::from(UNIT) + self.hidden_score(t)
    }

    fn hidden_score(&self, t: &Terms) -> i64 {
        if self.out.iter().all(|&w| w == 0) {
            return 0;
        }
        let needs: i64 = t.needs.iter().map(|&(_, v)| v).sum();
        let flag = |b: bool| if b { LIMIT } else { 0 };
        let [moves, hunts, ground, aimed] = t.shape;
        let x = [
            (needs / NEED_STEP).clamp(-LIMIT, LIMIT),
            t.mood.clamp(-LIMIT, LIMIT),
            t.priority.clamp(-LIMIT, LIMIT),
            flag(moves),
            flag(hunts),
            flag(ground),
            flag(aimed),
            LIMIT,
        ];
        self.hidden
            .iter()
            .zip(&self.out)
            .map(|(unit, &o)| {
                let sum: i64 = unit.iter().zip(&x).map(|(&w, &x)| i64::from(w) * x).sum();
                (sum / LIMIT).clamp(0, LIMIT) * i64::from(o)
            })
            .sum()
    }
}

/// A policy in terms a reader can weigh (case 1215's sheet, of a mind):
/// how hard it drives toward each of the world's needs, and how far it
/// leans toward an act for its shape alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leaning {
    /// Each need, by its catalogue key where it is one of the catalogue's
    /// rows, with the drive toward it in per mille of the written score's.
    pub drives: Vec<(Key, i32)>,
    /// What the policy adds to an act that moves, hunts, acts on the ground
    /// or has a target, nothing pressing and mood even, in per mille of
    /// what the world's strongest need presses.
    pub shapes: [i32; 4],
}

impl Leaning {
    /// `policy` read under `rules`.
    pub fn of(rules: &crate::rules::Rules, policy: &LineagePolicy) -> Self {
        let needs = crate::meaning::needs(rules);
        let rows = crate::catalog::catalog().needs();
        let named = |k: usize| {
            let row = needs.get(k).and_then(|n| rows.iter().find(|r| r.when == n.query));
            row.map_or_else(|| format!("need:{k}"), |r| r.key.clone())
        };
        let mille = |w: i64, of: i64| (w * 1000 / of.max(1)) as i32;
        let drives = policy.drives.iter().enumerate().map(|(k, &w)| (named(k), mille(w.into(), UNIT.into()))).collect();
        let pressing = needs.iter().map(|n| -n.weight.min(0)).max().unwrap_or(0) * 100;
        let rest = policy.score(&Terms::default());
        let shapes = std::array::from_fn(|i| {
            let mut shape = [false; 4];
            shape[i] = true;
            mille(policy.score(&Terms { shape, ..Terms::default() }) - rest, pressing)
        });
        Self { drives, shapes }
    }
}

/// How a lineage's choices went since a reader last took the count: how
/// many a policy made, and how many the hand-written score would not have
/// made, its best not among the chosen act's equals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub decisions: u64,
    pub otherwise: u64,
    /// Moves chosen toward what the member sensed at the other end.
    pub led: u64,
}

/// One lineage at a reading: its tally, standing and drives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub lineage: Key,
    pub tally: Tally,
    pub held: u128,
    pub members: u64,
    pub drives: Vec<i16>,
}

impl Simulation {
    /// A missing local policy must not fall through to the authored baseline.
    pub(super) fn member_policy(&self, e: &Entity) -> Option<&LineagePolicy> {
        let line = self.state.lineages.get(&e.lineage)?;
        match line.registry.as_deref() {
            Some(registry) => registry.local(e.branch())?.behavior.policy.as_ref(),
            None => line.policy.as_ref(),
        }
    }

    /// The policy `actor` chooses by: its scope's, varied by its own draw
    /// as far as the world's rules say, or none.
    pub(crate) fn expressed(&self, actor: Id, size: i16) -> Option<LineagePolicy> {
        let e = self.body_at_start(actor)?;
        let policy = self.member_policy(e)?;
        let mut policy = match e.drawn {
            Some(drawn) => policy.varied(drawn, size),
            None => policy.clone(),
        };
        // What the member has learned is added to its drives (M3.6).
        if let Some(delta) = self.learned_of(e) {
            for (&k, &w) in &delta.weights {
                if let Some(d) = policy.drives.get_mut(k as usize) {
                    *d = (i32::from(*d) + w).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                }
            }
        }
        Some(policy)
    }

    /// Commits `policy` as `lineage`'s. Its living members keep their
    /// draws; a cohort never drawn takes one by the world's seed and its
    /// identity, its members sharing it as they share all else.
    pub(crate) fn adopt_policy(&mut self, lineage: &str, policy: &LineagePolicy) -> Result<()> {
        let needs = crate::meaning::needs(&self.genesis.rules).len();
        if policy.drives.len() != needs || policy.hidden.len() != policy.out.len() {
            return Err("a policy's shape does not fit the world's needs".into());
        }
        let line = self.state.lineages.get(lineage).ok_or("unknown lineage")?;
        if line.registry.is_some() {
            return Err("a scoped policy requires a lineage turn".into());
        }
        let previous = line.policy.as_ref();
        let before = previous.and_then(|p| p.absorption.as_ref());
        let absorbing = before != policy.absorption.as_ref();
        if absorbing {
            let batch = policy.absorption.as_ref().ok_or("a policy cannot erase prior absorption")?;
            if !self.genesis.rules.directing().drift || batch.since > self.state.tick
                || crate::lineage::drift::policy(self, lineage, batch.since).as_ref() != Some(policy)
            {
                return Err("policy absorption differs from current learning".into());
            }
        } else if previous.map_or(!policy.acts.is_empty(), |p| p.acts != policy.acts) {
            return Err("a policy cannot change cultural habits without practice".into());
        }
        let mut consumed = Vec::new();
        if absorbing {
            for (&id, cohort) in &self.state.population.groups {
                let body = &cohort.entity;
                if body.alive && body.lineage == lineage
                    && let Some(mut learned) = self.learned_of(body).filter(|k| k.has_fresh())
                {
                    learned.fresh_weights.clear();
                    learned.fresh_acts.clear();
                    consumed.push((id, (!learned.is_empty()).then_some(learned)));
                }
            }
        }
        let seed = self.genesis.dynamics_seed();
        let l = self
            .state
            .lineages
            .get_mut(lineage)
            .ok_or("unknown lineage")?;
        l.policy = Some(policy.clone());
        for (id, learned) in consumed {
            self.state.population.groups.get_mut(&id).unwrap().entity_mut().learned = learned;
        }
        for (&first, cohort) in &mut self.state.population.groups {
            let e = &cohort.entity;
            if e.alive && e.lineage == lineage && e.drawn.is_none() {
                cohort.entity_mut().drawn = Some(crate::draw(seed, "policy:expression", &[first]));
            }
        }
        Ok(())
    }

    /// Counts a choice a policy made for `actor`'s lineage.
    pub(super) fn tally_choice(&mut self, actor: Id, otherwise: bool, led: bool) {
        let Some(e) = self.body_at_start(actor) else { return; };
        let lineage = e.lineage.clone();
        let count = |t: &mut Tally| {
            t.decisions += 1;
            t.otherwise += u64::from(otherwise);
            t.led += u64::from(led);
        };
        if self.state.lineages.get(&lineage).is_some_and(|l| l.registry.is_some()) {
            let scope = e.scope();
            count(self.chosen.scoped_tally.entry(scope).or_default());
        }
        count(self.chosen.tally.entry(lineage).or_default());
    }
}

/// The command that founds `lineage`'s policy: the hand-written score,
/// varied by the world's founding size and the lineage's own draw (D2).
pub fn founding(session: &Session, lineage: &str) -> Command {
    let sim = &session.sim;
    let rules = &sim.genesis().rules;
    let size = rules.directing().policy.founding;
    let seed = crate::draw(sim.genesis().dynamics_seed(), &format!("policy:founding:{lineage}"), &[]);
    let needs = crate::meaning::needs(rules).len();
    Command::Policy {
        lineage: lineage.into(),
        policy: LineagePolicy::founding(needs).varied(seed, size),
    }
}

/// The boundary's policy candidates for `lineage`: the variants its living
/// members express, those holding the most matter first, each distinct
/// draw once, at most the world's count (M3.5).
pub fn candidates(session: &Session, lineage: &str) -> Vec<Candidate> {
    let sim = &session.sim;
    let Some(line) = sim.state().lineages.get(lineage) else { return vec![] };
    if line.registry.is_some() { return vec![]; }
    let Some(policy) = line.policy.as_ref() else { return vec![] };
    candidates_for(session, lineage, None, policy).into_iter()
        .map(|(id, policy)| Candidate {
            name: format!("policy:member-{id}"),
            commands: vec![Command::Policy { lineage: lineage.into(), policy }],
        }).collect()
}

fn candidates_for(session: &Session, lineage: &str, local: Option<&DescentScope>, policy: &LineagePolicy)
    -> Vec<(Id, LineagePolicy)>
{
    let sim = &session.sim;
    let rules = &sim.genesis().rules;
    let v = rules.directing().policy;
    if v.candidates == 0 || v.expression == 0 {
        return vec![];
    }
    let mut members: Vec<(u128, Id, u64)> = sim
        .state()
        .population
        .groups
        .iter()
        .filter(|(_, g)| g.entity.alive && g.entity.lineage == lineage
            && local.is_none_or(|scope| g.entity.branch() == scope.subclade.as_ref()))
        .filter_map(|(&id, g)| {
            let held = crate::meaning::mass(&crate::anatomy::books(&g.entity), rules);
            Some((held, id, g.entity.drawn?))
        })
        .collect();
    members.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut seen = BTreeSet::new();
    members
        .into_iter()
        .filter(|m| seen.insert(m.2))
        .take(v.candidates as usize)
        .map(|(_, id, drawn)| (id, policy.varied(drawn, v.expression)))
        .collect()
}

/// Each lineage with a policy: its tally since the last reading, which this
/// takes, its standing and its drives.
pub fn readout(session: &mut Session) -> Vec<Reading> {
    let tallies: BTreeMap<Key, Tally> = std::mem::take(&mut session.sim.chosen.tally);
    let lineages = session.sim.state().lineages.clone();
    lineages
        .iter()
        .filter_map(|(lineage, l)| {
            let policy = l.policy.as_ref()?;
            let (held, members) = crate::lineage::boundary::standing(session, lineage);
            Some(Reading {
                lineage: lineage.clone(),
                tally: tallies.get(lineage).copied().unwrap_or_default(),
                held,
                members,
                drives: policy.drives.clone(),
            })
        })
        .collect()
}
