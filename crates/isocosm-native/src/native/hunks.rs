// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The table's hunks (destructible volumes brief §9, §11.7). The table's
//! clock stands between the spans a table agrees to and the rounds of an
//! encounter, so an admitted input that leaves a hunk moving settles it at
//! once, within the world's step budget, and a clock advance steps its
//! hunks at every tick. The sites any seat views are stepped in the host's
//! tactile world and handed back; every other site takes the integer
//! settle. Both are logged commands of the native suffix, so a replica
//! replays the placements and steps nothing.

use cosmograph::{
    Session,
    schema::{Id, Tick},
};

/// Every seat's participant: the views whose sites are stepped.
fn viewers(session: &Session) -> Vec<Id> {
    session
        .sim
        .state()
        .population
        .groups
        .iter()
        .filter(|(_, group)| cosmograph::directing::is_participant(&group.entity))
        .map(|(id, _)| *id)
        .collect()
}

/// Settles the hunks an admitted input left moving, as an act's resolution
/// in held turns does. A hunk the budget leaves moving stays `Moving` for
/// the next input or tick.
///
/// # Errors
///
/// A site cannot be stepped, or the sim refuses the hand back; the session
/// is unchanged then.
pub fn settle(session: &mut Session) -> Result<(), String> {
    if session.sim.moving_sites()?.is_empty() {
        return Ok(());
    }
    let mut candidate = session.clone();
    cosmograph_host::drive::hunk_act(&mut candidate, &viewers(session))?;
    *session = candidate;
    Ok(())
}

/// Advances the table's clock `ticks`, with every tick boundary's hunks.
///
/// # Errors
///
/// The clock refuses the span, a site cannot be stepped, or the sim
/// refuses a hand back.
pub fn advance(session: &mut Session, ticks: Tick) -> Result<(), String> {
    cosmograph_host::drive::hunk_span(session, &viewers(session), ticks).map(|_| ())
}
