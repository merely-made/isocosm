// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! The tactile projection every host reaches: Conatus advice beside the
//! integer record (engine review §5; destructible volumes brief §9, §13).
//!
//! [`voxel_profile`] lowers authoritative `Ground` bricks into disposable
//! Nisus chunks; [`tactile`] holds them as one voxel collider with critters
//! as capsules and hunks as bodies, and [`tactile::shown`] draws a peer's
//! hunks between admitted placements. Moved out of mesocosm-runtime, which
//! re-exports both modules under their old paths.

pub mod tactile;
pub mod voxel_profile;

pub use tactile::shown::{Admitted, PeerSettings, Shown, ShownPose};
pub use tactile::{
    GRAVITY, TactileCapsule, TactileError, TactileHit, TactilePick, TactileWorld, mass, time_scale,
};
/// A hunk body's mass, as [`mass`] gives it and [`Admitted`] carries it.
pub use conatus::MassProperties;
