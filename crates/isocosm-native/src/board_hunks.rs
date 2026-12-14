// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Truth-side cut of an encounter's solid cells. The card contains neither
//! the full hunk content nor the unfiltered origins of a settling action.

use crate::native::{GameBindings, eye};
use cosmograph::Session;
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::encounter_board::{EncounterBoard, HunkCell, HunkLayer, TerrainCell};
use isometer_core::hunk::{Hunk, Rest};
use isometer_space::{hunks::HunkTable, places, store, volume::Volume};
use std::collections::BTreeMap;

#[path = "board_hunks/motion.rs"]
mod motion;
pub(crate) use motion::settle;

#[cfg(test)]
#[path = "board_hunks/tests.rs"]
mod tests;

type Cell = [i64; 3];
type Sections = BTreeMap<String, Vec<u8>>;

// Presentation bounds in base cells, independent of a pack's square size.
// A sparse or enormous board never requests a site-wide terrain scan.
const RADIUS: i64 = 16;
const MAX_CELLS: usize = 4096;

struct Frame {
    center: Cell,
    volume: Volume,
    ceiling: i64,
    eye: Option<(Cell, u64)>,
}

impl Frame {
    fn new(
        board: &EncounterBoard,
        session: &Session,
        game: &GameBindings,
        access: OrdinaryAccess,
    ) -> Option<Self> {
        let site = board.site;
        let player = access.seat == Seat::Player;
        let token = if player {
            crate::native::current_access(session, access).ok()?;
            let subject = access.subject?.0;
            board.tokens.iter().find(|t| t.body == subject)?
        } else {
            board
                .tokens
                .iter()
                .find(|t| t.active)
                .or_else(|| board.tokens.first())?
        };
        let body = session.sim.state().population.get(token.body)?;
        if body.resident_site() != Some(site) {
            return None;
        }
        let center = token.at;
        let (volume, eye) =
            if !player && let Some(pose) = session.sim.state().spatial_poses.get(&token.body) {
                // Native encounters can have a resident pose without an authored
                // table placement. It is not a substitute for a player's eye.
                if pose.site != site
                    || pose.arrived != body.arrived
                    || pose.pose.at != center
                    || body.patch.is_none()
                {
                    return None;
                }
                let template = session.sim.genesis().rules.spatial_templates.as_ref()?;
                let w = cosmograph::spatial::embodiment::site_window(template, center);
                (session.sim.volume(site, w.min, w.max, w.depth).ok()?, None)
            } else {
                let position = game.positions().values().find(|p| p.entity == token.body)?;
                if position.placement.site != site || position.current(session).ok()? != center {
                    return None;
                }
                // Recompose occupancy: a hunk can settle without changing the
                // terrain edit revision used to cache placement geometry.
                let w = &position.placement.window;
                let volume = session.sim.volume(site, w.min, w.max, w.depth).ok()?;
                let observer = if player {
                    eye::current(session, game, token.body, site).ok()?;
                    let (at, range) = position.current_eye(session).ok()??;
                    let places = places::Places::derive(&volume, position.placement.places).ok()?;
                    if places.place_at(at) != body.patch
                        || places.place_at(center) != body.patch
                        || !clear(&volume, at)
                        || !clear(&volume, center)
                    {
                        return None;
                    }
                    Some((at, range))
                } else {
                    None
                };
                (volume, observer)
            };
        let ceiling = volume.ceiling();
        Some(Self {
            center,
            volume,
            ceiling,
            eye,
        })
    }

    fn distance(&self, at: Cell) -> u64 {
        span(self.center, at)
    }

    fn visible(&self, at: Cell) -> bool {
        if self.distance(at) > RADIUS as u64
            || !self.volume.holds(at[0], at[2])
            || at[1] < self.volume.datum
            || at[1] >= self.ceiling
        {
            return false;
        }
        // Eye::sees requires a clear destination in a realized place. These
        // are solid endpoints, so use the same open ray and range directly.
        self.eye.is_none_or(|(eye, range)| {
            let d = span(eye, at);
            d <= range
                && d.checked_mul(d)
                    .and_then(|n| n.checked_mul(2))
                    .is_some_and(|n| n <= i64::MAX as u64)
                && places::ray(&self.volume, eye, at)
        })
    }

    fn surface(&self, at: Cell) -> bool {
        (0..3).any(|axis| {
            [-1, 1].into_iter().any(|step| {
                let mut next = at;
                next[axis] = next[axis].saturating_add(step);
                clear(&self.volume, next)
            })
        })
    }

    // Only a clear, disclosed path earns an animation. A path behind a
    // corner must not reveal its hidden start or draw through a wall.
    fn track(&self, from: Cell, at: Cell) -> bool {
        if from == at || !self.visible(from) {
            return false;
        }
        if self.eye.is_none() {
            return true;
        }
        let n = span(from, at) as i64;
        (0..n).all(|i| {
            let cell = [0, 1, 2].map(|k| from[k] + ((at[k] - from[k]) * i).div_euclid(n));
            clear(&self.volume, cell) && self.visible(cell)
        })
    }

    fn ground(&self, session: &Session, remaining: usize) -> Option<Vec<TerrainCell>> {
        let site = self.volume.site;
        let baseline = store::Baseline::of(&session.sim.atlas().ok()?, site).ok()?;
        let empty = store::empty(0);
        let held = session.sim.state().stores.get(&site).unwrap_or(&empty);
        let m = self.volume.materials;
        let mut cells = Vec::new();
        let range = |k: usize| {
            self.center[k].saturating_sub(RADIUS)..=self.center[k].saturating_add(RADIUS)
        };
        for x in range(0) {
            for z in range(2) {
                if !self.volume.holds(x, z) {
                    continue;
                }
                for y in range(1) {
                    if y < self.volume.datum || y >= self.ceiling {
                        continue;
                    }
                    let at = [x, y, z];
                    let material = self.volume.material(at)?;
                    // The store, not the occupancy overlay, owns terrain.
                    // A resting piece (including a neighbour's) is never ground.
                    if material != m.air
                        && material != m.water
                        && self.surface(at)
                        && store::material(held, &baseline, at) == material
                        && self.visible(at)
                    {
                        cells.push(TerrainCell {
                            at,
                            material: material.into(),
                        });
                    }
                }
            }
        }
        cells.sort_unstable_by_key(|c| (self.distance(c.at), c.at));
        cells.truncate(remaining);
        Some(cells)
    }
}

fn span(a: Cell, b: Cell) -> u64 {
    (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0)
}

fn clear(volume: &Volume, at: Cell) -> bool {
    volume
        .material(at)
        .is_some_and(|m| m == volume.materials.air || m == volume.materials.water)
}

pub(super) fn layer(
    board: &EncounterBoard,
    session: &Session,
    sections: &Sections,
    game: &GameBindings,
    access: OrdinaryAccess,
) -> Option<HunkLayer> {
    let frame = Frame::new(board, session, game, access)?;
    project(&frame, session, sections)
}

fn project(frame: &Frame, session: &Session, sections: &Sections) -> Option<HunkLayer> {
    let site = frame.volume.site;
    let atlas = session.sim.atlas().ok()?;
    let empty = HunkTable::default();
    let table = session.sim.state().hunks.get(&site).unwrap_or(&empty);
    let starts = motion::read(session, sections, site);
    let mut cells = Vec::new();
    for hunk in table.all(&atlas, site).ok()?.into_values() {
        if !matches!(hunk.rest, Rest::Resting { .. }) {
            continue;
        }
        let content = table.content(&atlas, hunk.content)?;
        let (rotation, origin) = hunk.placement.on_grid(hunk.pivot)?;
        let start = starts.get(&hunk.id).and_then(|hint| hint.checked(&hunk));
        for (voxel, material) in content.solid() {
            let local = voxel.map(i64::from);
            let at = offset(origin, rotation.cell(local))?;
            if frame.visible(at) && frame.volume.material(at) == Some(material) {
                let from = start
                    .and_then(|(r, base)| offset(base, r.cell(local)))
                    .filter(|from| frame.track(*from, at));
                cells.push((
                    HunkCell {
                        id: hunk.id.0,
                        at,
                        material: material.into(),
                        from,
                    },
                    hunk.revision,
                ));
            }
        }
    }
    cells.sort_unstable_by_key(|(c, _)| (frame.distance(c.at), c.id, c.at));
    cells.truncate(MAX_CELLS);
    let motion: Vec<_> = cells.iter().filter(|(c, _)| c.from.is_some()).collect();
    let revision = if motion.is_empty() {
        0
    } else {
        u64::from_str_radix(&cosmograph::digest(&(site, motion))[..16], 16)
            .ok()?
            .max(1)
    };
    let terrain = frame.ground(session, MAX_CELLS - cells.len())?;
    Some(HunkLayer {
        site,
        hunks: cells.into_iter().map(|(cell, _)| cell).collect(),
        terrain,
        revision,
    })
}

fn offset(origin: Cell, delta: Cell) -> Option<Cell> {
    Some([
        origin[0].checked_add(delta[0])?,
        origin[1].checked_add(delta[1])?,
        origin[2].checked_add(delta[2])?,
    ])
}
