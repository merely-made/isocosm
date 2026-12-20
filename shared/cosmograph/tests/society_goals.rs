#![cfg(feature = "society")]

#[path = "owned_stock/fixture.rs"]
mod fixture;
pub use fixture::*;
#[path = "society_goals/world.rs"]
mod goal_world;
pub use goal_world::*;

#[path = "society_goals/directive.rs"]
mod directive;
#[path = "society_goals/command.rs"]
mod command;
