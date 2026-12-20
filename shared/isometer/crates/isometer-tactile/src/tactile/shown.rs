use super::hunks::{conj, f32_quat, mul};
use super::{TactileError, TactileWorld};
use conatus::{BodyKind, MassProperties};
use isometer_core::VolumeRef;
use isometer_core::hunk::{Hunk, HunkContent, HunkId, MOTION_SCALE, Placement, Rest};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerSettings {
    pub simulate: bool,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownPose {
    pub at: [f32; 3],
    pub rotation: [f32; 4],
}

impl ShownPose {
    pub fn of(placement: &Placement) -> Self {
        let s = MOTION_SCALE as f64;
        Self {
            at: placement.at.map(|c| (c as f64 / s) as f32),
            rotation: f32_quat(placement.orientation.quat()),
        }
    }

    fn from(&self, to: &Self) -> Self {
        Self {
            at: [0, 1, 2].map(|k| self.at[k] - to.at[k]),
            rotation: mul(self.rotation, conj(to.rotation)),
        }
    }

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

pub struct Admitted<'a> {
    pub hunk: &'a Hunk,
    pub content: &'a HunkContent,
    pub mass: MassProperties,
    pub from: Option<HunkId>,
}

struct Kept {
    admitted: Placement,
    revision: u64,
    content: VolumeRef,
    rest: Rest,
    pose: ShownPose,
    ease: Option<(ShownPose, f32)>,
}

pub struct Shown {
    settings: PeerSettings,
    world: Option<TactileWorld>,
    scale: f32,
    step: f32,
    owed: f32,
    pushed: usize,
    hunks: BTreeMap<HunkId, Kept>,
}

impl Shown {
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

    pub fn pose(&self, id: HunkId) -> Option<ShownPose> {
        self.hunks.get(&id).map(|k| k.pose)
    }

    pub fn admitted(&self, id: HunkId) -> Option<(Placement, u64)> {
        self.hunks.get(&id).map(|k| (k.admitted, k.revision))
    }

    pub fn ids(&self) -> impl Iterator<Item = HunkId> + '_ {
        self.hunks.keys().copied()
    }

    pub fn easing(&self) -> bool {
        self.hunks.values().any(|k| k.ease.is_some())
    }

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
