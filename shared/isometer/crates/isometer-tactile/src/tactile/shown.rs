// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What a peer draws between admitted placements (destructible volumes
//! brief §9; case 1317; the hunks plan's H17).
//!
//! Each hunk keeps the placement the log admitted and a shown pose drawn
//! from it. With the peer's simulation on, a logged edit, split or push
//! spawns or wakes the peer's own conatus bodies from the admitted
//! placements, and a moving hunk's shown pose follows its body. Each
//! admission re-seats a moving body at its admitted placement with the
//! velocity it had and fixes a resting one there; the shown pose starts
//! where it was drawn, and that correction eases away over the ease time
//! while the hunk moves on as it moves. With the simulation off, a hunk
//! shows its last admitted placement and eases to the next.
//!
//! A shown pose is presentation (brief §14, invariant 15): nothing in the
//! log, the view or a rule reads it, and neither `cosmograph` nor
//! `isometer-space` depends on this crate. A command names a hunk's id and
//! revision, so a pick made against a shown pose can only be refused as
//! stale.

use super::hunks::{conj, f32_quat, mul};
use super::{TactileError, TactileWorld};
use conatus::{BodyKind, MassProperties};
use isometer_core::VolumeRef;
use isometer_core::hunk::{Hunk, HunkContent, HunkId, MOTION_SCALE, Placement, Rest};
use std::collections::{BTreeMap, BTreeSet};

/// A peer's own settings for what it draws (brief §16; case 1317). They
/// are the peer's, never the world's, and reach no other peer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerSettings {
    /// Runs the local simulation between admissions. Ruled (case 1317).
    pub simulate: bool,
    /// Milliseconds the shown pose eases to an admitted placement over.
    /// Provisional: judge by eye on a collapsing wall.
    pub ease_ms: u32,
}

impl Default for PeerSettings {
    fn default() -> Self {
        Self {
            simulate: true,
            ease_ms: 200,
        }
    }
}

/// A pose as a peer draws it: the pivot in site cells, and the rotation
/// as a unit quaternion `(x, y, z, w)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownPose {
    pub at: [f32; 3],
    pub rotation: [f32; 4],
}

impl ShownPose {
    /// An admitted placement as drawn.
    pub fn of(placement: &Placement) -> Self {
        let s = MOTION_SCALE as f64;
        Self {
            at: placement.at.map(|c| (c as f64 / s) as f32),
            rotation: f32_quat(placement.orientation.quat()),
        }
    }

    /// What carries `to` onto `self`: the offset, and the turn on the left.
    fn from(&self, to: &Self) -> Self {
        Self {
            at: [0, 1, 2].map(|k| self.at[k] - to.at[k]),
            rotation: mul(self.rotation, conj(to.rotation)),
        }
    }

    /// `self` with the share `w` of the correction `c` applied: the offset
    /// scaled, the turn by the normalized lerp from none along the shorter
    /// arc.
    fn corrected(&self, c: &Self, w: f32) -> Self {
        let sign = if c.rotation[3] < 0.0 { -1.0 } else { 1.0 };
        let none = [0.0, 0.0, 0.0, 1.0];
        let q = [0, 1, 2, 3].map(|k| none[k] + (sign * c.rotation[k] - none[k]) * w);
        let n = q.iter().map(|x| x * x).sum::<f32>().sqrt();
        let turn = if n > 0.0 { q.map(|x| x / n) } else { none };
        Self {
            at: [0, 1, 2].map(|k| self.at[k] + c.at[k] * w),
            rotation: mul(turn, self.rotation),
        }
    }
}

/// One hunk as the log holds it after an entry: the record, its content,
/// mass from its books, and for a hunk new since the last entry, the hunk
/// it split from.
pub struct Admitted<'a> {
    pub hunk: &'a Hunk,
    pub content: &'a HunkContent,
    pub mass: MassProperties,
    pub from: Option<HunkId>,
}

/// A hunk as a peer keeps it.
struct Kept {
    admitted: Placement,
    revision: u64,
    content: VolumeRef,
    rest: Rest,
    pose: ShownPose,
    /// What carried the admitted placement onto where the hunk was drawn
    /// when it was admitted, and the real seconds since: eased away over
    /// the ease time while the hunk moves on as it moves.
    ease: Option<(ShownPose, f32)>,
}

/// One site's hunks as a peer draws them.
pub struct Shown {
    settings: PeerSettings,
    /// The peer's own bodies; none with its simulation off.
    world: Option<TactileWorld>,
    /// Real seconds per scaled second ([`super::time_scale`]).
    scale: f32,
    /// Scaled seconds a physics step takes.
    step: f32,
    /// Scaled seconds owed to the simulation.
    owed: f32,
    /// The site's waiting pushes already applied.
    pushed: usize,
    hunks: BTreeMap<HunkId, Kept>,
}

impl Shown {
    /// A peer's view of one site: `world` holds the site's ground with its
    /// frame and gravity set and no hunk, `time_scale` is the world's real
    /// seconds per scaled second, and the simulation steps
    /// `steps_per_second` times a scaled second, as the host's foreground
    /// does. With the simulation off, `world` is dropped.
    pub fn new(
        settings: PeerSettings,
        world: TactileWorld,
        time_scale: f64,
        steps_per_second: u32,
    ) -> Self {
        Self {
            settings,
            world: settings.simulate.then_some(world),
            scale: time_scale as f32,
            step: 1.0 / steps_per_second.max(1) as f32,
            owed: 0.0,
            pushed: 0,
            hunks: BTreeMap::new(),
        }
    }

    /// Takes the site's hunks as the log holds them after an entry, and
    /// the pushes waiting there for the host's step, in order (impulses in
    /// cell-masses per scaled second). Each entry is taken in turn. A hunk
    /// new to this peer, a late joiner's every hunk among them, is shown at
    /// its admitted placement, a moving one from the velocity of the hunk
    /// it split from or else from rest; a hunk whose revision moved eases
    /// to its new placement; one no longer held goes. A push is applied
    /// once, in the entry it first waits in; an admission that empties the
    /// list starts it again.
    ///
    /// # Errors
    ///
    /// Conatus refuses a body, a pose or an impulse.
    pub fn admit(
        &mut self,
        admitted: &[Admitted<'_>],
        waiting: &[(HunkId, [f32; 3])],
    ) -> Result<(), TactileError> {
        let ease = self.settings.ease_ms > 0;
        for a in admitted {
            let h = a.hunk;
            let (from, fresh) = match self.hunks.get(&h.id) {
                None => (None, true),
                Some(k)
                    if k.revision == h.revision && k.content == h.content && k.rest == h.rest =>
                {
                    continue;
                },
                Some(k) => (Some(k.pose), false),
            };
            if let Some(world) = self.world.as_mut() {
                let kept = self.hunks.get(&h.id);
                // A body already moving here, from an earlier admission or a
                // push, carries on from the admitted placement.
                let running =
                    kept.is_some_and(|k| k.content == h.content) && world.shown(h.id).is_some();
                if h.rest == Rest::Moving && running {
                    world.seat(h)?;
                } else {
                    world.set_hunk(h, a.content, a.mass, if fresh { a.from } else { None })?;
                }
            }
            let target = ShownPose::of(&h.placement);
            self.hunks.insert(
                h.id,
                Kept {
                    admitted: h.placement,
                    revision: h.revision,
                    content: h.content,
                    rest: h.rest,
                    pose: from.unwrap_or(target),
                    ease: from.filter(|_| ease).map(|p| (p.from(&target), 0.0)),
                },
            );
        }
        let present: BTreeSet<HunkId> = admitted.iter().map(|a| a.hunk.id).collect();
        let gone: Vec<HunkId> = self
            .hunks
            .keys()
            .filter(|id| !present.contains(id))
            .copied()
            .collect();
        for id in gone {
            self.hunks.remove(&id);
            if let Some(world) = self.world.as_mut() {
                world.clear_hunk(id)?;
            }
        }
        if waiting.len() < self.pushed {
            self.pushed = 0;
        }
        if let Some(world) = self.world.as_mut() {
            for (id, impulse) in &waiting[self.pushed..] {
                if self.hunks.contains_key(id) {
                    world.push(*id, *impulse)?;
                }
            }
        }
        self.pushed = waiting.len();
        self.refresh();
        Ok(())
    }

    /// Advances `dt` real seconds: the simulation by whole steps of
    /// scaled time, each ease by `dt`.
    ///
    /// # Errors
    ///
    /// Conatus refuses a step.
    pub fn advance(&mut self, dt: f32) -> Result<(), TactileError> {
        if let Some(world) = self.world.as_mut() {
            self.owed += dt / self.scale;
            while self.owed >= self.step {
                world.step(self.step)?;
                self.owed -= self.step;
            }
        }
        let span = self.settings.ease_ms as f32 / 1000.0;
        for k in self.hunks.values_mut() {
            if let Some((_, t)) = k.ease.as_mut() {
                *t += dt;
                if *t >= span {
                    k.ease = None;
                }
            }
        }
        self.refresh();
        Ok(())
    }

    /// The pose a hunk is drawn at.
    pub fn pose(&self, id: HunkId) -> Option<ShownPose> {
        self.hunks.get(&id).map(|k| k.pose)
    }

    /// The placement the log last admitted for a hunk, with its revision.
    pub fn admitted(&self, id: HunkId) -> Option<(Placement, u64)> {
        self.hunks.get(&id).map(|k| (k.admitted, k.revision))
    }

    /// The hunks shown, in id order.
    pub fn ids(&self) -> impl Iterator<Item = HunkId> + '_ {
        self.hunks.keys().copied()
    }

    /// Whether any shown pose is still easing.
    pub fn easing(&self) -> bool {
        self.hunks.values().any(|k| k.ease.is_some())
    }

    /// Each shown pose from its target: the hunk's own body while it moves
    /// here (admitted moving, or woken by a push), else its admitted
    /// placement; with what remains of the last admission's correction.
    fn refresh(&mut self) {
        let span = self.settings.ease_ms as f32 / 1000.0;
        for (id, k) in &mut self.hunks {
            let body = self.world.as_ref().and_then(|w| w.shown(*id));
            let target = body.unwrap_or_else(|| ShownPose::of(&k.admitted));
            k.pose = match k.ease {
                Some((c, t)) if span > 0.0 => {
                    let x = (t / span).clamp(0.0, 1.0);
                    target.corrected(&c, 1.0 - x * x * (3.0 - 2.0 * x))
                },
                _ => target,
            };
        }
    }
}

impl TactileWorld {
    /// A dynamic hunk body's pose in site cells.
    fn shown(&self, id: HunkId) -> Option<ShownPose> {
        let state = self.world.state(self.hunks.get(&id)?.body)?;
        (state.kind == BodyKind::Dynamic).then(|| ShownPose {
            at: [0, 1, 2].map(|k| state.transform.translation[k] + self.frame[k] as f32),
            rotation: state.transform.rotation,
        })
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
