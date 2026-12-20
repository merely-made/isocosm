use super::*;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

const CELL: i64 = 16;
const WIDE: i64 = 4096;
type Cell = [i64; 3];

fn overlap(a: &Box3, b: &Box3) -> bool {
    (0..3).all(|k| a[0][k] < b[1][k] && b[0][k] < a[1][k])
}
fn span(b: &Box3) -> [[i64; 2]; 3] {
    [0, 1, 2].map(|k| {
        [
            b[0][k].div_euclid(CELL),
            (b[1][k].max(b[0][k] + 1) - 1).div_euclid(CELL),
        ]
    })
}
fn count(s: &[[i64; 2]; 3]) -> i64 {
    s.iter()
        .map(|[a, b]| b - a + 1)
        .fold(1i64, |n, c| n.saturating_mul(c))
}

#[derive(Clone, Debug, Default)]
pub struct Footprint {
    cells: HashSet<Cell>,
    wide: BTreeSet<Box3>,
    inside: Vec<Box3>,
    last: Option<[[i64; 2]; 3]>,
}
impl Footprint {
    fn record(&mut self, q: &Box3) {
        let s = span(q);
        if self.last == Some(s) {
            return;
        }
        self.last = Some(s);
        if count(&s) > WIDE {
            self.wide.insert(*q);
            return;
        }
        for x in s[0][0]..=s[0][1] {
            for y in s[1][0]..=s[1][1] {
                for z in s[2][0]..=s[2][1] {
                    self.cells.insert([x, y, z]);
                }
            }
        }
    }
    pub fn seal(&mut self, blocked: &[Box3]) {
        self.inside = self.standing(blocked);
    }
    fn standing(&self, blocked: &[Box3]) -> Vec<Box3> {
        let mut found: Vec<Box3> = blocked.iter().filter(|b| self.reaches(b)).copied().collect();
        found.sort_unstable();
        found
    }
    pub fn holds_for(&self, blocked: &[Box3]) -> bool {
        self.standing(blocked) == self.inside
    }
    #[cfg(test)]
    pub fn a_cell(&self) -> Option<Box3> {
        self.cells
            .iter()
            .min()
            .map(|c| [*c, c.map(|v| v + 1)].map(|p| p.map(|v| v * CELL)))
    }
    fn reaches(&self, b: &Box3) -> bool {
        let wide = [b[0].map(|v| v - 1), b[1].map(|v| v + 1)];
        if self.wide.iter().any(|q| overlap(q, &wide)) {
            return true;
        }
        let s = span(&wide);
        if count(&s) <= self.cells.len() as i64 {
            (s[0][0]..=s[0][1]).any(|x| {
                (s[1][0]..=s[1][1]).any(|y| (s[2][0]..=s[2][1]).any(|z| self.cells.contains(&[x, y, z])))
            })
        } else {
            self.cells.iter().any(|c| {
                let cell = [*c, c.map(|v| v + 1)].map(|p| p.map(|v| v * CELL));
                overlap(&cell, &wide)
            })
        }
    }
}

#[derive(Clone, Copy)]
pub struct Blockers<'a> {
    boxes: &'a [Box3],
    log: Option<&'a RefCell<Footprint>>,
}
impl<'a> Blockers<'a> {
    pub fn new(boxes: &'a [Box3]) -> Self {
        Self { boxes, log: None }
    }
    pub fn none() -> Self {
        Self::new(&[])
    }
    pub fn watched(boxes: &'a [Box3], log: &'a RefCell<Footprint>) -> Self {
        Self {
            boxes,
            log: Some(log),
        }
    }
    pub fn hits(&self, query: &[Box3]) -> bool {
        let Some(log) = self.log else {
            return intersects(query, self.boxes);
        };
        for q in query {
            let hit = intersects(std::slice::from_ref(q), self.boxes);
            log.borrow_mut().record(q);
            if hit {
                return true;
            }
        }
        false
    }
}
