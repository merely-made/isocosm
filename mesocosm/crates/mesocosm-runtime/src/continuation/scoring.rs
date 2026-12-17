// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::{physical, Game};
use cosmograph::{Session, Result, lineage::{Review, boundary::{self, Candidate, Score}},
    directing::{interim::Ending, readings::Mode}};

/// Scores a copy of the round's own session. The round computed it and the
/// saved numbers grant nothing, so its history is not replayed first.
pub(crate) fn score(session: &Session, game: &Game, lineage: &str,
    candidate: &Candidate, ticks: u64) -> Result<Score> {
    let _span = crate::profile::Span::new("forecast.total");
    let mut driver = physical(game);
    // A forecast is an ephemeral trial, never an offered/admitted world.
    // Keep its actual physical source while withdrawing the live branch's seal.
    driver.ecology=None;
    driver.version=driver.current_version();
    boundary::score_held(session, lineage, candidate, ticks, &mut |copy, ticks| {
        let _span = crate::profile::Span::new("forecast.advance");
        driver.refresh(copy)?;
        // Scoring reads the resulting trial state, not its transient matter moves.
        for _ in 0..ticks { let _flows = driver.advance_clock(copy)?; }
        Ok(())
    })
}

/// The par the played lineage must beat over `span`, grown through the
/// product's physical clock as a forecast is (lineage-rounds D8).
pub(crate) fn par(session: &Session, game: &Game, lineage: &str, span: u64) -> Result<u128> {
    let mut driver = physical(game);
    driver.ecology=None;
    driver.version=driver.current_version();
    boundary::par_held(session, lineage, span, &mut |copy, ticks| {
        driver.refresh(copy)?;
        for _ in 0..ticks { let _flows = driver.advance_clock(copy)?; }
        Ok(())
    })
}

/// The tick a survival review's draft counts meals from (case 1200); a
/// creative one lifts the draft.
pub(crate) fn draft(mode: Mode, ending: Ending, from: u64, epoch: u64) -> Option<u64> {
    (mode == Mode::Survival).then(|| ending.began(from, epoch.max(1)))
}

pub(crate) fn review(session: &Session, game: &Game, participant: u64,
    ticks: u64, draft: Option<u64>) -> Result<Review> {
    let played = session.sim.plays(participant).ok_or("review has no played member")?;
    let lineage = &session.sim.state().population.get(played)
        .ok_or("review member absent")?.lineage;
    Review::of_draft_using(session, lineage, ticks, draft,
        &mut |session, lineage, candidate, ticks| score(session, game, lineage, candidate, ticks))
}
