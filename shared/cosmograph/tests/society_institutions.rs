#![cfg(feature = "society")]

#[path = "owned_stock/fixture.rs"]
mod fixture;
pub use fixture::*;
#[path = "society_institutions/world.rs"]
mod charter_world;
pub use charter_world::*;

#[path = "society_institutions/operation.rs"]
mod operation;
#[path = "society_institutions/constitution.rs"]
mod constitution;
#[path = "society_institutions/polity.rs"]
mod polity;
