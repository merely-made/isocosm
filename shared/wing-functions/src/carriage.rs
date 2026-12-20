use crate::{EvaluationError, FunctionalNetwork, NodeId, NodeKind, Operator, PartRef, SupplyDebit};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Carriage {
    pub delivered: Vec<(NodeId, u64)>,
    pub supplied_by: Vec<SupplyDebit>,
}

impl Carriage {
    pub fn total(&self) -> u64 {
        self.delivered.iter().map(|(_, n)| n).sum()
    }
}

impl FunctionalNetwork {
    pub fn carry(
        &mut self,
        asks: &[(NodeId, u64)],
        max_hops: u32,
        live: &BTreeSet<PartRef>,
    ) -> Result<Carriage, EvaluationError> {
        self.carry_with_usage(asks, max_hops, live)
            .map(|(receipt, _)| receipt)
    }

    pub fn carry_with_usage(
        &mut self,
        asks: &[(NodeId, u64)],
        max_hops: u32,
        live: &BTreeSet<PartRef>,
    ) -> Result<(Carriage, Vec<u64>), EvaluationError> {
        self.validate().map_err(EvaluationError::InvalidNetwork)?;
        let mut want: BTreeMap<NodeId, u64> = BTreeMap::new();
        for &(site, ask) in asks {
            let node = self
                .nodes
                .get(&site)
                .ok_or(EvaluationError::UnknownTarget(site))?;
            let NodeKind::Effect { part } = node.kind else {
                return Err(EvaluationError::WrongTarget {
                    operator: Operator::Strengthen,
                    target: site,
                });
            };
            if live.contains(&part) {
                let w = want.entry(site).or_default();
                *w = w
                    .checked_add(ask)
                    .ok_or(EvaluationError::ArithmeticOverflow)?;
            }
        }
        let mut clone = self.clone();
        let mut used = vec![0_u64; clone.edges.len()];
        let mut reached: BTreeMap<NodeId, u64> = BTreeMap::new();
        let mut debits: Vec<SupplyDebit> = Vec::new();
        while let Some((source, path)) = clone.find_path(
            |n| want.get(&n).is_some_and(|w| *w > 0),
            max_hops,
            live,
            &used,
        ) {
            let site = clone.edges[*path.last().expect("a route has an edge")].to;
            let room = path
                .iter()
                .map(|e| clone.edges[*e].capacity - used[*e])
                .min()
                .unwrap_or(0);
            let charge = match &mut clone.nodes.get_mut(&source).expect("route source").kind {
                NodeKind::Source { charge, .. } | NodeKind::Store { charge, .. } => charge,
                _ => unreachable!("routes start at supplies"),
            };
            let amount = want[&site].min(*charge).min(room);
            if amount == 0 {
                break;
            }
            *charge -= amount;
            for e in &path {
                used[*e] += amount;
            }
            *want.get_mut(&site).expect("asked") -= amount;
            *reached.entry(site).or_default() += amount;
            match debits.iter_mut().find(|d| d.source == source) {
                Some(d) => d.amount += amount,
                None => debits.push(SupplyDebit { source, amount }),
            }
        }
        *self = clone;
        let mut taken = reached;
        let delivered = asks
            .iter()
            .map(|(site, _)| (*site, taken.remove(site).unwrap_or(0)))
            .collect();
        Ok((
            Carriage {
                delivered,
                supplied_by: debits,
            },
            used,
        ))
    }
}

#[cfg(test)]
mod usage_tests {
    use super::*;
    use crate::{Edge, Node};

    #[test]
    fn actual_paths_report_internal_use_and_keep_edge_order() {
        let ids: Vec<_> = (0..5).map(|part| PartRef { subject: 0, part }).collect();
        let nodes = ids
            .iter()
            .enumerate()
            .map(|(i, &part)| Node {
                id: NodeId(i as u32),
                kind: if i == 0 {
                    NodeKind::Source {
                        part,
                        capacity: 8,
                        charge: 8,
                    }
                } else {
                    NodeKind::Effect { part }
                },
            })
            .collect();
        let edge = |a, b, capacity| Edge {
            from: NodeId(a),
            to: NodeId(b),
            capacity,
        };
        let mut network = FunctionalNetwork::new(
            nodes,
            vec![edge(1, 2, 2), edge(0, 1, 3), edge(1, 3, 8), edge(1, 4, 8)],
        )
        .unwrap();
        let live = ids.into_iter().collect();
        let (receipt, used) = network
            .carry_with_usage(&[(NodeId(2), 5), (NodeId(3), 4)], 3, &live)
            .unwrap();
        assert_eq!(used, [2, 3, 1, 0]);
        assert_eq!(receipt.total(), 3);
        let before = network.clone();
        assert!(
            network
                .carry_with_usage(&[(NodeId(9), 1)], 3, &live)
                .is_err()
        );
        assert_eq!(network, before);
    }
}
