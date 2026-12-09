// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Edit rights on seat grants (destructible volumes brief §12.2; case
//! 1059). The GM grant carries every right. A player grant holds the
//! rights a GM granted it, and out of initiative the world's player hand
//! over what its characters own inside places they own. A table act is
//! admitted when one right covers it: its ops, its materials, its time and
//! its reach.

use super::GameBindings;
use cosmograph::{
    Session,
    hunks::TableNeeds,
    projects::{Owner, StockSource},
    schema::{Id, Key, Tick},
};
use isometer_core::hunk::{HunkId, PlayerHand};
use isometer_space::places::{PlaceId, Places};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// One right on a grant: what it may do, where, and until when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditRight {
    pub scope: Scope,
    pub ops: Ops,
    /// The last tick it holds; none for as long as the grant does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<Tick>,
}

/// Where a right reaches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
    Everywhere,
    Site(Id),
    /// Cells inside these places, as the participant's characters' table
    /// windows derive them.
    Places(BTreeSet<PlaceId>),
    /// Acts on these hunks, each by its site, since hunk ids are a site's
    /// own: an act that reaches no other hunk and makes none.
    Hunks(BTreeSet<(Id, HunkId)>),
    /// What the seat's characters own, inside places they own (Processes 2).
    Owned,
}

/// What a right may do. `materials`, when given, bounds what it may fill
/// or stamp with, by material key.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ops {
    /// Move and turn hunks.
    #[serde(default)]
    pub arrange: bool,
    /// Stamp prefabs.
    #[serde(default)]
    pub spawn: bool,
    #[serde(default)]
    pub remove: bool,
    #[serde(default)]
    pub carve: bool,
    #[serde(default)]
    pub fill: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub materials: Option<BTreeSet<Key>>,
}

impl Ops {
    /// Every op over every material: the GM grant's.
    pub fn all() -> Self {
        Self {
            arrange: true,
            spawn: true,
            remove: true,
            carve: true,
            fill: true,
            materials: None,
        }
    }

    /// The world's player hand as ops over every material.
    pub fn player(hand: PlayerHand) -> Self {
        Self {
            arrange: hand.arrange,
            spawn: hand.spawn,
            remove: hand.remove,
            carve: hand.carve,
            fill: hand.fill,
            materials: None,
        }
    }

    /// Whether these ops hold every op `need` does, and every material it
    /// fills or stamps with.
    pub fn hold(&self, need: &TableNeeds) -> bool {
        let ops = [
            (self.arrange, need.arrange),
            (self.spawn, need.spawn),
            (self.remove, need.remove),
            (self.carve, need.carve),
            (self.fill, need.fill),
        ];
        ops.iter().all(|(have, want)| *have || !*want)
            && self
                .materials
                .as_ref()
                .is_none_or(|have| need.materials.is_subset(have))
    }
}

/// A participant's table hand: the GM's every right, or a player's.
pub struct Hand {
    pub gm: bool,
    pub rights: Vec<EditRight>,
}

impl Hand {
    /// `participant`'s hand at the session's tick: the GM grant where the
    /// table keeps grants, else the trusted host's DM window; a player's
    /// granted rights still in time, and the world's player hand over what
    /// it owns while no initiative runs.
    pub fn of(
        session: &Session,
        bindings: &GameBindings,
        participant: Id,
        dm_window: bool,
        initiative: bool,
    ) -> Self {
        let seats = bindings.seats();
        let gm = match seats {
            Some(seats) => seats.holds_gm(participant),
            None => dm_window,
        };
        let tick = session.sim.state().tick;
        let mut rights: Vec<EditRight> = seats
            .and_then(|s| s.edits.get(&participant))
            .map(|r| {
                r.iter()
                    .filter(|r| r.until.is_none_or(|u| u >= tick))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if !initiative {
            rights.push(EditRight {
                scope: Scope::Owned,
                ops: Ops::player(session.sim.genesis().world.hunks.player_hand),
                until: None,
            });
        }
        Self { gm, rights }
    }

    /// Refuses an act its hand holds no right to cover.
    ///
    /// # Errors
    ///
    /// No right covers it, with what it needed.
    pub fn covers(
        &self,
        session: &Session,
        bindings: &GameBindings,
        participant: Id,
        needs: &TableNeeds,
    ) -> Result<(), String> {
        if self.gm {
            return Ok(());
        }
        let mut places: Option<Option<Places>> = None;
        let mut owned: Option<Owned> = None;
        for right in &self.rights {
            if !right.ops.hold(needs) {
                continue;
            }
            let ok = match &right.scope {
                Scope::Everywhere => true,
                Scope::Site(site) => *site == needs.site,
                // The cells a hunk act reaches are the hunk's own: where it
                // rests after an arrangement, what a weld writes back.
                Scope::Hunks(set) => !needs.hunks.is_empty() && needs.hunks.is_subset(set),
                Scope::Places(set) => {
                    let p = places.get_or_insert_with(|| {
                        window_places(session, bindings, participant, needs.site)
                    });
                    p.as_ref().is_some_and(|p| {
                        needs
                            .cells
                            .iter()
                            .all(|c| p.place_at(*c).is_some_and(|id| set.contains(&id)))
                    })
                },
                Scope::Owned => {
                    let o = owned.get_or_insert_with(|| Owned::of(session, participant));
                    let p = places.get_or_insert_with(|| {
                        window_places(session, bindings, participant, needs.site)
                    });
                    needs.hunks.iter().all(|h| o.hunks.contains(h))
                        && (needs.cells.is_empty()
                            || p.as_ref().is_some_and(|p| {
                                needs.cells.iter().all(|c| {
                                    p.place_at(*c).is_some_and(|id| o.places.contains(&id))
                                })
                            }))
                },
            };
            if ok {
                return Ok(());
            }
        }
        Err("no edit right on this seat's grant covers the act".into())
    }
}

/// What the participant's characters own: hunks and places, each by a lot
/// whose owners name a character it plays.
struct Owned {
    hunks: BTreeSet<(Id, HunkId)>,
    places: BTreeSet<PlaceId>,
}

impl Owned {
    fn of(session: &Session, participant: Id) -> Self {
        let sim = &session.sim;
        let mut out = Self {
            hunks: BTreeSet::new(),
            places: BTreeSet::new(),
        };
        for held in sim.state().projects.ownership.values() {
            let mine = held.lot.owners.iter().any(|o| match o {
                Owner::Entity(c) => sim.plays_body(participant, *c),
                Owner::Polity(_) => false,
            });
            if !mine {
                continue;
            }
            match held.current_source() {
                Some(StockSource::Hunk(site, id)) => {
                    out.hunks.insert((site, id));
                },
                Some(StockSource::Place(place)) => {
                    out.places.insert(place);
                },
                _ => {},
            }
        }
        out
    }
}

/// The places of `site` as the participant's first character placed there
/// sees them: its table window and place rules. None without one.
fn window_places(
    session: &Session,
    bindings: &GameBindings,
    participant: Id,
    site: Id,
) -> Option<Places> {
    let position = bindings
        .positions()
        .values()
        .find(|p| p.placement.site == site && session.sim.plays_body(participant, p.entity))?;
    let w = &position.placement.window;
    let volume = session.sim.volume(site, w.min, w.max, w.depth).ok()?;
    Places::derive(&volume, position.placement.places).ok()
}
