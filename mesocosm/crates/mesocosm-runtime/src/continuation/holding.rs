use super::*;
use crate::Refusal;
use cosmograph::{Command, Session, directing::{WORLD, interim::Happening, readings},
    schema::Id, simulation::Simulation, spread::{self, Identity}};
use std::collections::BTreeSet;

pub(crate) fn bodiless(session: &Session, participant: Id) -> bool {
    let sim = &session.sim;
    !sim.holds(participant).is_empty() && sim.played(participant).len() <= 1
        && !sim.plays(participant).is_some_and(|id| sim.state().population.get(id).is_some_and(|e| e.alive))
}

pub(super) fn reading(sim: &Simulation, participant: Id) -> (Vec<HeldLine>, Vec<String>) {
    let held = sim.holds(participant);
    let state = sim.state();
    let lines = held.iter().filter_map(|key| {
        if sim.is_surface(key) { return readings::held(sim, key).map(HeldLine::Surface); }
        state.lineages.get(key).filter(|line| line.kingdom == WORLD).map(|_| HeldLine::World {
            lineage: key.clone(), shift: state.turn,
            bound: sim.genesis().rules.climate.as_ref().and_then(|climate| climate.turn) })
    }).collect();
    let holdable = readings::holdable(sim).into_iter().filter(|key| !held.contains(key)).collect();
    (lines, holdable)
}

pub(super) fn command(participant: Id, answer: &LoopAnswer) -> Option<Command> {
    Some(match answer {
        LoopAnswer::Hold { lineage } => Command::Hold { participant, lineage: lineage.clone() },
        LoopAnswer::Unhold { lineage } => Command::Unhold { participant, lineage: lineage.clone() },
        LoopAnswer::Steer { lineage, on, off } => Command::Steer { participant, lineage: lineage.clone(),
            on: on.clone(), off: off.clone() },
        LoopAnswer::Turn { lineage, shift } => Command::Turn { participant, lineage: lineage.clone(), shift: *shift },
        _ => return None,
    })
}

pub(super) fn is_handle(answer: &LoopAnswer) -> bool {
    matches!(answer, LoopAnswer::Hold { .. } | LoopAnswer::Unhold { .. }
        | LoopAnswer::Steer { .. } | LoopAnswer::Turn { .. })
}

pub(super) fn apply(session: &mut Session, participant: Id, answer: &LoopAnswer) -> Result<(), Refusal> {
    let command = command(participant, answer).ok_or(Refusal::Unasked)?;
    session.command(command).map(drop).map_err(Refusal::Sim)
}

pub(super) fn happenings(before: &Simulation, after: &Simulation, held: &[String]) -> Vec<Happening> {
    let ended = |sim: &Simulation, key: &str| readings::held(sim, key).is_some_and(|line| line.ended);
    let surfaces: BTreeSet<&String> = held.iter().filter(|key| after.is_surface(key)).collect();
    let mut out: Vec<Happening> = spread::happened(&after.genesis().rules, before.state(), after.state()).into_iter()
        .filter(|event| surfaces.contains(&identity(event).key()))
        .map(Happening::Surfaced).collect();
    for lineage in &surfaces {
        if ended(after, lineage) && !ended(before, lineage) {
            out.push(Happening::LineageEnded { lineage: (*lineage).clone() });
        }
    }
    let world = held.iter().any(|key| after.state().lineages.get(key).is_some_and(|line| line.kingdom == WORLD));
    if world { out.extend(readings::raised(before, after).into_iter().map(Happening::Raised)); }
    out
}

fn identity(event: &spread::Surfaced) -> &Identity {
    match event {
        spread::Surfaced::Reached { identity, .. } | spread::Surfaced::Left { identity, .. }
            | spread::Surfaced::Brimmed { identity, .. } | spread::Surfaced::HostDied { identity, .. }
            | spread::Surfaced::Met { identity, .. } => identity,
    }
}
