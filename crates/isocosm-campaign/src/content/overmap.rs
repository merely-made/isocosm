use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OvermapNode {
    pub id: String,
    pub name: String,
    pub at: (i32, i32),
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OvermapEdge {
    pub from: String,
    pub to: String,
    pub weight: u32,
    #[serde(default)]
    pub directed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Overmap {
    pub name: String,
    pub nodes: Vec<OvermapNode>,
    pub edges: Vec<OvermapEdge>,
}

impl Overmap {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn node(&self, id: &str) -> Option<&OvermapNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn neighbours(&self, id: &str) -> Vec<(&str, u32)> {
        let mut out = Vec::new();
        for edge in &self.edges {
            if edge.from == id {
                out.push((edge.to.as_str(), edge.weight));
            } else if !edge.directed && edge.to == id {
                out.push((edge.from.as_str(), edge.weight));
            }
        }
        out
    }

    pub fn reachable_within(&self, from: &str, budget: u32) -> BTreeMap<String, u32> {
        let mut best: BTreeMap<String, u32> = BTreeMap::new();
        if self.node(from).is_none() {
            return best;
        }
        best.insert(from.to_owned(), 0);
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u32, from.to_owned())));
        while let Some(Reverse((cost, at))) = heap.pop() {
            if cost > *best.get(&at).unwrap_or(&u32::MAX) {
                continue;
            }
            for (neighbour, weight) in self.neighbours(&at) {
                let next = cost.saturating_add(weight);
                if next > budget {
                    continue;
                }
                if next < *best.get(neighbour).unwrap_or(&u32::MAX) {
                    best.insert(neighbour.to_owned(), next);
                    heap.push(Reverse((next, neighbour.to_owned())));
                }
            }
        }
        best
    }

    pub fn route(&self, from: &str, to: &str) -> Option<(Vec<String>, u32)> {
        if self.node(from).is_none() || self.node(to).is_none() {
            return None;
        }
        let mut best: BTreeMap<String, u32> = BTreeMap::new();
        let mut prev: HashMap<String, String> = HashMap::new();
        best.insert(from.to_owned(), 0);
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u32, from.to_owned())));
        while let Some(Reverse((cost, at))) = heap.pop() {
            if at == to {
                let mut path = vec![to.to_owned()];
                let mut cur = to.to_owned();
                while let Some(p) = prev.get(&cur) {
                    path.push(p.clone());
                    cur = p.clone();
                }
                path.reverse();
                return Some((path, cost));
            }
            if cost > *best.get(&at).unwrap_or(&u32::MAX) {
                continue;
            }
            for (neighbour, weight) in self.neighbours(&at) {
                let next = cost.saturating_add(weight);
                if next < *best.get(neighbour).unwrap_or(&u32::MAX) {
                    best.insert(neighbour.to_owned(), next);
                    prev.insert(neighbour.to_owned(), at.clone());
                    heap.push(Reverse((next, neighbour.to_owned())));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, at: (i32, i32)) -> OvermapNode {
        OvermapNode {
            id: id.to_owned(),
            name: id.to_owned(),
            at,
            site: None,
        }
    }

    fn edge(from: &str, to: &str, weight: u32) -> OvermapEdge {
        OvermapEdge {
            from: from.to_owned(),
            to: to.to_owned(),
            weight,
            directed: false,
        }
    }

    fn shire() -> Overmap {
        let mut m = Overmap::new("shire");
        m.nodes = vec![
            node("village", (0, 0)),
            node("forest", (2, 0)),
            node("swamp", (0, 2)),
            node("ruins", (3, 2)),
        ];
        m.edges = vec![
            edge("village", "forest", 2),
            edge("forest", "ruins", 3),
            edge("village", "swamp", 5),
            edge("swamp", "ruins", 1),
        ];
        m
    }

    #[test]
    fn route_takes_the_cheaper_path_by_weight() {
        let m = shire();
        let (path, cost) = m
            .route("village", "ruins")
            .expect("the ruins are reachable");
        assert_eq!(
            path,
            vec!["village", "forest", "ruins"],
            "the cheaper of two ways"
        );
        assert_eq!(cost, 5);
    }

    #[test]
    fn reachable_within_is_bounded_by_the_travel_budget() {
        let m = shire();
        let near = m.reachable_within("village", 4);
        assert_eq!(near.get("village"), Some(&0));
        assert_eq!(near.get("forest"), Some(&2));
        assert!(!near.contains_key("swamp"), "5 > budget 4");
        assert!(!near.contains_key("ruins"), "5 > budget 4");
        let far = m.reachable_within("village", 6);
        assert_eq!(
            far.get("ruins"),
            Some(&5),
            "the cheap forest route, not the swamp's 6"
        );
        assert_eq!(far.get("swamp"), Some(&5));
    }

    #[test]
    fn a_directed_route_is_one_way() {
        let mut m = Overmap::new("cliff");
        m.nodes = vec![node("top", (0, 0)), node("base", (0, 3))];
        m.edges = vec![OvermapEdge {
            from: "top".to_owned(),
            to: "base".to_owned(),
            weight: 1,
            directed: true,
        }];
        assert!(
            m.route("top", "base").is_some(),
            "you can descend the cliff"
        );
        assert!(m.route("base", "top").is_none(), "but not climb back up it");
        assert_eq!(m.neighbours("top"), vec![("base", 1)]);
        assert!(
            m.neighbours("base").is_empty(),
            "a directed edge is not a neighbour of its target"
        );
    }

    #[test]
    fn an_unreachable_or_unknown_site_has_no_route() {
        let mut m = shire();
        m.nodes.push(node("island", (9, 9)));
        assert!(
            m.route("village", "island").is_none(),
            "no route to the island"
        );
        assert!(m.route("village", "atlantis").is_none(), "unknown site");
        assert!(m.reachable_within("village", 100).get("island").is_none());
    }
}
