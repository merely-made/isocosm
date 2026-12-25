use std::collections::{BTreeMap, BTreeSet};

use mere_records::keyed::Records;

use crate::{ASIDE, Aside, PART, Part, Played, Point, START, Start, parse};

/// Everything shared about one campaign's history.
#[derive(Clone, Debug, Default)]
pub struct Chain {
    starts: BTreeMap<String, Start>,
    parts: BTreeMap<String, Part>,
    asides: BTreeSet<String>,
}

/// A point nothing follows: where the campaign stands, or one of the places
/// it stands when devices played apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct End {
    pub point: Point,
    pub played: Played,
    pub aside: bool,
}

/// What a device's file must take to reach a point.
#[derive(Clone, Debug, PartialEq)]
pub struct Route<'a> {
    /// The checkpoint to begin again from, when the file cannot go on.
    pub start: Option<&'a Start>,
    /// In playing order. The first may reach back before the file's point.
    pub parts: Vec<&'a Part>,
}

/// Where a file at one point stands against an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Same,
    Behind,
    /// The file is past this end, or on another branch, or not yet shared.
    Elsewhere,
}

impl Chain {
    pub fn of(records: &Records, session: &str) -> Result<Self, String> {
        let mut chain = Self::default();
        let ours = |id: &str| {
            id.strip_prefix(session)?
                .strip_prefix('/')
                .map(str::to_owned)
        };
        for (id, body) in records.of(START) {
            if let Some(digest) = ours(id) {
                chain.starts.insert(digest, parse(id, body)?);
            }
        }
        for (id, body) in records.of(PART) {
            if let Some(digest) = ours(id) {
                chain.parts.insert(digest, parse(id, body)?);
            }
        }
        for (id, body) in records.of(ASIDE) {
            if let Some(digest) = ours(id) {
                parse::<Aside>(id, body)?;
                chain.asides.insert(digest);
            }
        }
        Ok(chain)
    }

    pub fn parts(&self) -> impl Iterator<Item = &Part> {
        self.parts.values()
    }

    pub fn starts(&self) -> impl Iterator<Item = &Start> {
        self.starts.values()
    }

    /// Every point the records name, latest first.
    pub fn points(&self) -> Vec<&Point> {
        let parts = self.parts.values();
        let named = parts.flat_map(|part| part.between.iter().chain([&part.after, &part.to]));
        let points: BTreeSet<_> = named
            .chain(self.starts.values().map(|start| &start.at))
            .collect();
        points.into_iter().rev().collect()
    }

    /// The ends to offer, latest played first. When every end was set aside,
    /// by devices that chose apart, each is offered again.
    pub fn ends(&self) -> Vec<End> {
        let parts = self.parts.values();
        let followed: BTreeSet<&str> = parts
            .flat_map(|part| part.between.iter().chain([&part.after]))
            .map(|point| point.digest.as_str())
            .collect();
        let parts = self.parts.values().map(|part| (&part.to, &part.played));
        let starts = self.starts.values().map(|start| (&start.at, &start.played));
        let mut ends: BTreeMap<&str, End> = BTreeMap::new();
        for (point, played) in starts.chain(parts) {
            if !followed.contains(point.digest.as_str()) {
                let end = End {
                    point: point.clone(),
                    played: played.clone(),
                    aside: self.asides.contains(&point.digest),
                };
                ends.insert(&point.digest, end);
            }
        }
        let mut ends: Vec<End> = ends.into_values().collect();
        if ends.iter().all(|end| end.aside) {
            ends.iter_mut().for_each(|end| end.aside = false);
        }
        let last = |end: &End| {
            (
                end.played.at_ms,
                end.point.sequence,
                end.point.digest.clone(),
            )
        };
        ends.sort_by_key(|end| std::cmp::Reverse(last(end)));
        ends
    }

    /// The parts that lead to `to`, back as far as `reached` or the records go.
    fn back<'a>(
        &'a self,
        to: &'a Point,
        mut reached: impl FnMut(&Point, &[&'a Part]) -> bool,
    ) -> bool {
        let mut parts: Vec<&Part> = Vec::new();
        let mut at = to;
        loop {
            if reached(at, &parts) {
                return true;
            }
            let Some(part) = self.leading_to(at) else {
                return false;
            };
            parts.push(part);
            for point in part
                .between
                .iter()
                .rev()
                .filter(|point| point.sequence < at.sequence)
            {
                if reached(point, &parts) {
                    return true;
                }
            }
            at = &part.after;
        }
    }

    fn leading_to(&self, point: &Point) -> Option<&Part> {
        self.parts.get(&point.digest).or_else(|| {
            self.parts
                .values()
                .find(|part| part.between.contains(point))
        })
    }

    pub fn standing(&self, here: &Point, end: &Point) -> Standing {
        match here == end {
            true => Standing::Same,
            false if self.back(end, |point, _| point == here) => Standing::Behind,
            false => Standing::Elsewhere,
        }
    }

    /// The shortest way to `to` for a file at `here`, or for a new file.
    /// `None` when what the records still hold does not lead there.
    pub fn route<'a>(&'a self, here: Option<&Point>, to: &'a Point) -> Option<Route<'a>> {
        let whole = |parts: &[&Part]| parts.iter().all(|part| part.body.is_some());
        let mut found: Vec<&'a Part> = Vec::new();
        let mut start = None;
        let near = here.is_some_and(|here| {
            self.back(to, |point, parts| {
                found = parts.to_vec();
                point == here && whole(parts)
            })
        });
        if !near {
            let reached = self.back(to, |point, parts| {
                // A start inside a part is of no use: its records begin before it.
                let edge = parts.last().is_none_or(|part| part.after == *point);
                start = self
                    .starts
                    .get(&point.digest)
                    .filter(|_| edge && whole(parts));
                found = parts.to_vec();
                start.is_some()
            });
            if !reached {
                return None;
            }
        }
        found.reverse();
        Some(Route {
            start,
            parts: found,
        })
    }
}
