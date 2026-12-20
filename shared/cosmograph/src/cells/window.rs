use super::Physics;
use crate::{Result, schema::*, simulation::Simulation};
use isometer_core::hunk::HunkId;
use isometer_space::cells::{BRICK, EMIT_ZERO, HELD, OPEN, SOLID, Window, brick_of, cell_of};
use isometer_space::hunks::{HunkTable, resting_cells};
use isometer_space::{Atlas, store};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const FACES: [[i64; 3]; 6] = [
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
];

pub(super) struct Laid {
    pub w: Window,
    pub at: BTreeMap<[i64; 3], usize>,
    pub hunk: BTreeMap<usize, HunkId>,
    pub woken: Vec<usize>,
    pub buried: BTreeMap<u8, u64>,
}

impl Laid {
    pub(super) fn index(&self, cell: [i64; 3]) -> Option<usize> {
        let (b, i) = brick_of(cell);
        self.at.get(&b).map(|k| k * BRICK + i)
    }

    pub(super) fn cell(&self, at: usize) -> [i64; 3] {
        cell_of(self.w.bricks[at / BRICK], at % BRICK)
    }

    pub(super) fn step(&self, at: usize, d: usize) -> Option<usize> {
        let c = self.cell(at);
        self.index([0, 1, 2].map(|k| c[k] + FACES[d][k]))
    }
}

pub(super) enum Ground {
    Open,
    Held,
    Stored(u8),
    Solid(u8),
}

pub(super) fn ground(
    p: &Physics,
    stored: &store::SiteStore<u8>,
    baseline: &store::Baseline,
    cell: [i64; 3],
) -> Ground {
    let m = store::material(stored, baseline, cell);
    let deviates = stored.get(cell).is_some();
    if m == p.air {
        Ground::Open
    } else if m == p.cells.held && p.held && !deviates {
        Ground::Held
    } else if p.full(m) > 0 && deviates {
        Ground::Stored(m)
    } else {
        Ground::Solid(m)
    }
}

impl Simulation {
    pub(super) fn lay_cells(
        &self,
        p: &Physics,
        site: Id,
        bricks: Vec<[i64; 3]>,
        t: Tick,
    ) -> Result<Laid> {
        let view = self.atlas()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let stored = self.state.stores.get(&site).unwrap_or(&empty);
        let set: BTreeSet<[i64; 3]> = bricks.iter().copied().collect();
        let within = |c: [i64; 3]| set.contains(&brick_of(c).0);
        let own: BTreeMap<Id, HunkTable> = self
            .state
            .hunks
            .get(&site)
            .map(|t| BTreeMap::from([(site, t.clone())]))
            .unwrap_or_default();
        let mine = resting_cells(&view, site, &own, None, within)?;
        let all = resting_cells(&view, site, &self.state.hunks, None, within)?;
        let held = self.state.cells.sites.get(&site);
        let mut laid = Laid {
            at: bricks.iter().enumerate().map(|(k, b)| (*b, k)).collect(),
            w: Window::open(bricks),
            hunk: BTreeMap::new(),
            woken: Vec::new(),
            buried: BTreeMap::new(),
        };
        for k in 0..laid.w.bricks.len() {
            let b = laid.w.bricks[k];
            let state = held.and_then(|s| s.bricks.get(&b));
            for i in 0..BRICK {
                let (at, c) = (k * BRICK + i, cell_of(b, i));
                let w = &mut laid.w;
                if let Some((id, m)) = all.get(&c) {
                    w.ground[at] = SOLID;
                    w.material[at] = match mine.get(&c) {
                        Some(own) if own == &(*id, *m) => {
                            laid.hunk.insert(at, *id);
                            *m
                        },
                        _ => p.air,
                    };
                } else {
                    match ground(p, stored, &baseline, c) {
                        Ground::Open => {},
                        Ground::Held => {
                            w.ground[at] = HELD;
                            w.material[at] = p.cells.held;
                        },
                        Ground::Stored(m) => {
                            w.fluid[at] = m;
                            w.amount[at] = p.full(m);
                            laid.woken.push(at);
                        },
                        Ground::Solid(m) => {
                            w.ground[at] = SOLID;
                            w.material[at] = m;
                        },
                    }
                }
                if let Some(s) = state {
                    w.heat[at] = s.heat[i];
                    w.burning[at] = u8::from(s.burning.contains_key(&(i as u16)));
                    let (f, a) = (s.fluid[i], s.amount[i]);
                    if a > 0 && (w.ground[at] != OPEN || laid.woken.last() == Some(&at)) {
                        *laid.buried.entry(f).or_default() += u64::from(a);
                    } else if a > 0 {
                        w.fluid[at] = f;
                        w.amount[at] = a;
                    }
                }
            }
        }
        self.emit(p, site, &mut laid, t)?;
        Ok(laid)
    }

    fn emit(&self, p: &Physics, site: Id, laid: &mut Laid, t: Tick) -> Result<()> {
        let Some(heat) = &p.heat else { return Ok(()) };
        let view = self.atlas()?;
        let mut sum: BTreeMap<usize, i64> = BTreeMap::new();
        for e in
            self.state.emitters.iter().filter(|e| {
                e.site == site && &e.channel == heat && e.expires.is_none_or(|x| x >= t)
            })
        {
            let held = match &e.shape {
                isometer_space::Shape::Content { content, .. } => view.content(*content),
                _ => None,
            };
            for at in cells_of(&view, laid, &e.shape)? {
                if e.shape.holds(held, laid.cell(at)) {
                    *sum.entry(at).or_default() += e.rate;
                }
            }
        }
        for (at, s) in sum {
            laid.w.emit[at] =
                u16::try_from(i64::from(EMIT_ZERO) + s.clamp(-255, 255)).unwrap_or(EMIT_ZERO);
        }
        Ok(())
    }
}

pub(super) fn cells_of<A: Atlas + ?Sized>(
    a: &A,
    laid: &Laid,
    shape: &isometer_space::Shape,
) -> Result<Vec<usize>> {
    let [lo, hi] = shape.extent(a)?;
    let mut out = Vec::new();
    for (k, b) in laid.w.bricks.iter().enumerate() {
        let base = b.map(|c| c * isometer_space::cells::SIDE);
        if (0..3).any(|j| base[j] + isometer_space::cells::SIDE <= lo[j] || base[j] >= hi[j]) {
            continue;
        }
        for i in 0..BRICK {
            let c = cell_of(*b, i);
            if (0..3).all(|j| lo[j] <= c[j] && c[j] < hi[j]) {
                out.push(k * BRICK + i);
            }
        }
    }
    Ok(out)
}

pub(super) fn bricks_of<A: Atlas + ?Sized>(
    a: &A,
    shape: &isometer_space::Shape,
) -> Result<Vec<[i64; 3]>> {
    let [lo, hi] = shape.extent(a)?;
    let side = a.footprint().side as i64;
    let lo = [lo[0].max(0), lo[1], lo[2].max(0)];
    let hi = [hi[0].min(side), hi[1], hi[2].min(side)];
    if (0..3).any(|k| lo[k] >= hi[k]) {
        return Ok(Vec::new());
    }
    let (b0, _) = brick_of(lo);
    let (b1, _) = brick_of(hi.map(|c| c - 1));
    let mut out = Vec::new();
    for x in b0[0]..=b1[0] {
        for y in b0[1]..=b1[1] {
            for z in b0[2]..=b1[2] {
                out.push([x, y, z]);
            }
        }
    }
    Ok(out)
}
