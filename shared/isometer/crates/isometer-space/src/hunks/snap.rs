// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The snap at rest, support, the integer settle and the speed bound
//! (destructible volumes brief §5, §9). A proposed resting placement goes
//! on the grid before admission: the nearest cube rotation, the local
//! origin rounded per axis, then candidates by increasing whole-cell
//! distance inside the snap radius, ties by (y, z, x), the first clear and
//! supported one admitted. Out of view a moving hunk snaps, then drops in
//! whole cells along −y until it has support, in integers.

use super::occupancy::{admit, cells_in, resting_cells};
use super::{HunkTable, around, footprint};
use crate::store::{self, Baseline, SiteStore};
use crate::{Atlas, Result, SiteId};
use isometer_core::guarded::div_round;
use isometer_core::hunk::{
    ActId, Anchor, CubeRotation, Hunk, HunkContent, HunkId, MOTION_SCALE, Orientation, Placement,
    Rest, Settings, Support,
};
use std::collections::{BTreeMap, BTreeSet};

/// The grid placement nearest `p` for a hunk turning about `pivot`: the
/// cube rotation nearest its quat, and its local origin's image
/// `at − r · pivot` rounded per axis to whole cells, half away from zero.
pub fn nearest_grid(p: &Placement, pivot: [i64; 3]) -> (CubeRotation, [i64; 3]) {
    let r = CubeRotation::nearest(p.orientation.quat());
    let turned = r.apply(pivot);
    let origin = [0, 1, 2].map(|k| {
        let o = i128::from(p.at[k]) - i128::from(turned[k]);
        div_round(o, i128::from(MOTION_SCALE)) as i64
    });
    (r, origin)
}

/// The placement at cube rotation `r` with local origin `origin`.
pub fn on_cells(r: CubeRotation, origin: [i64; 3], pivot: [i64; 3]) -> Placement {
    let turned = r.apply(pivot);
    Placement {
        at: [0, 1, 2].map(|k| origin[k] * MOTION_SCALE + turned[k]),
        orientation: Orientation::Cube(r),
    }
}

/// What resting `hunk` of `site` stands on: store solid or another resting
/// footprint under a cell of its own with nothing of its own beneath, in
/// its site or across a border; else a joint to the ground or to a resting
/// hunk. `None` when nothing holds it.
///
/// # Errors
///
/// A footprint overlaps another, or a content is not held.
pub fn support<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &BTreeMap<SiteId, HunkTable>,
    hunk: &Hunk,
    content: &HunkContent,
) -> Result<Option<Support>> {
    let Some(edit) = footprint(hunk) else {
        return Ok(None);
    };
    let side = a.footprint().side as i64;
    let inside = |at: [i64; 3]| (0..side).contains(&at[0]) && (0..side).contains(&at[2]);
    let m = a.materials()?;
    let empty = store::empty(0);
    for s in around(a, site) {
        let own: BTreeSet<[i64; 3]> = cells_in(a, s, site, edit.clone(), content)
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        let under: BTreeSet<[i64; 3]> = own
            .iter()
            .map(|c| [c[0], c[1] - 1, c[2]])
            .filter(|b| inside(*b) && !own.contains(b))
            .collect();
        if under.is_empty() {
            continue;
        }
        let held = stores.get(&s).unwrap_or(&empty);
        let baseline = Baseline::of(a, s)?;
        for b in &under {
            let at = store::material(held, &baseline, *b);
            if at != m.air && at != m.water {
                return Ok(Some(Support::Ground));
            }
        }
        let others = resting_cells(a, s, tables, Some((site, hunk.id)), |c| under.contains(&c))?;
        if let Some((id, _)) = others.values().next() {
            return Ok(Some(Support::Hunk(*id)));
        }
    }
    let table = tables.get(&site);
    for joint in table.map(|t| t.joints.as_slice()).unwrap_or_default() {
        if !joint.touches(hunk.id) {
            continue;
        }
        for end in [joint.a, joint.b] {
            match end {
                Anchor::Ground(_) => return Ok(Some(Support::Joint)),
                Anchor::Hunk(id, _) if id != hunk.id => {
                    let other = table.and_then(|t| t.get(a, site, id).ok().flatten());
                    if other.is_some_and(|o| matches!(o.rest, Rest::Resting { .. })) {
                        return Ok(Some(Support::Joint));
                    }
                },
                Anchor::Hunk(..) => {},
            }
        }
    }
    Ok(None)
}

/// Snaps `hunk`, of `site`, from its proposed placement onto the grid
/// (brief §5): the candidates in order, the first whose footprint is clear
/// and, with `supported`, that has support, returned resting. `None` when
/// no candidate inside the snap radius passes.
///
/// # Errors
///
/// A content is not held, or footprints already overlap.
#[allow(clippy::too_many_arguments)]
pub fn snap<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &BTreeMap<SiteId, HunkTable>,
    hunk: &Hunk,
    content: &HunkContent,
    settings: &Settings,
    supported: bool,
) -> Result<Option<Hunk>> {
    let (r, origin) = nearest_grid(&hunk.placement, hunk.pivot);
    let radius = i64::from(settings.snap_radius);
    let mut order = Vec::new();
    for dy in -radius..=radius {
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 <= radius * radius {
                    order.push((d2, dy, dz, dx));
                }
            }
        }
    }
    order.sort_unstable();
    for (_, dy, dz, dx) in order {
        let mut h = hunk.clone();
        h.placement = on_cells(
            r,
            [origin[0] + dx, origin[1] + dy, origin[2] + dz],
            hunk.pivot,
        );
        h.rest = Rest::Resting {
            on: Support::Ground,
        };
        if admit(a, site, stores, tables, &h, content).is_err() {
            continue;
        }
        match support(a, site, stores, tables, &h, content)? {
            Some(on) => {
                h.rest = Rest::Resting { on };
                return Ok(Some(h));
            },
            None if !supported => return Ok(Some(h)),
            None => {},
        }
    }
    Ok(None)
}

/// The integer settle (brief §9): `hunk` snaps with clearance alone, then
/// drops a whole cell at a time along −y until it has support. `None` when
/// no clear placement is inside the snap radius, or the drop is blocked
/// short of support, or it leaves the site's columns with none.
///
/// # Errors
///
/// As [`snap`].
pub fn settle<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &BTreeMap<SiteId, HunkTable>,
    hunk: &Hunk,
    content: &HunkContent,
    settings: &Settings,
) -> Result<Option<Hunk>> {
    let Some(mut h) = snap(a, site, stores, tables, hunk, content, settings, false)? else {
        return Ok(None);
    };
    // A drop is bounded by the deepest column a site holds: past it nothing
    // under the hunk is any site's.
    for _ in 0..=1 << 16 {
        if let Some(on) = support(a, site, stores, tables, &h, content)? {
            h.rest = Rest::Resting { on };
            return Ok(Some(h));
        }
        let mut next = h.clone();
        next.placement.at[1] -= MOTION_SCALE;
        if admit(a, site, stores, tables, &next, content).is_err() {
            return Ok(None);
        }
        h = next;
    }
    Ok(None)
}

/// Whether `next` lies within `bound` whole cells of `last`, measured
/// between pivots.
pub fn within(last: &Placement, next: &Placement, bound: u64) -> bool {
    let d2: i128 = (0..3)
        .map(|k| (i128::from(next.at[k]) - i128::from(last.at[k])).pow(2))
        .sum();
    let b = i128::from(bound) * i128::from(MOTION_SCALE);
    d2 <= b * b
}

/// Releases the resting hunks of `sites` that no longer have support: a
/// cell under them was cut, or the hunk under them moved (brief §5: a
/// resting hunk has the support it names). Each released hunk is moving,
/// its `cause` the act; releasing one can release those it held, so the
/// pass runs until nothing changes. A hunk resting on a body is the host's
/// to release. Returns the released hunks in release order.
///
/// # Errors
///
/// As [`support`].
pub fn unsupported<A: Atlas + ?Sized>(
    a: &A,
    sites: &BTreeSet<SiteId>,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    act: Option<ActId>,
) -> Result<Vec<(SiteId, HunkId)>> {
    let mut out = Vec::new();
    loop {
        let mut loose = Vec::new();
        for &site in sites {
            let Some(table) = tables.get(&site) else {
                continue;
            };
            for hunk in table.all(a, site)?.into_values() {
                if !matches!(hunk.rest, Rest::Resting { on } if !matches!(on, Support::Body(_))) {
                    continue;
                }
                let content = table
                    .content(a, hunk.content)
                    .ok_or("a hunk with no content")?;
                if support(a, site, stores, tables, &hunk, content)?.is_none() {
                    loose.push((site, hunk));
                }
            }
        }
        if loose.is_empty() {
            return Ok(out);
        }
        for (site, mut hunk) in loose {
            let table = tables.get_mut(&site).ok_or("a site with no hunks")?;
            let content = table
                .content(a, hunk.content)
                .ok_or("a hunk with no content")?
                .clone();
            out.push((site, hunk.id));
            hunk.rest = Rest::Moving;
            hunk.cause = act.or(hunk.cause);
            table.put(a, site, hunk, content)?;
        }
    }
}
