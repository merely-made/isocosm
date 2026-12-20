#![cfg(feature = "society")]

#[path = "owned_stock/fixture.rs"]
mod fixture;
pub use fixture::*;
#[path = "society_spread/world.rs"]
mod spread_world;
pub use spread_world::*;

#[path = "society_spread/placement.rs"]
mod placement;
