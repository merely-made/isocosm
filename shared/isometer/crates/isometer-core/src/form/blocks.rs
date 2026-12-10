// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The blocks a box's own reading names: the four roles' (lump, rod,
//! sheet, point), the tree's refinements (branch, joint) and the declared
//! hollows (tube, shell). Coordinates are `(long, mid, thin)` at
//! 1/`GENE_UNIT` of each half-extent; the genes each reads are listed on
//! it, with the default and the range it clamps to.

use super::*;

/// The cosine of 0 to 4 sixteenths of a turn, at 1/`GENE_UNIT`.
const QUARTER: [i64; 5] = [4096, 3784, 2896, 1567, 0];

/// `(cos, sin)` of `k` sixteenths of a turn, at 1/`GENE_UNIT`.
pub(super) fn turn16(k: usize) -> (i64, i64) {
    let cos = |k: usize| match k % 16 {
        k @ 0..=4 => QUARTER[k],
        k @ 5..=8 => -QUARTER[8 - k],
        k @ 9..=12 => -QUARTER[k - 8],
        k => QUARTER[16 - k],
    };
    (cos(k), cos(k + 12))
}

/// A wall's thickness from `form:wall` (1024; 512 to 4096), a share of the
/// thin half-extent, never under two thin radii.
fn wall(f: &Frame<'_>) -> i64 {
    let share = f.gene("form:wall", 1024, 512, GENE_UNIT);
    frac(f.half(2), share).max(2 * THIN)
}

/// A mass: one ellipsoid filling the envelope.
///
/// - `form:girth` (4096; 1024 to 4096): its radii, as a share of the box.
/// - `form:belly` (0; 0 to 2048): how far it sags, its top drawn down while
///   its underside stays.
/// - `form:lobes` (0; 0 to 6) and `form:lobe` (2048; 1024 to 3072): swells
///   along its flanks, alternate sides, and their size against the thin
///   half-extent.
pub(super) fn lump(f: &mut Frame<'_>) {
    let girth = f.gene("form:girth", GENE_UNIT, 1024, GENE_UNIT);
    let belly = f.gene("form:belly", 0, 0, 2048);
    let up = f.rank_of(1);
    let mut c = [0; 3];
    c[up] = -belly;
    let mut r = [0, 1, 2].map(|rank| frac(f.half(rank), girth));
    r[up] = frac(r[up], GENE_UNIT - belly);
    f.ellipsoid(c, r, MATERIAL_BODY, DOMAIN_CORE);
    f.joint(MATERIAL_BODY);
    let lobes = f.gene("form:lobes", 0, 0, 6);
    let size = f.gene("form:lobe", 2048, 1024, 3072);
    let r = frac(f.half(2), size);
    let flip = f.draw("lobe:side", 0, 2) as i64;
    for i in 0..lobes {
        let long = -2048 + 4096 * (2 * i + 1) / (2 * lobes);
        let side = if (i + flip) % 2 == 0 { 1 } else { -1 };
        let mid = side * frac(f.reach(1, r), girth);
        let lift = f.draw("lobe:thin", i as u64, 2049) as i64 - 1024;
        let thin = frac(lift, f.reach(2, r));
        f.ball([long, mid, thin], r, MATERIAL_BODY, DOMAIN_FEATURE);
    }
}

/// A limb: a rounded cone along the long axis.
///
/// - `form:girth` (4096; 1024 to 4096): its radius against the slimmer
///   cross half-extent.
/// - `form:taper` (1024; −3584 to 3584): how much the far end narrows;
///   negative narrows the near end.
/// - `form:bend` (0; −4096 to 4096): its middle pushed along the mid axis.
/// - `form:knob` (0; 0 to 4096): a ball on the far end, toward the full
///   cross-section.
pub(super) fn rod(f: &mut Frame<'_>) {
    let r0 = f.slim();
    let taper = f.gene("form:taper", 1024, -3584, 3584);
    let (ra, rb) = if taper >= 0 {
        (r0, frac(r0, GENE_UNIT - taper).max(THIN))
    } else {
        (frac(r0, GENE_UNIT + taper).max(THIN), r0)
    };
    let (a, b) = ([-f.reach(0, ra), 0, 0], [f.reach(0, rb), 0, 0]);
    let bend = f.gene("form:bend", 0, -GENE_UNIT, GENE_UNIT);
    if bend == 0 {
        f.cone(a, b, ra, rb, MATERIAL_LIMB, DOMAIN_CORE);
    } else {
        let rm = (ra + rb) / 2;
        let m = [0, frac(bend, f.reach(1, rm)), 0];
        f.cone(a, m, ra, rm, MATERIAL_LIMB, DOMAIN_CORE);
        f.cone(m, b, rm, rb, MATERIAL_LIMB, DOMAIN_CORE);
    }
    f.joint(MATERIAL_LIMB);
    let knob = f.gene("form:knob", 0, 0, GENE_UNIT);
    if knob > 0 {
        let r = ease(rb, f.half(1).min(f.half(2)), knob, GENE_UNIT).max(THIN);
        f.ball([f.reach(0, r), 0, 0], r, MATERIAL_LIMB, DOMAIN_FEATURE);
    }
}

/// A plate: a flattened ellipsoid across the long and mid axes.
///
/// - `form:width` (4096; 1024 to 4096): its reach along the mid axis.
/// - `form:thickness` (4096; 1024 to 4096): its share of the thin
///   half-extent.
/// - `form:rib` (0; 0 to 4096): a spar down the long axis, from a thin
///   radius toward the thin half-extent.
pub(super) fn sheet(f: &mut Frame<'_>) {
    let width = f.gene("form:width", GENE_UNIT, 1024, GENE_UNIT);
    let thickness = f.gene("form:thickness", GENE_UNIT, 1024, GENE_UNIT);
    let r = [
        f.half(0),
        frac(f.half(1), width),
        frac(f.half(2), thickness),
    ];
    f.ellipsoid([0; 3], r, MATERIAL_PLATE, DOMAIN_CORE);
    f.joint(MATERIAL_PLATE);
    let rib = f.gene("form:rib", 0, 0, GENE_UNIT);
    if rib > 0 {
        let r = ease(THIN, f.half(2).max(THIN), rib, GENE_UNIT);
        let l = f.reach(0, r);
        f.cone([-l, 0, 0], [l, 0, 0], r, r, MATERIAL_EDGE, DOMAIN_TRIM);
    }
}

/// A sensor: a bead.
///
/// - `form:bead` (4096; 1024 to 4096): its radii, as a share of the box.
/// - `form:lens` (0; 0 to 4096): a second bead on the thin axis's far face.
pub(super) fn point(f: &mut Frame<'_>) {
    let bead = f.gene("form:bead", GENE_UNIT, 1024, GENE_UNIT);
    let r = [0, 1, 2].map(|rank| frac(f.half(rank), bead));
    f.ellipsoid([0; 3], r, MATERIAL_SENSOR, DOMAIN_CORE);
    f.joint(MATERIAL_SENSOR);
    let lens = f.gene("form:lens", 0, 0, GENE_UNIT);
    if lens > 0 {
        let r = (ease(THIN, f.half(2), lens, GENE_UNIT) / 2).max(THIN);
        f.ball([0, 0, f.reach(2, r)], r, MATERIAL_EDGE, DOMAIN_TRIM);
    }
}

/// A rod with two or more children: a trunk to the centre and forks from
/// it to the far face.
///
/// - `form:girth`: the trunk's radius, as a rod's.
/// - `form:forks` (2; 2 to 4): how many.
/// - `form:spread` (2048; 0 to 4096): how far their tips part across the
///   mid and thin axes.
pub(super) fn branch(f: &mut Frame<'_>) {
    let r0 = f.slim();
    let forks = f.gene("form:forks", 2, 2, 4) as usize;
    let spread = f.gene("form:spread", 2048, 0, GENE_UNIT);
    f.cone(
        [-f.reach(0, r0), 0, 0],
        [0; 3],
        r0,
        r0,
        MATERIAL_LIMB,
        DOMAIN_CORE,
    );
    f.joint(MATERIAL_LIMB);
    let phase = f.draw("fork:phase", 0, 2) as usize * 4;
    let (far, m, t) = (f.reach(0, THIN), f.reach(1, THIN), f.reach(2, THIN));
    for i in 0..forks {
        let (c, s) = turn16(i * 16 / forks + phase);
        let tip = [far, frac(frac(c, spread), m), frac(frac(s, spread), t)];
        f.cone([0; 3], tip, r0, THIN, MATERIAL_LIMB, DOMAIN_FEATURE);
    }
}

/// A point between a parent and a child: the ball the two turn about.
pub(super) fn joint(f: &mut Frame<'_>) {
    let r = [0, 1, 2].map(|rank| f.half(rank));
    f.ellipsoid([0; 3], r, MATERIAL_JOINT, DOMAIN_CORE);
    f.joint(MATERIAL_JOINT);
}

/// A tube: a wall of facets about the long axis, open at both ends, eight
/// sides under four voxels of mid half-extent and sixteen from there. A
/// tube too slim for a bore fills.
///
/// - `form:wall` (1024; 512 to 4096): the wall against the thin
///   half-extent.
pub(super) fn tube(f: &mut Frame<'_>) {
    let thick = wall(f);
    let w = thick / 2;
    let (l, rm, rt) = (f.reach(0, w), f.reach(1, w), f.reach(2, w));
    let sides = if f.half(1) < 4 * MOTION_SCALE { 8 } else { 16 };
    let step = 16 / sides;
    for i in 0..sides {
        let (c0, s0) = turn16(i * step);
        let (c1, s1) = turn16((i + 1) * step);
        let (a, b) = ([frac(c0, rm), frac(s0, rt)], [frac(c1, rm), frac(s1, rt)]);
        let p = |long: i64, at: [i64; 2]| [long, at[0], at[1]];
        f.plate(
            [p(-l, a), p(-l, b), p(l, b)],
            thick,
            MATERIAL_PLATE,
            DOMAIN_CORE,
        );
        f.plate(
            [p(-l, a), p(l, b), p(l, a)],
            thick,
            MATERIAL_PLATE,
            DOMAIN_CORE,
        );
    }
}

/// A shell: a hollow wall about the centre, each octant three facets from
/// its axis tips to the point of the ellipsoid between them.
///
/// - `form:wall`: as a tube's.
/// - `form:open` (flag): the far half along the long axis left off, a cup.
pub(super) fn shell(f: &mut Frame<'_>) {
    // 1/√3 at 1/GENE_UNIT: the ellipsoid's point on an octant's diagonal.
    const DIAGONAL: i64 = 2365;
    let thick = wall(f);
    let w = thick / 2;
    let tip = [f.reach(0, w), f.reach(1, w), f.reach(2, w)];
    let open = f.gene("form:open", 0, 0, 1) != 0;
    for octant in 0..8 {
        let sign = [0, 1, 2].map(|k| if octant >> k & 1 == 0 { 1 } else { -1 });
        if open && sign[0] > 0 {
            continue;
        }
        let corner = |k: usize| {
            let mut p = [0; 3];
            p[k] = sign[k] * tip[k];
            p
        };
        let centre = [0, 1, 2].map(|k| sign[k] * frac(tip[k], DIAGONAL));
        for k in 0..3 {
            f.plate(
                [corner(k), corner((k + 1) % 3), centre],
                thick,
                MATERIAL_PLATE,
                DOMAIN_CORE,
            );
        }
    }
}
