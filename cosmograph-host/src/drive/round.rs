use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};

use super::clock::Clock;

pub const STEPS_PER_SECOND: u32 = 60;
pub const MINUTE_US: u64 = 60_000_000;
const SECOND_US: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Speed {
    X1,
    X2,
    X4,
    X8,
}

impl Speed {
    pub const ALL: [Speed; 4] = [Speed::X1, Speed::X2, Speed::X4, Speed::X8];

    pub fn factor(self) -> u64 {
        match self {
            Speed::X1 => 1,
            Speed::X2 => 2,
            Speed::X4 => 4,
            Speed::X8 => 8,
        }
    }

    pub fn from_factor(factor: u64) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.factor() == factor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pace {
    Round { speed: Speed },
    Simming { ticks_per_second: u32 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Due {
    pub steps: u64,
    pub ticks: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pacer {
    pace: Pace,
    steps: Clock,
    dial: Option<Clock>,
    world_us: u128,
    ticks: u64,
}

impl Pacer {
    pub fn new(pace: Pace) -> Self {
        let mut pacer = Self { pace, steps: Clock::new(STEPS_PER_SECOND), dial: None, world_us: 0, ticks: 0 };
        pacer.set_pace(pace);
        pacer
    }

    pub fn pace(&self) -> Pace {
        self.pace
    }

    pub fn set_pace(&mut self, pace: Pace) {
        self.pace = pace;
        self.dial = match pace {
            Pace::Simming { ticks_per_second } => Some(Clock::new(ticks_per_second)),
            Pace::Round { .. } => None,
        };
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    pub fn step_world_us(&self) -> Option<(u64, u64)> {
        match self.pace {
            Pace::Round { speed } => Some((SECOND_US * speed.factor(), u64::from(STEPS_PER_SECOND))),
            Pace::Simming { .. } => None,
        }
    }

    pub fn minute_step(&self, steps_per_minute: u32) -> u32 {
        match self.pace {
            Pace::Round { .. } => (self.world_us * u128::from(steps_per_minute) / u128::from(MINUTE_US)) as u32,
            Pace::Simming { .. } => 0,
        }
    }

    pub fn advance(&mut self, elapsed_us: u64) -> Due {
        let due = match self.pace {
            Pace::Round { speed } => {
                let steps = self.steps.advance(elapsed_us, u64::MAX).steps;
                self.world_us += u128::from(elapsed_us) * u128::from(speed.factor());
                let ticks = (self.world_us / u128::from(MINUTE_US)) as u64;
                self.world_us -= u128::from(ticks) * u128::from(MINUTE_US);
                Due { steps, ticks }
            },
            Pace::Simming { .. } => {
                let dial = self.dial.as_mut().expect("simming keeps a dial");
                Due { steps: 0, ticks: dial.advance(elapsed_us, u64::MAX).steps }
            },
        };
        self.ticks += due.ticks;
        due
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TickMode {
    #[default]
    Worker,
    InStep,
}

type Run<J, O> = Box<dyn FnMut(J) -> O + Send>;

pub struct Ticker<J: Send + 'static, O: Send + 'static> {
    mode: TickMode,
    inline: Option<Run<J, O>>,
    jobs: Option<Sender<J>>,
    answers: Option<Receiver<O>>,
    worker: Option<JoinHandle<()>>,
    in_flight: usize,
    done: VecDeque<O>,
}

impl<J: Send + 'static, O: Send + 'static> Ticker<J, O> {
    pub fn new(mode: TickMode, mut run: impl FnMut(J) -> O + Send + 'static) -> Self {
        match mode {
            TickMode::InStep => Self { mode, inline: Some(Box::new(run)), jobs: None, answers: None,
                worker: None, in_flight: 0, done: VecDeque::new() },
            TickMode::Worker => {
                let (jobs, inbox) = channel::<J>();
                let (outbox, answers) = channel::<O>();
                let worker = std::thread::spawn(move || {
                    for job in inbox {
                        if outbox.send(run(job)).is_err() {
                            return;
                        }
                    }
                });
                Self { mode, inline: None, jobs: Some(jobs), answers: Some(answers), worker: Some(worker),
                    in_flight: 0, done: VecDeque::new() }
            },
        }
    }

    pub fn mode(&self) -> TickMode {
        self.mode
    }

    pub fn pending(&self) -> usize {
        self.in_flight + self.done.len()
    }

    pub fn submit(&mut self, job: J) -> Result<(), String> {
        match self.mode {
            TickMode::InStep => {
                let run = self.inline.as_mut().expect("an in-step ticker runs inline");
                self.done.push_back(run(job));
            },
            TickMode::Worker => {
                self.jobs.as_ref().expect("a worker ticker keeps its queue").send(job)
                    .map_err(|_| "the tick worker stopped".to_string())?;
                self.in_flight += 1;
            },
        }
        Ok(())
    }

    pub fn poll(&mut self) -> Result<Vec<O>, String> {
        if let Some(answers) = &self.answers {
            loop {
                match answers.try_recv() {
                    Ok(out) => {
                        self.in_flight -= 1;
                        self.done.push_back(out);
                    },
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) if self.in_flight > 0 => {
                        return Err("the tick worker stopped".into());
                    },
                    Err(TryRecvError::Disconnected) => break,
                }
            }
        }
        Ok(self.done.drain(..).collect())
    }

    pub fn drain(&mut self) -> Result<Vec<O>, String> {
        if let Some(answers) = &self.answers {
            while self.in_flight > 0 {
                let out = answers.recv().map_err(|_| "the tick worker stopped".to_string())?;
                self.in_flight -= 1;
                self.done.push_back(out);
            }
        }
        Ok(self.done.drain(..).collect())
    }
}

impl<J: Send + 'static, O: Send + 'static> Drop for Ticker<J, O> {
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
#[path = "round_tests.rs"]
mod tests;
