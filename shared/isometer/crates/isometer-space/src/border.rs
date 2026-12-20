use crate::edit::SiteRule;
use crate::lift::CLIFF;
use crate::places::Climb;
use crate::{Atlas, Border, Result, SPANS, SiteId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Span {
    Passes,
    Climbs { step: u64 },
    Stops,
}

pub fn edge_cell(side: u8, t: i64, length: i64) -> [i64; 2] {
    let (c, d, n) = crate::edit::frame(side, 2 * length);
    let p = [0, 1].map(|k| c[k] + (2 * t + 1) * d[k] + n[k]);
    p.map(|v| (v - 1) / 2)
}

pub fn across_cell(cell: [i64; 3], border: Border, length: i64) -> [i64; 3] {
    let doubled = cell.map(|v| 2 * v + 1);
    crate::edit::across(doubled, border, 2 * length).map(|v| (v - 1).div_euclid(2))
}

pub(crate) fn far_cell(side: u8, t: i64, length: i64, border: Border, y: i64) -> [i64; 3] {
    let [x, z] = edge_cell(side, t, length);
    let (_, _, n) = crate::edit::frame(side, length);
    across_cell([x - n[0], y, z - n[1]], border, length)
}

pub fn cells<A: Atlas + ?Sized>(a: &A, site: SiteId, side: u8, climb: Climb) -> Result<Vec<Span>> {
    cells_with(a, site, side, climb, true)
}

pub fn cells_with<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    side: u8,
    climb: Climb,
    water: bool,
) -> Result<Vec<Span>> {
    let (to, border) = a.border(site, side).ok_or("a side without a border")?;
    let length = a.footprint().side as i64;
    let (near, far) = (SiteRule::of(a, site)?, SiteRule::of(a, to)?);
    let mut out = Vec::with_capacity(length as usize);
    for t in 0..length {
        let [x, z] = edge_cell(side, t, length);
        let [fx, _, fz] = far_cell(side, t, length, border, 0);
        let (top, other) = (near.top(x, z), far.top(fx, fz));
        let wet = top < near.water || other < far.water;
        let step = top.abs_diff(other);
        out.push(if (water && wet) || step >= CLIFF as u64 {
            Span::Stops
        } else if step * u64::from(climb.run) <= u64::from(climb.rise) {
            Span::Passes
        } else {
            Span::Climbs { step }
        });
    }
    Ok(out)
}

pub fn spans<A: Atlas + ?Sized>(a: &A, site: SiteId, side: u8, climb: Climb) -> Result<Vec<Span>> {
    let cells = cells(a, site, side, climb)?;
    let per = cells.len() / SPANS as usize;
    Ok(cells.chunks(per).map(easiest).collect())
}

pub fn easiest(cells: &[Span]) -> Span {
    let mut best = Span::Stops;
    for &c in cells {
        best = match (best, c) {
            (Span::Passes, _) | (_, Span::Passes) => Span::Passes,
            (Span::Climbs { step: a }, Span::Climbs { step: b }) => Span::Climbs { step: a.min(b) },
            (Span::Stops, c) | (c, Span::Stops) => c,
        };
    }
    best
}
