// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A single bounded presentation hint within the same product transaction
//! as a ruleset action. AdmitHunks records the host handback, not the start;
//! SettleHunks records only the site. A piece can be born and come to rest
//! within one action, so comparing consecutive boards misses its entire fall.
//! Neither the ruleset nor the simulator reads this section for any decision.

use super::{BTreeMap, Cell, Hunk, Rest, Sections, Session};
use cosmograph::Command;
use isometer_core::hunk::{CubeRotation, HunkId};
use isometer_space::hunks::nearest_grid;
use serde::{Deserialize, Serialize};

const SECTION: &str = "vtt:board-motion:v1";
const MAX_STARTS: usize = 1024;
const MAX_BYTES: usize = 256 * 1024;

#[derive(Serialize, Deserialize)]
struct Motion {
    tail: String,
    starts: Vec<Start>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Start {
    site: u64,
    id: HunkId,
    admission: u64,
    rotation: u8,
    origin: Cell,
    stamp: String,
}

impl Start {
    fn stamp(&self, hunk: &Hunk) -> String {
        cosmograph::digest(&(self.site, self.admission, self.rotation, self.origin, hunk))
    }

    pub(super) fn checked(&self, hunk: &Hunk) -> Option<(CubeRotation, Cell)> {
        if self.id != hunk.id || self.stamp != self.stamp(hunk) {
            return None;
        }
        Some((CubeRotation::new(self.rotation)?, self.origin))
    }
}

/// Publish hints only after the host has accepted the whole settle. Losing
/// a hint can only remove animation, never refuse or alter an accepted act.
pub(crate) fn settle(session: &mut Session, sections: &mut Sections) -> Result<(), String> {
    let before = session.entries.len();
    let moving: Vec<_> = session
        .sim
        .state()
        .hunks
        .iter()
        .flat_map(|(&site, table)| {
            table
                .hunks
                .values()
                .filter(|h| h.rest == Rest::Moving)
                .map(move |h| (site, h.clone()))
        })
        .take(MAX_STARTS)
        .collect();
    crate::native::hunks::settle(session)?;
    sections.remove(SECTION);
    let mut admitted = BTreeMap::new();
    for entry in &session.entries[before..] {
        if let Command::AdmitHunks { site, .. } | Command::SettleHunks { site } = &entry.command {
            admitted.insert(*site, entry.order);
        }
    }
    let mut starts = vec![];
    for (site, h) in moving {
        let Some(&admission) = admitted.get(&site) else {
            continue;
        };
        let Some(end) = session
            .sim
            .state()
            .hunks
            .get(&site)
            .and_then(|t| t.hunks.get(&h.id))
        else {
            continue;
        };
        if !matches!(end.rest, Rest::Resting { .. })
            || h.content != end.content
            || h.pivot != end.pivot
            || h.placement == end.placement
            || h.revision.checked_add(1) != Some(end.revision)
        {
            continue;
        }
        let (rotation, origin) = nearest_grid(&h.placement, h.pivot);
        let mut start = Start {
            site,
            id: h.id,
            admission,
            rotation: rotation.index(),
            origin,
            stamp: String::new(),
        };
        start.stamp = start.stamp(end);
        starts.push(start);
    }
    if !starts.is_empty()
        && let Some(entry) = session.entries.last()
        && let Ok(bytes) = serde_json::to_vec(&Motion {
            tail: entry.id.clone(),
            starts,
        })
        && bytes.len() <= MAX_BYTES
    {
        sections.insert(SECTION.into(), bytes);
    }
    Ok(())
}

pub(super) fn read(session: &Session, sections: &Sections, site: u64) -> BTreeMap<HunkId, Start> {
    let Some(bytes) = sections.get(SECTION).filter(|v| v.len() <= MAX_BYTES) else {
        return BTreeMap::new();
    };
    let Ok(motion) = serde_json::from_slice::<Motion>(bytes) else {
        return BTreeMap::new();
    };
    if motion.starts.len() > MAX_STARTS
        || !session
            .entries
            .last()
            .is_some_and(|e| e.id == motion.tail && e.tick == session.sim.state().tick)
    {
        return BTreeMap::new();
    }
    motion
        .starts
        .into_iter()
        .filter_map(|start| {
            if start.site != site {
                return None;
            }
            let entry = session
                .entries
                .get(usize::try_from(start.admission).ok()?)?;
            match &entry.command {
                Command::AdmitHunks { site: s, .. } | Command::SettleHunks { site: s }
                    if *s == site && entry.tick == session.sim.state().tick =>
                {
                    Some((start.id, start))
                },
                _ => None,
            }
        })
        .collect()
}
