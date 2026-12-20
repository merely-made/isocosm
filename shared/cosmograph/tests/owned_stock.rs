#![cfg(feature = "society")]

#[path = "owned_stock/fixture.rs"]
mod fixture;
pub use fixture::*;

#[path = "owned_stock/ownership.rs"]
mod ownership;
#[path = "owned_stock/work.rs"]
mod work;
#[path = "owned_stock/consent.rs"]
mod consent;
#[path = "owned_stock/placement.rs"]
mod placement;
#[path = "owned_stock/debit.rs"]
mod debit;
