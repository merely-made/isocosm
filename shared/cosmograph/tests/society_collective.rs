#![cfg(feature = "society")]

#[path = "owned_stock/fixture.rs"]
mod fixture;
pub use fixture::*;
#[path = "society_institutions/world.rs"]
mod charter_world;
pub use charter_world::*;
#[path = "society_collective/world.rs"]
mod collective_world;
pub use collective_world::*;

#[path = "society_collective/strategy.rs"]
mod strategy;
#[path = "society_collective/assertion.rs"]
mod assertion;
