use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use cosmograph_host::drive::{Pace, Pacer, STEPS_PER_MINUTE, Speed, Walk};

use super::Host;
use crate::section::{SiteScene, Walk as Trail};

pub(super) struct Foreground {
    pacer: Pacer,
    walks: Option<Arc<[Walk]>>,
    base: u64,
    authorised: u64,
    drawn: Option<(Rc<SiteScene>, u64, u32, Rc<SiteScene>)>,
}

impl Foreground {
    pub(super) fn new(speed: Speed, base: u64) -> Self {
        Self { pacer: Pacer::new(Pace::Round { speed }), walks: None, base, authorised: 0, drawn: None }
    }

    fn step(&self, tick: u64) -> u32 {
        if tick < self.base + self.authorised {
            STEPS_PER_MINUTE
        } else {
            self.pacer.minute_step(STEPS_PER_MINUTE)
        }
    }
}

pub(super) fn at_step(scene: &SiteScene, walks: &[Walk], step: u32) -> Option<SiteScene> {
    let mut out = scene.clone();
    let mut moved = false;
    let step_seconds = step as f32 / STEPS_PER_MINUTE as f32;
    for walk in walks {
        let progress = walk.at(step);
        let edge = progress.edge;
        let fraction = progress.fraction;
        let route = walk.route();
        let Some(body) = out.bodies.iter_mut().find(|b| b.id == walk.actor()) else { continue };
        if edge == 0 && fraction == 0 {
            continue;
        }
        let next_edge = (edge + 1).min(route.path.len().saturating_sub(1));
        let pose = &route.path[edge];
        let next_pose = &route.path[next_edge];
        if !out.window.holds(pose.at[0], pose.at[2])
            || !out.window.holds(next_pose.at[0], next_pose.at[2])
        {
            continue;
        }
        body.at = out.window.to_ground(pose.at);
        body.physical = Some(pose.clone());
        let mut trails: Vec<Trail> = (0..edge)
            .map(|i| Trail {
                poses: [route.path[i].clone(), route.path[i + 1].clone()],
                stride: route.strides.get(i).cloned().flatten(),
                fraction_milli: None,
                step_seconds: Some(step_seconds),
            })
            .collect();
        if edge < next_edge && fraction > 0 {
            trails.push(Trail {
                poses: [pose.clone(), next_pose.clone()],
                stride: route.strides.get(edge).cloned().flatten(),
                fraction_milli: Some(fraction),
                step_seconds: Some(step_seconds),
            });
        }
        body.walks = trails;
        moved = true;
    }
    moved.then_some(out)
}

impl Host {
    pub(super) fn found_foreground(&mut self) {
        let (walks, tick) = {
            let sim = self.runtime.sim();
            let rules = &sim.genesis().rules;
            (rules.foreground_walks && rules.speed.is_some(), sim.state().tick)
        };
        if walks {
            self.runtime.attach_foreground();
            self.foreground = Some(Foreground::new(self.config.round_speed, tick));
        }
    }

    pub(super) fn pace_foreground(&mut self, elapsed_us: u64) -> u64 {
        let held = self.runtime.checkpoint().is_some() || self.runtime.review().is_some();
        let Some(fg) = self.foreground.as_mut().filter(|_| !held) else {
            return self.runtime.advance(0);
        };
        let ticks = fg.pacer.advance(elapsed_us).ticks;
        fg.authorised += ticks;
        let clock_step_us = 1_000_000 / u64::from(self.config.ticks_per_second.max(1));
        self.runtime.advance(ticks * clock_step_us)
    }

    pub(super) fn foreground_scene(&mut self) -> Option<Rc<SiteScene>> {
        let source = self.scene.clone()?;
        let fg = self.foreground.as_mut()?;
        let tick = self.runtime.tick();
        static PROFILE: OnceLock<bool> = OnceLock::new();
        let profile = *PROFILE.get_or_init(|| std::env::var_os("MESOCOSM_PROFILE_ACTIVE").is_some_and(|v| v == "1"));
        let begun = profile.then(Instant::now);
        let Some(walks) = self.runtime.poll_foreground_walks().ok().flatten() else {
            fg.walks = None;
            fg.drawn = None;
            return None;
        };
        if !fg.walks.as_ref().is_some_and(|prior| Arc::ptr_eq(prior, &walks)) {
            fg.drawn = None;
            fg.walks = Some(Arc::clone(&walks));
            if let Some(begun) = begun {
                eprintln!("[mesocosm-view] foreground walks={} in {}us", walks.len(), begun.elapsed().as_micros());
            }
        }
        let step = fg.step(tick);
        if let Some((from, at, was, scene)) = &fg.drawn
            && Rc::ptr_eq(from, &source) && *at == tick && *was == step
        {
            return Some(scene.clone());
        }
        let scene = Rc::new(at_step(&source, &walks, step)?);
        if profile {
            let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            eprintln!("[mesocosm-view] foreground drawn tick={tick} step={step} at {ms}ms");
        }
        fg.drawn = Some((source, tick, step, scene.clone()));
        Some(scene)
    }

    pub(super) fn foreground_became_ready(&mut self) -> bool {
        self.scene.is_some() && self.foreground.as_ref().is_some_and(|fg| fg.walks.is_none())
            && self.runtime.poll_foreground_walks().is_ok_and(|walks| walks.is_some())
    }

    pub(super) fn drawn_scene(&self) -> Option<&Rc<SiteScene>> {
        let source = self.scene.as_ref()?;
        match self.foreground.as_ref().and_then(|fg| fg.drawn.as_ref()) {
            Some((from, _, _, scene)) if Rc::ptr_eq(from, source) => Some(scene),
            _ => Some(source),
        }
    }

    #[cfg(test)]
    pub(super) fn drawn_handbacks(&self) -> Option<Vec<cosmograph::spatial::Handback>> {
        let sim = self.runtime.sim();
        let walks = self.foreground.as_ref()?.walks.as_deref()?;
        Some(walks.iter().filter_map(|w| w.handback(&sim, STEPS_PER_MINUTE).unwrap()).collect())
    }

    pub fn foreground_step(&self) -> Option<u32> {
        let tick = self.runtime.sim().state().tick;
        self.foreground.as_ref().map(|fg| fg.step(tick))
    }
}
