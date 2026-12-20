use super::{
    Competition, Competitor,
    aggregate::{self, Seen},
    draws::Stream,
};
use crate::{
    Result,
    meaning::value,
    rules::{Mind, Rules},
    schema::*,
    simulation::Work,
};
use std::{cmp::Ordering, collections::BTreeMap};

#[cfg(test)]
mod tests;

pub(super) trait Sides {
    fn act(&mut self, side: usize, process: &str) -> Result<()>;
    fn member(&self, side: usize) -> &Entity;
}

pub(super) type Known = BTreeMap<(Entity, Key), Entity>;

pub(super) struct Copies<'a> {
    pub states: [Entity; 2],
    pub known: Option<&'a mut Known>,
    pub rules: &'a Rules,
    pub ground: &'a Ground<'a>,
    pub work: &'a mut Work,
}

impl Sides for Copies<'_> {
    fn act(&mut self, side: usize, process: &str) -> Result<()> {
        let key = (self.states[side].clone(), process.to_string());
        if let Some(next) = self.known.as_ref().and_then(|k| k.get(&key)) {
            self.states[side] = next.clone();
            return Ok(());
        }
        let p = &self.rules.processes[process];
        if !aggregate::site_free(p) {
            return Err(format!("{process} reads the site; a fight cannot take it"));
        }
        self.work.evaluations += 1;
        self.work.represented += 1;
        let mut site = self.ground.site.clone();
        let (ground, tick, run) = (self.ground.site, self.ground.tick, aggregate::Run::Free);
        let next = aggregate::apply(
            p,
            &key.0,
            ground,
            &mut site,
            1,
            tick,
            (self.rules, None),
            run,
        )?
        .ok_or_else(|| format!("{process} was blocked in a fight"))?;
        self.work.accepted += 1;
        self.states[side] = next.clone();
        if let Some(known) = self.known.as_mut() {
            known.insert(key, next);
        }
        Ok(())
    }
    fn member(&self, side: usize) -> &Entity {
        &self.states[side]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    Round,
    Spend,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fight {
    pub winner: usize,
    pub acts: [Vec<Act>; 2],
    pub breaks: [Option<bool>; 2],
}

pub fn bearing(mind: &Mind, e: &Entity) -> i64 {
    let traits: i64 = e
        .traits
        .iter()
        .filter_map(|t| mind.bearing_traits.get(t))
        .sum();
    mind.bearing.saturating_add(traits)
}

pub fn past_bearing(mind: &Mind, e: &Entity) -> bool {
    let strain = i64::try_from(value(&e.accounts, &mind.strain)).unwrap_or(i64::MAX);
    strain > bearing(mind, e)
}

pub fn rise(mind: &Mind, e: &Entity, mood: i64) -> u64 {
    let traits: i64 = e
        .traits
        .iter()
        .filter_map(|t| mind.rise_traits.get(t))
        .sum();
    mind.rise
        .saturating_add(traits)
        .saturating_add(mind.stake.saturating_mul(mood))
        .clamp(0, 1000) as u64
}

pub(super) struct Ground<'a> {
    pub site: &'a Site,
    pub tick: Tick,
    pub rules: &'a Rules,
}

fn reserve(sides: &impl Sides, kinds: [&Competitor; 2], side: usize) -> u64 {
    value(&sides.member(side).accounts, &kinds[side].body)
}

fn standing(sides: &impl Sides, kinds: [&Competitor; 2], shift: &[i64; 2], side: usize) -> i64 {
    let body = i64::try_from(reserve(sides, kinds, side)).unwrap_or(i64::MAX);
    body.saturating_add(shift[side])
}

pub(super) fn fight(
    c: &Competition,
    mind: &Mind,
    kinds: [&Competitor; 2],
    ground: &Ground,
    sides: &mut impl Sides,
    s: &mut Stream,
) -> Result<Fight> {
    let advantage = i64::try_from(c.advantage).unwrap_or(i64::MAX);
    let mut shift = [0i64; 2];
    let mut breaks = [None; 2];
    let mut acts: [Vec<Act>; 2] = Default::default();
    loop {
        let (a, b) = (
            standing(sides, kinds, &shift, 0),
            standing(sides, kinds, &shift, 1),
        );
        let mut loser = match a.cmp(&b) {
            Ordering::Less => 0,
            Ordering::Greater => 1,
            Ordering::Equal => s.below(2) as usize,
        };
        if s.below(1000) < u64::from(c.upset) {
            loser = 1 - loser;
        }
        for (side, taken) in acts.iter_mut().enumerate() {
            sides.act(side, &c.round)?;
            taken.push(Act::Round);
        }
        for _ in 0..c.cost.min(reserve(sides, kinds, loser)) {
            let before = reserve(sides, kinds, loser);
            sides.act(loser, &kinds[loser].spend)?;
            if reserve(sides, kinds, loser) >= before {
                return Err(format!("{} spent no reserve", kinds[loser].spend));
            }
            acts[loser].push(Act::Spend);
        }
        if reserve(sides, kinds, loser) == 0 {
            return Ok(Fight {
                winner: 1 - loser,
                acts,
                breaks,
            });
        }
        for side in 0..2 {
            let e = sides.member(side);
            if breaks[side].is_some() || !past_bearing(mind, e) {
                continue;
            }
            let seen = Seen {
                member: Some(e),
                site: ground.site,
                tick: ground.tick,
                rules: ground.rules,
                lineages: None,
            };
            let up = s.below(1000) < rise(mind, e, seen.mood()?);
            breaks[side] = Some(up);
            shift[side] = if up { advantage } else { -advantage };
        }
        let (a, b) = (
            standing(sides, kinds, &shift, 0),
            standing(sides, kinds, &shift, 1),
        );
        if a.abs_diff(b) > c.margin {
            return Ok(Fight {
                winner: usize::from(b > a),
                acts,
                breaks,
            });
        }
    }
}
