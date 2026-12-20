use super::Physics;
use super::window::Laid;
use crate::{Result, schema::*, simulation::Simulation};
use isometer_space::cells::{HELD, OPEN, SOLID, order};
use std::collections::BTreeMap;

pub(super) fn around(t: Tick) -> [usize; 6] {
    let s = order(t);
    [2, s[0], s[1], s[2], s[3], 3]
}

impl Simulation {
    pub(super) fn meet(
        &mut self,
        p: &Physics,
        site: Id,
        laid: &mut Laid,
        t: Tick,
    ) -> Result<BTreeMap<[i64; 3], u8>> {
        if p.meets.is_empty() {
            return Ok(BTreeMap::new());
        }
        let w = &laid.w;
        let dirs = around(t);
        let full = |c: usize| -> Option<u8> {
            match w.ground[c] {
                HELD if p.held => Some(p.cells.held),
                OPEN if w.amount[c] > 0 && w.amount[c] == p.full(w.fluid[c]) => Some(w.fluid[c]),
                _ => None,
            }
        };
        let met = |c: usize| -> Option<u8> {
            if laid.hunk.contains_key(&c) {
                return None;
            }
            match w.ground[c] {
                SOLID => Some(w.material[c]),
                HELD if p.held => Some(p.cells.held),
                OPEN if w.amount[c] > 0 && w.amount[c] == p.full(w.fluid[c]) => Some(w.fluid[c]),
                _ => None,
            }
        };
        let mut named: BTreeMap<usize, (usize, u8)> = BTreeMap::new();
        for c in 0..w.amount.len() {
            let Some(m) = met(c) else { continue };
            for d in dirs {
                let Some(n) = laid.step(c, d) else { continue };
                if let Some(makes) = full(n).and_then(|f| p.meets.get(&(f, m))) {
                    named.insert(c, (n, *makes));
                    break;
                }
            }
        }
        let mut stamps = BTreeMap::new();
        let mut emptied: Vec<usize> = Vec::new();
        for (c, (n, makes)) in &named {
            let first = dirs
                .iter()
                .filter_map(|d| laid.step(*n, *d))
                .find(|m| named.get(m).is_some_and(|(x, _)| x == n));
            if laid.w.ground[*n] != HELD && first != Some(*c) {
                continue;
            }
            stamps.insert(laid.cell(*c), *makes);
            if laid.w.ground[*n] != HELD {
                emptied.push(*n);
            }
            if laid.w.ground[*c] == OPEN {
                emptied.push(*c);
            }
        }
        for c in emptied {
            let (f, a) = (laid.w.fluid[c], laid.w.amount[c]);
            laid.w.amount[c] = 0;
            laid.w.fluid[c] = 0;
            self.site_fluid(p, site, f, -i128::from(a), true)?;
        }
        Ok(stamps)
    }
}
