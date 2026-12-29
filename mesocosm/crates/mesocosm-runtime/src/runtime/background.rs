use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use cosmograph::Session;
use cosmograph_host::world::{NativeRevision, World};
use cosmograph_host::drive::{Ticker,TickMode};
type Job=Box<dyn FnOnce()+Send>;
pub(super) type Worker=Ticker<Job,()>;
use super::{Mesocosm, Runtime, Need, foreground::MinuteWalks};
use crate::{continuation::VerifiedQuestion, spatial::{Game, GeometryCache}};

type Out = Result<(String, Vec<cosmograph::flows::Flow>, Option<VerifiedQuestion>), String>;

pub(crate) struct Pending {
    native: NativeRevision, physical: u64, pub(super) staged: u64, minute: Option<Arc<MinuteWalks>>,
    cancel: Option<Arc<AtomicBool>>, done: Receiver<Done>,
}

impl Pending {
    pub(super) fn passing(&self) -> bool {
        self.cancel.as_ref().is_some_and(|flag| !flag.load(Ordering::Acquire))
    }

    pub(super) fn plans(&self, minute: &Arc<MinuteWalks>) -> bool {
        self.minute.as_ref().is_some_and(|held| Arc::ptr_eq(held, minute))
    }
}

struct Done { remaining: u64, session: Session, game: Game, geometry: GeometryCache, stop: Option<Need>, out: Out }

impl Mesocosm {
    pub(super) fn interrupt_span(&self) {
        if let Some(flag) = self.pending.as_ref().and_then(|p| p.cancel.as_ref()) {
            flag.store(true, Ordering::Release);
        }
    }

    pub(super) fn begin_round(&mut self, world: &World) -> Result<(), String> {
        if self.pending.is_some() { return Ok(()); }
        let settings = self.passage.settings.unwrap_or_default();
        let passing = self.fault.is_none() && self.passage.settings.is_some() && settings.enabled && !self.passage.held
            && self.lp.pace.round == 1 && settings.max_ticks > 1 && self.need(world).is_none();
        self.begin_stretch(world, passing.then_some(settings.max_ticks))
    }

    fn begin_stretch(&mut self, world: &World, limit: Option<u64>) -> Result<(), String> {
        let settings = self.passage.settings.unwrap_or_default();
        let cancel = limit.is_some().then(|| Arc::new(AtomicBool::new(false)));
        let signal = cancel.clone();
        self.spatial=self.local_game(world,Vec::new());
        let native = world.native_revision()?;
        let minute = self.foreground_minute(world)?;
        let worker_minute = minute.clone();
        let cut=minute.as_ref().map(|_|world.cut()).transpose()?;
        let snapshot = world.session_snapshot()?;
        let mut game = self.spatial.clone();
        let mut geometry = std::mem::take(&mut self.geometry);
        let participant = self.lp.participant;
        let (send, done) = mpsc::channel();
        // A discarded job owns its reply channel; a late result cannot
        // be confused with the next observation submitted to this worker.
        let worker=self.ticker.get_or_insert_with(||Ticker::new(TickMode::Worker,|job:Job|job()));
        worker.poll()?;
        worker.submit(Box::new(move || {
            let clock = Instant::now();
            let budget = Duration::from_millis(settings.stretch_ms);
            let mut remaining = 0;
            let mut session = snapshot.as_ref().clone();
            let first = worker_minute.as_deref().zip(cut);
            let started = session.sim.state().tick;
            let mut stop = None;
            let out = if let (Some(signal), Some(limit)) = (signal, limit) {
                crate::continuation::round::advance_span(&mut session, &mut game, &mut geometry, first,
                    |s, game, flows| {
                        stop = settings.stop.read(s, game, flows);
                        let elapsed = s.sim.state().tick - started;
                        if stop.is_some() || signal.load(Ordering::Acquire) || elapsed >= limit {
                            return true;
                        }
                        if clock.elapsed() >= budget {
                            remaining = limit - elapsed;
                            return true;
                        }
                        false
                    })
            } else {
                let result = crate::continuation::round::advance_local(
                    &mut session, &mut game, participant, &mut geometry, first);
                if let Ok((_, flows, _)) = &result {
                    stop = settings.stop.read(&session, &game, flows);
                }
                result
            }.map_err(|why| format!("{why:?}"));
            let _ = send.send(Done { remaining, session, game, geometry, stop, out });
        }))?;
        self.pending = Some(Pending { native, physical: self.physical_revision, staged: world.revision()?,
            minute, cancel, done });
        Ok(())
    }

    fn finish_computation(&mut self, world: &World, done: Done) -> Result<(), String> {
        let (_, flows, verified) = done.out?;
        world.product_current(|session| {
            *session = done.session;
            Ok(())
        })?;
        self.passage.stopped = done.stop.filter(|n| *n != Need::Question)
            .map(|n| (super::session(world).sim.state().tick, n));
        self.geometry = done.geometry;
        self.finish_round(world, done.game, flows, verified)
    }
}

impl Runtime {
    pub fn with_background(mut self) -> Self {
        self.driver.product_mut().background = true;
        self
    }

    pub(super) fn advance_pending(&mut self, elapsed_us: u64) -> Option<u64> {
        let pending = self.driver.product().pending.as_ref()?;
        if pending.cancel.is_none() {
            self.banked_us = self.banked_us.saturating_add(elapsed_us);
        }
        let result = match pending.done.try_recv() {
            Ok(done) => Ok(done),
            Err(TryRecvError::Empty) => return Some(0),
            Err(TryRecvError::Disconnected) => Err("the round's worker stopped".to_owned()),
        };
        if self.world().native_revision().is_ok_and(|r| r == pending.native) {
            self.refresh();
        }
        let pending = self.driver.product_mut().pending.take().expect("the completed round");
        let world = self.driver.world().share();
        let native = match world.native_revision() {
            Ok(native) => native,
            Err(why) => {
                self.driver.restore_fault(Some(why));
                return Some(0);
            },
        };
        if pending.cancel.as_ref().is_some_and(|flag| flag.load(Ordering::Acquire)) {
            if let Ok(done) = result { self.driver.product_mut().geometry = done.geometry; }
            self.banked_us = 0;
            return Some(0);
        }
        if native != pending.native || self.product().physical_revision != pending.physical {
            let fault = self.product().spatial.continuation.as_ref().and_then(|s| s.fault.clone());
            self.driver.product_mut().fault = fault.clone();
            self.driver.restore_fault(fault);
            let taken = self.driver.step(1);
            self.publish();
            return Some(if self.driver.product().pending.is_some() { 0 } else { taken });
        }
        let before = self.tick();
        let remaining = result.as_ref().map_or(0, |done| done.remaining);
        let product = self.driver.product_mut();
        let outcome = result.and_then(|done| product.finish_computation(&world, done));
        if let Err(why) = outcome {
            let _ = product.refused(&world, why.clone());
            self.driver.restore_fault(Some(why));
            self.publish();
            return Some(0);
        }
        self.publish();
        if remaining > 0 && self.driver.queued_len() == 0 && self.fault().is_none()
            && !self.play_speed_held() && self.needs_you().is_none()
            && let Err(why) = self.driver.product_mut().begin_stretch(&world, Some(remaining))
        {
            self.driver.restore_fault(Some(why));
        }
        Some(self.tick().saturating_sub(before).max(1))
    }
}

#[cfg(test)]
mod tests;
