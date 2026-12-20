use crate::{Result, Session, schema::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

mod source;
pub use source::ScoringSource;

pub fn complexity(session: &Session, lineage: &str) -> usize {
    let catalogue = &session.sim.genesis().rules.functions;
    let mut functions = BTreeSet::new();
    let mut systems = BTreeSet::new();
    for g in session.sim.state().population.groups.values() {
        let e = &g.entity;
        if !e.alive || e.lineage != lineage {
            continue;
        }
        functions.extend(
            e.living()
                .flat_map(|(_, p)| &p.functions)
                .filter(|f| catalogue.contains_key(*f)),
        );
        systems.extend(
            e.systems
                .iter()
                .filter(|(_, s)| crate::systems::realizes(e, s))
                .map(|(name, _)| name),
        );
    }
    functions.len() + systems.len()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub held: u128,
    pub members: u64,
    pub ticks: Tick,
}

impl Score {
    pub fn beats(&self, other: &Score) -> bool {
        (self.held, self.members) > (other.held, other.members)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub name: Key,
    pub commands: Vec<crate::history::Command>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub lineage: Key,
    pub considered: Vec<(Key, Score)>,
    pub committed: Option<Key>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drifted: bool,
}

pub fn standing(session: &Session, lineage: &str) -> (u128, u64) {
    let rules = &session.sim.genesis().rules;
    let living = session.sim.state().population.groups.values();
    living
        .filter(|g| g.entity.alive && g.entity.lineage == lineage && !rules.dormant(&g.entity))
        .fold((0, 0), |(held, n), g| {
            let mass = crate::meaning::mass(&crate::anatomy::books(&g.entity), rules);
            let pool: i128 = g.pool.iter().filter(|(k, _)| crate::meaning::matter(rules, k))
                .map(|(_, v)| *v).sum();
            let banded = (mass * u128::from(g.count)).saturating_add_signed(pool);
            (held + banded, n + g.count)
        })
}

pub fn score(
    session: &Session,
    lineage: &str,
    candidate: &Candidate,
    ticks: Tick,
) -> Result<Score> {
    score_using(session, lineage, candidate, ticks, &mut |copy, ticks| {
        copy.advance(ticks).map(|_| ())
    })
}

pub fn score_using(
    session: &Session, lineage: &str, candidate: &Candidate, ticks: Tick,
    advance: &mut dyn FnMut(&mut Session, Tick) -> Result<()>,
) -> Result<Score> {
    let now = session.sim.state().tick;
    let copy = session.fork_at(now, format!("branch:score:{}", candidate.name))?;
    grow_score(copy, lineage, candidate, ticks, advance)
}

pub fn par(session: &Session, lineage: &str, span: Tick) -> Result<u128> {
    par_using(session, lineage, span, &mut |copy, ticks| copy.advance(ticks).map(|_| ()))
}

pub fn par_using(session: &Session, lineage: &str, span: Tick,
    advance: &mut dyn FnMut(&mut Session, Tick) -> Result<()>) -> Result<u128> {
    let now = session.sim.state().tick;
    grow_par(session.fork_at(now, "branch:par".into())?, lineage, span, advance)
}

pub fn score_held(session: &Session, lineage: &str, candidate: &Candidate, ticks: Tick,
    advance: &mut dyn FnMut(&mut Session, Tick) -> Result<()>) -> Result<Score> {
    grow_score(held(session, format!("branch:score:{}", candidate.name)), lineage, candidate, ticks, advance)
}

pub fn par_held(session: &Session, lineage: &str, span: Tick,
    advance: &mut dyn FnMut(&mut Session, Tick) -> Result<()>) -> Result<u128> {
    grow_par(held(session, "branch:par".into()), lineage, span, advance)
}

fn held(session: &Session, branch: Key) -> Session {
    let mut copy = session.clone();
    copy.branch = branch;
    copy
}

fn grow_par(mut copy: Session, lineage: &str, span: Tick,
    advance: &mut dyn FnMut(&mut Session, Tick) -> Result<()>) -> Result<u128> {
    let mut most = standing(&copy, lineage).0;
    for _ in 0..span {
        advance(&mut copy, 1)?;
        most = most.max(standing(&copy, lineage).0);
    }
    Ok(most)
}

fn grow_score(mut copy: Session, lineage: &str, candidate: &Candidate, ticks: Tick,
    advance: &mut dyn FnMut(&mut Session, Tick) -> Result<()>) -> Result<Score> {
    for command in &candidate.commands {
        copy.command(command.clone())?;
    }
    advance(&mut copy, ticks)?;
    let (held, members) = standing(&copy, lineage);
    Ok(Score {
        held,
        members,
        ticks,
    })
}

pub fn adapt(
    session: &mut Session,
    played: Option<&str>,
    candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>,
    ticks: Tick,
) -> Result<Vec<Turn>> {
    adapt_using(session, played, candidates, ticks, &mut score)
}

pub fn adapt_using(
    session: &mut Session, played: Option<&str>,
    candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>, ticks: Tick,
    score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>,
) -> Result<Vec<Turn>> {
    let epoch = session.sim.genesis().rules.epoch_ticks;
    let since = session.sim.state().tick.saturating_sub(epoch);
    adapt_since_using(session, played, since, candidates, ticks, score)
}

pub fn adapt_since_using(
    session: &mut Session, played: Option<&str>, since: Tick,
    candidates: &dyn Fn(&Session, &str) -> Vec<Candidate>, ticks: Tick,
    score: &mut dyn FnMut(&Session, &str, &Candidate, Tick) -> Result<Score>,
) -> Result<Vec<Turn>> {
    let mut lines: Vec<(usize, Key)> = session
        .sim
        .state()
        .lineages
        .keys()
        .filter(|l| Some(l.as_str()) != played)
        .filter(|l| standing(session, l).1 > 0)
        .map(|l| (complexity(session, l), l.clone()))
        .collect();
    lines.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut turns = Vec::new();
    for (_, lineage) in lines {
        let drifted = super::drift::commit(session, &lineage, since)?;
        let offered = candidates(session, &lineage);
        if offered.is_empty() {
            if drifted {
                turns.push(Turn { lineage, considered: vec![], committed: None, drifted });
            }
            continue;
        }
        let stay = Candidate {
            name: "candidate:stay".into(),
            commands: vec![],
        };
        let mut considered = Vec::new();
        let mut best: Option<(Score, &Candidate)> = None;
        for c in std::iter::once(&stay).chain(&offered) {
            let s = score(session, &lineage, c, ticks)?;
            considered.push((c.name.clone(), s));
            if best.is_none_or(|(b, _)| s.beats(&b)) {
                best = Some((s, c));
            }
        }
        let chosen = best.map(|(_, c)| c).filter(|c| !c.commands.is_empty());
        if let Some(c) = chosen {
            for command in &c.commands {
                session.command(command.clone())?;
            }
        }
        turns.push(Turn {
            lineage,
            considered,
            committed: chosen.map(|c| c.name.clone()),
            drifted,
        });
    }
    Ok(turns)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod coarse_tests;
