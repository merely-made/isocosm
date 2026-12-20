mod carriage;
pub mod generation;
mod network;
mod operators;

pub use carriage::Carriage;
pub use generation::*;
pub use network::{
    Edge, FunctionalNetwork, MAX_EDGES, MAX_NODES, NETWORK_SCHEMA_VERSION, NetworkError,
    NetworkSnapshot, Node, NodeId, NodeKind, PartRef,
};
pub use operators::{
    EffectReport, Evaluation, EvaluationError, EvaluationRequest, MAX_CHAIN, Operator, SupplyDebit,
    WorldRules,
};

#[cfg(test)]
mod carriage_tests;
#[cfg(test)]
mod tests;
