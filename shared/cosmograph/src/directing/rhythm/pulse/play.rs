use super::*;

pub(super) fn resolve(
    sim: &mut Simulation,
    score: &Score,
    pulse: &Pulse,
    players: &BTreeMap<Id, Performance>,
    report: &mut Report,
) -> Result<()> {
    let mut motions = BTreeMap::new();
    let mut acts = Vec::new();
    for (&seat, line) in &score.seats {
        let id = line.actor;
        let beat = &report.beats[&id];
        let input = pulse.inputs.get(&seat);
        let abilities: BTreeMap<_, _> = readings::abilities(sim, id)
            .into_iter()
            .map(|a| (a.function, a.cells))
            .collect();
        let sounds = report.sounds.entry(id).or_default();
        let order: Vec<&Key> = players[&seat]
            .enabled()
            .iter()
            .filter(|k| abilities.contains_key(*k))
            .collect();
        let upkeep = charges(
            sim,
            id,
            "upkeep",
            order.iter().map(|&key| (key, &score.voices[key].upkeep)),
        )?;
        for (key, upkeep) in upkeep {
            let result = if upkeep != Outcome::Accepted {
                Some(ResultOfPlay::Unpaid)
            } else if !beat.due.contains(key) {
                None
            } else {
                match beat.timing {
                    Timing::Silent => Some(ResultOfPlay::Silent),
                    Timing::Miss => Some(ResultOfPlay::Missed),
                    Timing::Hit => None,
                }
            };
            sounds.insert(
                key.clone(),
                Sound {
                    upkeep,
                    effort: None,
                    result,
                },
            );
        }
        let due = order
            .into_iter()
            .filter(|k| sounds[*k].result.is_none() && beat.due.contains(*k));
        let effort = charges(
            sim,
            id,
            "effort",
            due.map(|key| (key, &score.voices[key].effort)),
        )?;
        for (key, attempted) in effort {
            let sound = sounds.get_mut(key).unwrap();
            let voice = &score.voices[key];
            let paid = attempted == Outcome::Accepted;
            sound.effort = Some(attempted);
            if !paid {
                sound.result = Some(ResultOfPlay::Unpaid);
                continue;
            }
            match &voice.play {
                Play::Move { cells } => {
                    let direction = input.and_then(|tap| tap.direction);
                    if sim.genesis().rules.directing.as_ref().is_some_and(|d|d.movement.is_some()) {
                        report.movement.insert(id, sim.movement_beat(id,direction,report.headings.get(&id).copied())?);
                    }
                    if let Some(direction) = direction {
                        motions.insert(
                            id,
                            motion::Move {
                                function: key.as_str(),
                                direction,
                                distance: *cells,
                                strength: u64::from(abilities[key]),
                            },
                        );
                    } else {
                        sound.result = Some(ResultOfPlay::Blocked("no direction".into()));
                    }
                },
                Play::Contact {
                    process,
                    reach,
                    counters,
                } => {
                    if let Some(&target) = input.and_then(|i| i.targets.get(key)) {
                        acts.push(Act {
                            actor: id,
                            function: key,
                            process,
                            contact: Some((target, *reach, counters)),
                        });
                    } else {
                        sound.result = Some(ResultOfPlay::Blocked("no target".into()));
                    }
                },
                Play::Act { process } => acts.push(Act {
                    actor: id,
                    function: key,
                    process,
                    contact: None,
                }),
            }
        }
    }
    motion::apply(sim, motions, report)?;
    for (&id, beat) in &report.movement {
        if let crate::directing::movement::To::Cell(direction) = beat.chosen
            && report.sounds[&id].values().any(|s| matches!(s.result,Some(ResultOfPlay::Moved{..}))) {
            report.headings.insert(id,direction);
        }
    }
    let mut ready = Vec::new();
    for act in acts {
        if let Some((target, reach, _)) = act.contact {
            let beat = &report.beats[&act.actor];
            if !reachable(sim, beat, target, reach)? {
                act.finish(report, ResultOfPlay::OutOfReach);
                continue;
            }
            let process = &sim.genesis().rules.processes[act.process];
            if !sim.target_matches(act.actor, Some(target), process) {
                act.finish(report, ResultOfPlay::Blocked("ineligible target".into()));
                continue;
            }
        }
        ready.push(act);
    }
    let mut effects = Vec::new();
    for act in &ready {
        let countered = act.contact.is_some_and(|(target, _, _)| {
            ready.iter().any(|other| {
                other.actor == target
                    && other.contact.is_some_and(|(victim, _, counters)| {
                        victim == act.actor && counters.contains(act.function)
                    })
            })
        });
        if countered {
            act.finish(report, ResultOfPlay::Countered);
        } else {
            effects.push(act);
        }
    }
    effects.sort_by_key(|a| {
        (
            sim.genesis().rules.processes[a.process].priority,
            a.actor,
            a.function,
        )
    });
    for act in effects {
        let outcome = sim
            .execute(act.actor, act.contact.map(|c| c.0), act.process, None)
            .outcome;
        act.finish(report, ResultOfPlay::Applied(outcome));
    }
    Ok(())
}

fn charges<'a>(
    sim: &mut Simulation,
    actor: Id,
    phase: &str,
    requests: impl Iterator<Item = (&'a Key, &'a Key)>,
) -> Result<BTreeMap<&'a Key, Outcome>> {
    let prices: Vec<_> = requests.collect();
    let mut eligible = BTreeSet::new();
    if prices.len() > 1 {
        for &(voice, price) in &prices {
            if sim
                .demands(actor, None, price, 1, sim.state().next_action)
                .is_some()
            {
                eligible.insert(voice);
            }
        }
    }
    let mut outcomes = BTreeMap::new();
    for (voice, price) in prices {
        let paid = sim.execute(actor, None, price, None);
        if !paid.accepted() && eligible.contains(voice) {
            return Err(format!(
                "competing {phase} reserves for actor {actor}: {eligible:?}; silence a voice before retrying"
            ));
        }
        outcomes.insert(voice, paid.outcome);
    }
    Ok(outcomes)
}

struct Act<'a> {
    actor: Id,
    function: &'a Key,
    process: &'a Key,
    contact: Option<(Id, u64, &'a BTreeSet<Key>)>,
}

impl Act<'_> {
    fn finish(&self, report: &mut Report, result: ResultOfPlay) {
        report
            .sounds
            .get_mut(&self.actor)
            .unwrap()
            .get_mut(self.function)
            .unwrap()
            .result = Some(result);
    }
}

fn reachable(sim: &Simulation, beat: &Beat, target: Id, reach: u64) -> Result<bool> {
    if target == beat.actor || beat.after_movement(sim, target)?.is_none() {
        return Ok(false);
    }
    let site = sim.state().spatial_poses[&target].site;
    let Some(a) = sim.current_placed_boxes(beat.actor, site) else {
        return Ok(false);
    };
    let Some(b) = sim.current_placed_boxes(target, site) else {
        return Ok(false);
    };
    Ok(crate::spatial::foraging::gap(&a, &b) < reach)
}
