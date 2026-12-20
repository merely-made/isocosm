use std::collections::VecDeque;

use crate::world::World;

pub mod clock;
pub use clock::{Advance, Clock};
pub mod round;
pub use round::{Due, Pace, Pacer, Speed, TickMode, Ticker};
pub mod stepper;
pub use stepper::{STEPS_PER_MINUTE, Step, Walk, foreground_minute, walk_handbacks, world_foreground_minute, world_foreground_walks};
#[cfg(test)]
mod stepper_tests;
pub mod hunks;
pub use hunks::{HUNK_STEPS_PER_SECOND, PeerEntry, hunk_act, hunk_handbacks, hunk_minute, hunk_span, hunk_steps, peer_entry, peer_view};
pub mod input;
pub use input::{Button, Context, DEFAULT_MAX_BACKLOG, InputRefusal, Named, Pick, Pointed, Press};

pub const DEFAULT_MAX_STEPS: u64 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pacing {
    Clock { ticks_per_second: u32 },
    Explicit,
}

pub trait Product {
    type Envelope: Clone;
    type Refusal: Clone;
    fn apply(&mut self, world: &World, envelope: &Self::Envelope) -> Result<String, Self::Refusal>;
    fn held(&self, world: &World) -> bool;
    fn answers(&self, world: &World, envelope: &Self::Envelope) -> bool;
    fn round(&mut self, world: &World) -> Result<(), String>;
    fn press(&self, world: &World, press: &Press, context: &Context) -> Option<Self::Envelope> {
        let _ = (world, press, context);
        None
    }
    fn point(&self, world: &World, pick: Pick, button: Button, context: &Context) -> Option<Self::Envelope> {
        let _ = (world, pick, button, context);
        None
    }
}

pub struct Driver<P: Product> {
    world: World,
    product: P,
    clock: Option<Clock>,
    queued: VecDeque<P::Envelope>,
    trace: Vec<(P::Envelope, Result<String, P::Refusal>)>,
    fault: Option<String>,
    max_steps: u64,
    max_backlog: usize,
}

impl<P: Product> Driver<P> {
    pub fn new(world: &World, product: P, pacing: Pacing) -> Self {
        let clock = match pacing {
            Pacing::Clock { ticks_per_second } => Some(Clock::new(ticks_per_second)),
            Pacing::Explicit => None,
        };
        Self { world: world.share(), product, clock, queued: VecDeque::new(), trace: Vec::new(), fault: None,
            max_steps: DEFAULT_MAX_STEPS, max_backlog: DEFAULT_MAX_BACKLOG }
    }

    pub fn with_max_steps(mut self, max_steps: u64) -> Self {
        self.set_max_steps(max_steps);
        self
    }
    pub fn set_max_steps(&mut self, max_steps: u64) {
        assert!(max_steps > 0, "at least one step per advance");
        self.max_steps = max_steps;
    }

    pub fn world(&self) -> &World { &self.world }
    pub fn product(&self) -> &P { &self.product }
    pub fn product_mut(&mut self) -> &mut P { &mut self.product }
    pub fn clock(&self) -> Option<&Clock> { self.clock.as_ref() }

    pub fn queue(&mut self, envelope: P::Envelope) { self.queued.push_back(envelope); }
    pub fn queued(&self) -> impl Iterator<Item = &P::Envelope> { self.queued.iter() }
    pub fn queued_len(&self) -> usize { self.queued.len() }
    pub fn restore_queue(&mut self, queued: impl IntoIterator<Item = P::Envelope>) {
        self.queued = queued.into_iter().collect();
    }

    pub fn trace(&self) -> &[(P::Envelope, Result<String, P::Refusal>)] { &self.trace }

    pub fn fault(&self) -> Option<&str> { self.fault.as_deref() }
    pub fn restore_fault(&mut self, fault: Option<String>) { self.fault = fault; }

    pub fn advance(&mut self, elapsed_us: u64) -> u64 {
        if self.held() {
            self.drain_answers();
            return 0;
        }
        let Some(clock) = &mut self.clock else { return 0 };
        let steps = clock.advance(elapsed_us, self.max_steps).steps;
        self.step(steps)
    }

    pub fn step(&mut self, steps: u64) -> u64 {
        let mut taken = 0;
        for _ in 0..steps {
            if !self.step_once() { break; }
            taken += 1;
        }
        taken
    }

    fn held(&self) -> bool { self.product.held(&self.world) }

    fn apply(&mut self, envelope: P::Envelope) {
        let outcome = self.product.apply(&self.world, &envelope);
        self.trace.push((envelope, outcome));
    }

    fn drain_answers(&mut self) {
        while let Some(front) = self.queued.front() {
            if !self.product.answers(&self.world, front) { return; }
            let envelope = self.queued.pop_front().expect("a front");
            self.apply(envelope);
        }
    }

    fn step_once(&mut self) -> bool {
        if self.fault.is_some() { return false; }
        if self.held() {
            self.drain_answers();
            if self.held() { return false; }
        }
        while let Some(envelope) = self.queued.pop_front() {
            self.apply(envelope);
            if self.held() { return true; }
        }
        match self.product.round(&self.world) {
            Ok(()) => true,
            Err(why) => { self.fault = Some(why); false },
        }
    }
}
