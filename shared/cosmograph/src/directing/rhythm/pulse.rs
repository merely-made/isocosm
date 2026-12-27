use super::performance::Cursor;
use super::*;
use crate::{
    Command, Session,
    rules::{Amount, Binding, Effect, Process},
    simulation::Outcome,
};

mod motion;
mod play;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Open(Score),
    Pulse(Pulse),
    Tempo(Tempo),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Score {
    pub tempo: Tempo,
    pub origin_us: u64,
    pub voices: BTreeMap<Key, Voice>,
    pub seats: BTreeMap<Id, Line>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub actor: Id,
    pub phrase: Phrase,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    pub upkeep: Key,
    pub effort: Key,
    pub play: Play,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Play {
    Move {
        cells: u32,
    },
    Contact {
        process: Key,
        reach: u64,
        counters: BTreeSet<Key>,
    },
    Act {
        process: Key,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pulse {
    pub number: u64,
    pub inputs: BTreeMap<Id, Input>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub input_us: Option<u64>,
    pub latency_us: i64,
    pub toggles: BTreeMap<Key, bool>,
    pub direction: Option<[i8; 3]>,
    pub targets: BTreeMap<Key, Id>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResultOfPlay {
    Unpaid,
    Missed,
    Silent,
    Blocked(String),
    Moved { cells: u32, at: [i64; 3] },
    OutOfReach,
    Countered,
    Applied(Outcome),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sound {
    pub upkeep: Outcome,
    pub effort: Option<Outcome>,
    pub result: Option<ResultOfPlay>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    opening: usize,
    cursors: BTreeMap<Id, Cursor>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub movement: BTreeMap<Id, crate::directing::movement::Demonstration>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    headings: BTreeMap<Id,[i8;3]>,
    pub beats: BTreeMap<Id, Beat>,
    pub sounds: BTreeMap<Id, BTreeMap<Key, Sound>>,
}

impl Score {
    fn check(&self, sim: &Simulation) -> Result<()> {
        let rules = &sim.genesis().rules;
        let process = |key: &str| {
            rules
                .processes
                .get(key)
                .filter(|p| p.period.is_none() && p.causation != crate::rules::Causation::Agentless)
                .ok_or_else(|| format!("rhythm needs an unscheduled personal process: {key}"))
        };
        for (key, voice) in &self.voices {
            if !rules.functions.contains_key(key) {
                return Err(format!("unknown body function {key}"));
            }
            for charge in [&voice.upkeep, &voice.effort] {
                if !debit(process(charge)?) {
                    return Err(format!("trait needs a positive personal debit: {charge}"));
                }
            }
            match &voice.play {
                Play::Move { cells } if *cells == 0 => return Err("motion needs a distance".into()),
                Play::Act { process: id } if process(id)?.target.is_some() => {
                    return Err("an untargeted voice cannot name a contact".into());
                },
                Play::Contact {
                    process: id,
                    reach,
                    counters,
                } => {
                    if *reach == 0
                        || !process(id)?
                            .target
                            .as_ref()
                            .is_some_and(|target| target.same_place && target.alive == Some(true))
                        || counters.iter().any(|other| {
                            !matches!(
                                self.voices.get(other).map(|v| &v.play),
                                Some(Play::Contact { .. })
                            )
                        })
                    {
                        return Err(
                            "contact needs a living local target, reach and known opposing voices"
                                .into(),
                        );
                    }
                },
                _ => {},
            }
        }
        let mut actors = BTreeSet::new();
        let mut grid = None;
        if self.seats.is_empty() {
            return Err("a score needs a performer".into());
        }
        for (&participant, line) in &self.seats {
            sim.observer(participant, Some(line.actor))?;
            let pulses = line.phrase.meter.pulses_per_measure;
            if !actors.insert(line.actor) || *grid.get_or_insert(pulses) != pulses {
                return Err("one played body per seat on the shared pulse grid".into());
            }
            let keys = line.phrase.check()?;
            let mut moves = 0;
            for key in keys.keys() {
                let v = self
                    .voices
                    .get(*key)
                    .ok_or("phrase includes an unpriced voice")?;
                moves += usize::from(matches!(v.play, Play::Move { .. }));
            }
            if moves > 1 {
                return Err("one body cannot claim competing directions on one pulse".into());
            }
        }
        Ok(())
    }
}

fn debit(p: &Process) -> bool {
    p.target.is_none()
        && p.risk.is_none()
        && !p.effects.is_empty()
        && p.commitments.is_empty()
        && p.effects.iter().all(|e| {
            matches!(
                e,
                Effect::Transfer {
                    from: Binding::Actor,
                    to: Binding::Place,
                    amount: Amount::Fixed(1..),
                    ..
                } | Effect::Spend {
                    to: Binding::Place,
                    amount: Amount::Fixed(1..),
                    ..
                }
            )
        })
}

impl Session {
    pub fn performance(&self) -> Result<Option<Report>> {
        self.entries
            .iter()
            .rev()
            .find(|entry| matches!(entry.command, Command::Rhythm(_)))
            .map(|entry| serde_json::from_str(&entry.outcome).map_err(|e| e.to_string()))
            .transpose()
    }

    pub fn perform(&mut self, action: Action) -> Result<Report> {
        let out = self.command(Command::Rhythm(action))?;
        serde_json::from_str(&out).map_err(|e| e.to_string())
    }
}

pub(crate) fn record(session: &mut Session, action: &Action) -> Result<String> {
    let last = session.performance()?;
    let mut report = match (action, last) {
        (Action::Open(score), None) => {
            score.check(&session.sim)?;
            let mut cursors = BTreeMap::new();
            for (&seat, line) in &score.seats {
                let player = Performance::begin(
                    &session.sim,
                    seat,
                    line.actor,
                    line.phrase.clone(),
                    score.tempo,
                    score.origin_us,
                )?;
                cursors.insert(seat, player.cursor);
            }
            Report {
                opening: session.entries.len(),
                cursors,
                beats: BTreeMap::new(),
                headings: BTreeMap::new(),
                movement: BTreeMap::new(),
                sounds: BTreeMap::new(),
            }
        },
        (Action::Open(_), Some(_)) => return Err("rhythm already started".into()),
        (_, None) => return Err("no rhythm has been started".into()),
        (_, Some(report)) => report,
    };
    if let Action::Open(_) = action {
        return serde_json::to_string(&report).map_err(|e| e.to_string());
    }
    let Some(Command::Rhythm(Action::Open(score))) =
        session.entries.get(report.opening).map(|e| &e.command)
    else {
        return Err("rhythm lost its source score".into());
    };
    let mut players = BTreeMap::new();
    for (&seat, line) in &score.seats {
        let cursor = report
            .cursors
            .remove(&seat)
            .ok_or("missing performer's pulse")?;
        players.insert(seat, Performance::resume(&line.phrase, cursor));
    }
    let sim = &mut session.sim;
    report.movement.clear();
    report.beats.clear();
    report.sounds.clear();
    match action {
        Action::Pulse(p) => {
            if p.inputs.keys().any(|key| !players.contains_key(key)) {
                return Err("input from an unseated player".into());
            }
            for (&seat, player) in &mut players {
                let tap = p.inputs.get(&seat).cloned().unwrap_or_default();
                if tap.direction.is_some_and(|delta| {
                    delta
                        .iter()
                        .map(|x| u32::from(x.unsigned_abs()))
                        .sum::<u32>()
                        != 1
                }) {
                    return Err("motion requires a unit direction".into());
                }
                let beat = player.admit(sim, seat, p.number, &tap)?;
                report.beats.insert(beat.actor, beat);
            }
        },
        Action::Tempo(tempo) => {
            for (&seat, player) in &mut players {
                sim.observer(seat, Some(score.seats[&seat].actor))?;
                player.next_measure(*tempo)?;
            }
        },
        Action::Open(_) => unreachable!(),
    }
    let outer = sim.begin();
    let result = (|| {
        if let Action::Pulse(p) = action {
            play::resolve(sim, score, p, &players, &mut report)?;
        }
        report.cursors = players.into_iter().map(|(id, p)| (id, p.cursor)).collect();
        serde_json::to_string(&report).map_err(|e| e.to_string())
    })();
    sim.finish(outer, result.is_ok());
    if result.is_ok() {
        sim.refresh_attention();
        sim.protect_attention();
    }
    result
}
