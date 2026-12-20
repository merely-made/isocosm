use super::{Anchor, Development, Facing, Hardened, Slot, Symmetry, Tagma};
use crate::{Result, schema::Key};
use serde::{Deserialize, Serialize};

const MOST: usize = 255;

const ALONG: [Facing; 3] = [Facing::Right, Facing::Above, Facing::Back];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grammar {
    pub seed: Vec<Tagma>,
    pub rules: Vec<Rule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rule {
    Repeat { tagma: u8, by: u8 },
    Branch { tagma: u8, every: u8, depth: u8, taper: u8, anchor: Anchor, facing: Facing },
    Differentiate { tagma: u8, at: u8, kind: Key },
    Accrete { tagma: u8, how: Accretion },
    Radiate {
        tagma: u8,
        arms: u8,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fused: bool,
    },
    Partner {
        tagma: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kept: Option<Key>,
    },
    Fuse { runs: Vec<u8> },
    Deposit { account: Key, rate: u64, decay: u64 },
    Symmetry { tagma: u8, symmetry: Symmetry },
    Switch { when: Condition, rules: Vec<Rule> },
    Allocate { total: u16 },
    Partition(Partition),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Partition {
    pub tagma: u8,
    pub pieces: u8,
    pub whole: [i32; 3],
    pub piece: [i32; 3],
    pub axis: usize,
}

impl Partition {
    pub(crate) fn validate(&self, facing: Facing) -> Result<()> {
        if !(2..=16).contains(&self.pieces) || self.axis >= 3 || self.axis == facing.axis().0
            || self.whole.iter().chain(&self.piece).any(|n| !(1..=64).contains(n))
        {
            return Err("partition needs 2 to 16 pieces, positive bounded extents, and a spread axis across its attachment".into());
        }
        let whole = crate::anatomy::voxels(self.whole);
        let divided = u128::from(self.pieces) * crate::anatomy::voxels(self.piece);
        if whole != divided {
            return Err(format!("partition must conserve organ volume: the whole has {whole} voxels and the pieces total {divided}"));
        }
        Ok(())
    }

    pub(crate) fn offsets(&self, count: u8, index: u8) -> i32 {
        let pitch = 2 * self.piece[self.axis] + 1;
        (i32::from(index) * 2 + 1 - i32::from(count)).saturating_mul(pitch).div_euclid(2)
    }

    pub(crate) fn admits(&self, organ: &super::Template, bearer: [i32; 3]) -> Result<()> {
        let n = u32::from(self.pieces);
        let cells: u64 = organ.cells.values().map(|v| u64::from(*v)).sum();
        if organ.cells.values().any(|v| v % n != 0)
            || cells > u64::from(crate::anatomy::capacity(self.whole))
            || cells / u64::from(n) > u64::from(crate::anatomy::capacity(self.piece))
        {
            return Err("partition cannot divide its trait cells equally within the tissue budget".into());
        }
        if self.offsets(self.pieces, 0).abs() > bearer[self.axis].abs() + self.piece[self.axis] {
            return Err("partition needs a wider bearer to attach every piece".into());
        }
        Ok(())
    }
}

impl Grammar {
    pub fn partition(&self, run: usize) -> Option<&Partition> {
        self.rules.iter().find_map(|rule| match rule {
            Rule::Partition(plan) if usize::from(plan.tagma) == run => Some(plan),
            _ => None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accretion {
    Harden { oldest: u8, kind: Key },
    Cover { kind: Key, socket: Facing },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    Age { ticks: u64 },
    FullReserves,
    Crowding { bodies: u32 },
    Season { from: u16, to: u16 },
}

pub const YEAR: u16 = 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Situation {
    pub age: u64,
    pub reserves_full: bool,
    pub crowd: u32,
    pub year: u16,
}

impl Condition {
    pub fn holds(&self, now: &Situation) -> bool {
        match *self {
            Self::Age { ticks } => now.age >= ticks,
            Self::FullReserves => now.reserves_full,
            Self::Crowding { bodies } => now.crowd >= bodies,
            Self::Season { from, to } if from <= to => (from..to).contains(&now.year),
            Self::Season { from, to } => now.year >= from || now.year < to,
        }
    }
}

pub fn deposits(grammar: &Grammar) -> Vec<(&Key, u64, u64)> {
    let found = grammar.rules.iter();
    found.filter_map(|r| if let Rule::Deposit { account, rate, decay } = r { Some((account, *rate, *decay)) } else { None }).collect()
}

pub fn switches(grammar: &Grammar) -> Vec<(usize, Condition)> {
    let found = grammar.rules.iter().enumerate();
    found.filter_map(|(i, r)| if let Rule::Switch { when, .. } = r { Some((i, *when)) } else { None }).collect()
}

pub fn switched_on(grammar: &Grammar, now: &Situation) -> Vec<usize> {
    switches(grammar).into_iter().filter(|(_, when)| when.holds(now)).map(|(i, _)| i).collect()
}

pub fn unfold(grammar: &Grammar) -> Result<Vec<Tagma>> {
    unfold_on(grammar, &[])
}

pub fn unfold_on(grammar: &Grammar, on: &[usize]) -> Result<Vec<Tagma>> {
    let mut t = grammar.seed.clone();
    if t.len() > MOST {
        return Err(format!("a grammar unfolds to more than {MOST} tagmata"));
    }
    let mut partitions = std::collections::BTreeSet::new();
    for (i, rule) in grammar.rules.iter().enumerate() {
        if !partitions.is_empty() && !matches!(rule, Rule::Partition(_)) {
            return Err("partition organs after placing the body plan".into());
        }
        match rule {
            Rule::Switch { rules, .. } => {
                if rules.iter().any(|r| matches!(r, Rule::Switch { .. } | Rule::Deposit { .. } | Rule::Partition(_))) {
                    return Err("a switch that holds a switch, deposit or partition".into());
                }
                if on.contains(&i) {
                    for rule in rules {
                        apply(&mut t, rule)?;
                    }
                }
            },
            Rule::Partition(plan) => {
                let tagma = &plan.tagma;
                let run = t.get(usize::from(*tagma)).ok_or("partition names a missing organ")?;
                if !partitions.insert(*tagma) || run.parent.is_none() || run.segments != 1
                    || run.bears.is_some() || !run.chain.is_empty() || run.harden.is_some() || run.slot.is_some()
                    || t.get(usize::from(*tagma) + 1).is_some_and(|r| r.parent.is_none())
                    || t.iter().any(|r| r.parent == Some(*tagma))
                {
                    return Err("partition needs a single, attached terminal organ".into());
                }
                plan.validate(run.facing)?;
            }
            rule => apply(&mut t, rule)?,
        }
    }
    Ok(t)
}

fn apply(t: &mut Vec<Tagma>, rule: &Rule) -> Result<()> {
    match rule {
        Rule::Partition(_) => return Err("a partition must be a terminal rule of the body plan".into()),
        Rule::Switch { .. } => return Err("a switch that holds a switch".into()),
        Rule::Repeat { tagma, by } => {
            let run = named(t, *tagma)?;
            run.segments = run.segments.saturating_add(*by);
        },
        Rule::Branch { tagma, every, depth, taper, anchor, facing } => {
            branch(t, [*tagma, *every, *depth, *taper], *anchor, *facing)?;
        },
        Rule::Differentiate { tagma, at, kind } => differentiate(t, *tagma, *at, kind)?,
        Rule::Accrete { tagma, how } => accrete(named(t, *tagma)?, how)?,
        Rule::Symmetry { tagma, symmetry } => {
            if matches!(symmetry, Symmetry::Radial { arms } if *arms < 2) {
                return Err("a radial run of fewer than two arms".into());
            }
            named(t, *tagma)?.symmetry = Some(*symmetry);
        },
        Rule::Radiate { tagma, arms, fused } => radiate(t, *tagma, *arms, *fused)?,
        Rule::Fuse { runs } => fuse(t, runs)?,
        Rule::Partner { tagma, kept } => named(t, *tagma)?.slot = Some(Slot { kept: kept.clone() }),
        Rule::Deposit { rate, decay, .. } if *rate == 0 || *decay == 0 => {
            return Err("a deposit that pays or decays nothing".into());
        },
        Rule::Deposit { .. } => {},
        Rule::Allocate { total } => allocate(t, usize::from(*total)),
    }
    Ok(())
}

pub fn regrown(d: &Development) -> Result<Development> {
    let grammar = d.grammar.as_ref().ok_or("a development with no grammar")?;
    let mut grown = d.clone();
    grown.recipe.tagmata = unfold(grammar)?;
    Ok(grown)
}

fn named(t: &mut [Tagma], tagma: u8) -> Result<&mut Tagma> {
    t.get_mut(usize::from(tagma)).ok_or_else(|| format!("a rule names tagma {tagma}, which is not there"))
}

fn push(t: &mut Vec<Tagma>, tagma: Tagma) -> Result<u8> {
    if t.len() >= MOST {
        return Err(format!("a grammar unfolds to more than {MOST} tagmata"));
    }
    t.push(tagma);
    Ok((t.len() - 1) as u8)
}

struct Run {
    head: u8,
    len: u8,
}

fn cut(t: &mut Vec<Tagma>, run: &Run, every: u8) -> Result<Vec<(u8, bool)>> {
    let mut pieces = vec![(run.head, run.len >= every)];
    if run.len > every {
        let proto = t[usize::from(run.head)].clone();
        t[usize::from(run.head)].segments = every;
        let (mut rest, mut prev, mut done) = (run.len - every, run.head, every);
        while rest > 0 {
            let n = rest.min(every);
            let harden = proto.harden.as_ref().and_then(|h| {
                Some(Hardened { oldest: h.oldest.checked_sub(done).filter(|o| *o > 0)?, ..h.clone() })
            });
            let piece = Tagma { segments: n, parent: Some(prev), anchor: Anchor::Tip, harden, slot: None, ..proto.clone() };
            prev = push(t, piece)?;
            pieces.push((prev, n == every));
            rest -= n;
            done += n;
        }
    }
    Ok(pieces)
}

fn clear(socket: Facing, run: usize, next: Option<usize>) -> Facing {
    let free = |a: &usize| *a != run && Some(*a) != next;
    match socket.axis().0 {
        a if free(&a) => socket,
        _ => (0..3).find(free).map_or(socket, |a| ALONG[a]),
    }
}

fn branch(t: &mut Vec<Tagma>, [tagma, every, depth, taper]: [u8; 4], anchor: Anchor, facing: Facing) -> Result<()> {
    let bearer = named(t, tagma)?.facing.axis().0;
    if every == 0 {
        return Err("a branch at every 0th segment".into());
    }
    if depth > 2 {
        return Err("a branch deeper than two levels would turn back on its sisters".into());
    }
    let turn = facing.axis().0;
    if turn == bearer {
        return Err("a branch turned along the run that bears it".into());
    }
    let turns = [facing, ALONG[3 - bearer - turn]];
    let mut runs = vec![Run { head: tagma, len: t[usize::from(tagma)].segments }];
    for level in 0..usize::from(depth) {
        let (run_axis, next) = (turns[level].axis().0, (level + 1 < usize::from(depth)).then(|| turns[1].axis().0));
        let mut made = vec![];
        for run in &runs {
            let proto = t[usize::from(run.head)].clone();
            for (piece, whole) in cut(t, run, every)? {
                let len = run.len.saturating_sub(taper);
                if !whole || len == 0 {
                    continue;
                }
                let side = Tagma {
                    segments: len,
                    parent: Some(piece),
                    anchor,
                    facing: turns[level],
                    harden: None,
                    pool: None,
                    slot: None,
                    socket: if proto.bears.is_some() { clear(proto.socket, run_axis, next) } else { proto.socket },
                    ..proto.clone()
                };
                made.push(Run { head: push(t, side)?, len });
            }
        }
        runs = made;
    }
    Ok(())
}

const QUARTERS: usize = 4;

fn radiate(t: &mut Vec<Tagma>, tagma: u8, arms: u8, fused: bool) -> Result<()> {
    if arms < 2 {
        return Err("a radial run of fewer than two arms".into());
    }
    let run = named(t, tagma)?.clone();
    if run.parent.is_none() || !run.facing.horizontal() {
        return Err("a run copied round the vertical must join a parent and run level".into());
    }
    let shown = usize::from(arms).min(QUARTERS);
    for arm in 1..shown {
        let places = arm * (QUARTERS / shown);
        let copy = Tagma { facing: run.facing.turned(places), socket: run.socket.turned(places), slot: None, ..run.clone() };
        push(t, copy)?;
    }
    if fused {
        let copies = (t.len() - shown + 1..t.len()).map(|i| i as u8);
        fuse(t, &std::iter::once(tagma).chain(copies).collect::<Vec<_>>())?;
    }
    Ok(())
}

fn fuse(t: &mut [Tagma], runs: &[u8]) -> Result<()> {
    let Some(first) = runs.first().copied() else {
        return Err("a fuse that names no run".into());
    };
    if runs.iter().enumerate().any(|(i, r)| runs[..i].contains(r)) {
        return Err("a fuse that names a run twice".into());
    }
    for run in runs {
        named(t, *run)?.pool = Some(first);
    }
    Ok(())
}

fn accrete(run: &mut Tagma, how: &Accretion) -> Result<()> {
    match how {
        Accretion::Harden { oldest: 0, .. } => return Err("a run that hardens none of its segments".into()),
        Accretion::Harden { oldest, kind } => run.harden = Some(Hardened { oldest: *oldest, kind: kind.clone() }),
        Accretion::Cover { kind, socket } => {
            if run.bears.is_some() {
                return Err("a covering on a run that already bears a kind".into());
            }
            (run.bears, run.per_segment, run.socket) = (Some(kind.clone()), 1, *socket);
        },
    }
    Ok(())
}

fn differentiate(t: &mut Vec<Tagma>, tagma: u8, at_: u8, kind: &Key) -> Result<()> {
    let run = named(t, tagma)?;
    if at_ == 0 || at_ >= run.segments {
        return Ok(());
    }
    let far = Tagma {
        segments: run.segments - at_,
        segment: kind.clone(),
        parent: Some(tagma),
        anchor: Anchor::Tip,
        slot: None,
        harden: run.harden.as_ref().and_then(|h| Some(Hardened { oldest: h.oldest.checked_sub(at_).filter(|o| *o > 0)?, ..h.clone() })),
        ..run.clone()
    };
    run.segments = at_;
    push(t, far).map(|_| ())
}

fn allocate(t: &mut [Tagma], total: usize) {
    while t.iter().map(|r| usize::from(r.segments)).sum::<usize>() > total {
        let Some((longest, _)) = t.iter().enumerate().max_by_key(|(i, r)| (r.segments, *i)) else {
            return;
        };
        if t[longest].segments <= 1 {
            return;
        }
        t[longest].segments -= 1;
    }
}

#[cfg(test)]
mod tests;
