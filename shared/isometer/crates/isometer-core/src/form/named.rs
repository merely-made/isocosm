// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The named blocks, written from procedural-pixel-creatures' design (case
//! 1263; brief §5.1): snout, jaw, ear, horn, wing, fin, crest and pincer.
//! A part takes one by declaring its name. Coordinates are `(long, mid,
//! thin)` at 1/`GENE_UNIT` of each half-extent: a block runs from the near
//! face of the long axis to the far one and rises toward the mid axis's
//! far face. The genes each reads are listed on it, with the default and
//! the range it clamps to.

use super::*;

/// A membrane's thickness from `form:thickness` (1024; 512 to 4096), a
/// share of the thin half-extent, never under two thin radii.
fn membrane(f: &Frame<'_>) -> i64 {
    let share = f.gene("form:thickness", 1024, 512, GENE_UNIT);
    (2 * frac(f.half(2), share)).max(2 * THIN)
}

/// A spar's radius: the thin half-extent scaled by `form:girth`.
fn spar(f: &Frame<'_>) -> i64 {
    let girth = f.gene("form:girth", GENE_UNIT, 1024, GENE_UNIT);
    frac(f.half(2), girth).max(THIN)
}

/// One of a stacked pair's radius: half the mid half-extent or the thin
/// one, whichever is less, scaled by `form:girth`.
fn paired(f: &Frame<'_>) -> i64 {
    let girth = f.gene("form:girth", GENE_UNIT, 1024, GENE_UNIT);
    frac((f.half(1) / 2).min(f.half(2)), girth).max(THIN)
}

/// A snout: a cone narrowing to a nose bead.
///
/// - `form:girth`, and `form:taper` (2048; 0 to 3584).
/// - `form:snout.length` (4096; 1024 to 4096): how far along the long axis
///   it reaches.
/// - `form:snout.droop` (0; −2048 to 2048): the nose drawn toward the mid
///   axis's near face.
pub(super) fn snout(f: &mut Frame<'_>) {
    let r0 = f.slim();
    let taper = f.gene("form:taper", 2048, 0, 3584);
    let r1 = frac(r0, GENE_UNIT - taper).max(THIN);
    let length = f.gene("form:snout.length", GENE_UNIT, 1024, GENE_UNIT);
    let droop = f.gene("form:snout.droop", 0, -2048, 2048);
    let back = [-f.reach(0, r0), 0, 0];
    let front = ease(back[0], f.reach(0, r1), length, GENE_UNIT);
    let tip = [front, -frac(droop, f.reach(1, r1)), 0];
    // The cone stops short of the nose so the bead leads its own voxels.
    let neck = mix(back, tip, 7, 8);
    f.cone(
        back,
        neck,
        r0,
        ease(r0, r1, 7, 8),
        MATERIAL_BODY,
        DOMAIN_CORE,
    );
    f.joint(MATERIAL_BODY);
    f.ball(tip, r1, MATERIAL_SENSOR, DOMAIN_FEATURE);
}

/// A jaw: two cones from one hinge, parting across the mid axis.
///
/// - `form:girth`, and `form:taper` (1024; 0 to 3584).
/// - `form:jaw.gape` (2048; 0 to 4096): how far the tips part.
/// - `form:jaw.teeth` (0; 0 to 8): beads along the lower jaw's upper side.
pub(super) fn jaw(f: &mut Frame<'_>) {
    let r0 = paired(f);
    let taper = f.gene("form:taper", 1024, 0, 3584);
    let r1 = frac(r0, GENE_UNIT - taper).max(THIN);
    let gape = f.gene("form:jaw.gape", 2048, 0, GENE_UNIT);
    let hinge = [-f.reach(0, r0), 0, 0];
    let (front, g) = (f.reach(0, r1), frac(gape, f.reach(1, r1)));
    let (upper, lower) = ([front, g, 0], [front, -g, 0]);
    f.cone(hinge, upper, r0, r1, MATERIAL_BODY, DOMAIN_CORE);
    f.cone(hinge, lower, r0, r1, MATERIAL_BODY, DOMAIN_FEATURE);
    f.joint(MATERIAL_BODY);
    let teeth = f.gene("form:jaw.teeth", 0, 0, 8);
    for i in 0..teeth {
        let mut at = mix(hinge, lower, i + 1, teeth + 1);
        at[1] += f.inset(1, ease(r0, r1, i + 1, teeth + 1));
        f.ball(at, THIN, MATERIAL_EDGE, DOMAIN_TRIM);
    }
}

/// An ear: a triangle from a base on the near face to a tip, rimmed.
///
/// - `form:thickness`: the membrane's.
/// - `form:ear.width` (3072; 1024 to 4096): the base across the mid axis.
/// - `form:ear.point` (0; −4096 to 4096): the tip's place across the mid
///   axis.
/// - `form:ear.fold` (0; −4096 to 4096): the tip curled along the thin
///   axis.
pub(super) fn ear(f: &mut Frame<'_>) {
    let thick = membrane(f);
    let w = thick / 2;
    let width = f.gene("form:ear.width", 3072, 1024, GENE_UNIT);
    let point = f.gene("form:ear.point", 0, -GENE_UNIT, GENE_UNIT);
    let fold = f.gene("form:ear.fold", 0, -GENE_UNIT, GENE_UNIT);
    let (l, m, t) = (f.reach(0, w), f.reach(1, w), f.reach(2, w));
    let base = frac(width, m);
    let (a, b) = ([-l, -base, 0], [-l, base, 0]);
    let tip = [l, frac(point, m), frac(fold, t)];
    f.plate([a, b, tip], thick, MATERIAL_PLATE, DOMAIN_CORE);
    f.cone(a, tip, THIN, THIN, MATERIAL_EDGE, DOMAIN_TRIM);
    f.cone(b, tip, THIN, THIN, MATERIAL_EDGE, DOMAIN_TRIM);
    f.joint(MATERIAL_PLATE);
}

/// A horn: a chain of cones narrowing along a curl through the centre.
///
/// - `form:girth`: the base's radius.
/// - `form:horn.segments` (3; 2 to 6): how many cones.
/// - `form:horn.curl` (1024; −4096 to 4096): how far the curve leaves the
///   long axis, a quarter of it before the centre and the rest past it.
pub(super) fn horn(f: &mut Frame<'_>) {
    let r0 = f.slim();
    let n = f.gene("form:horn.segments", 3, 2, 6);
    let curl = f.gene("form:horn.curl", 1024, -GENE_UNIT, GENE_UNIT);
    let (back, front) = (-f.reach(0, r0), f.reach(0, THIN));
    let sweep = frac(curl, f.reach(1, THIN));
    let node = |i: i64| {
        let mid = div_round(
            i128::from(sweep) * i128::from(4 * i * i - n * n),
            i128::from(4 * n * n),
        ) as i64;
        ([ease(back, front, i, n), mid, 0], ease(r0, THIN, i, n))
    };
    for i in 0..n {
        let ((a, ra), (b, rb)) = (node(i), node(i + 1));
        let domain = if i + 1 == n { DOMAIN_TRIM } else { DOMAIN_CORE };
        f.cone(a, b, ra, rb, MATERIAL_EDGE, domain);
    }
    f.joint(MATERIAL_EDGE);
}

/// A wing: spars fanned from a shoulder on the near face's far corner,
/// with membranes between them.
///
/// - `form:girth`: the spars' radius at the shoulder; `form:thickness`:
///   the membrane's.
/// - `form:wing.fingers` (3; 2 to 5): how many spars.
/// - `form:wing.sweep` (0; −2048 to 2048): where the last spar's tip sits
///   along the trailing edge, from under the shoulder to the far corner.
pub(super) fn wing(f: &mut Frame<'_>) {
    let (thick, r0) = (membrane(f), spar(f));
    let fingers = f.gene("form:wing.fingers", 3, 2, 5);
    let sweep = f.gene("form:wing.sweep", 0, -2048, 2048);
    let clear = r0.max(thick / 2);
    let (l, m) = (f.reach(0, clear), f.reach(1, clear));
    let root = [-l, m, 0];
    let (lead, trail) = ([l, m, 0], [ease(-l, l, sweep + 2048, GENE_UNIT), -m, 0]);
    let mut last = None;
    for i in 0..fingers {
        let tip = mix(lead, trail, i, fingers - 1);
        f.cone(root, tip, r0, THIN, MATERIAL_LIMB, DOMAIN_TRIM);
        if let Some(before) = last {
            f.plate([root, before, tip], thick, MATERIAL_PLATE, DOMAIN_CORE);
        }
        last = Some(tip);
    }
    f.joint(MATERIAL_PLATE);
}

/// A fin: a triangle standing on the mid axis's near face, its leading
/// edge a spar.
///
/// - `form:thickness`: the membrane's.
/// - `form:fin.sweep` (1024; −4096 to 4096): the apex's place along the
///   long axis.
/// - `form:fin.rays` (0; 0 to 6): spars from the base toward the apex.
pub(super) fn fin(f: &mut Frame<'_>) {
    let thick = membrane(f);
    let w = thick / 2;
    let sweep = f.gene("form:fin.sweep", 1024, -GENE_UNIT, GENE_UNIT);
    let (l, m) = (f.reach(0, w), f.reach(1, w));
    let (a, b) = ([-l, -m, 0], [l, -m, 0]);
    let apex = [frac(sweep, l), m, 0];
    f.plate([a, b, apex], thick, MATERIAL_PLATE, DOMAIN_CORE);
    f.cone(b, apex, THIN, THIN, MATERIAL_EDGE, DOMAIN_TRIM);
    let rays = f.gene("form:fin.rays", 0, 0, 6);
    for i in 0..rays {
        let base = mix(a, b, i + 1, rays + 1);
        f.cone(
            base,
            mix(base, apex, 3, 4),
            THIN,
            THIN,
            MATERIAL_EDGE,
            DOMAIN_TRIM,
        );
    }
    f.joint(MATERIAL_PLATE);
}

/// A crest: a ridge along the mid axis's near face with spikes rising from
/// it, tallest at the middle, and a stem from the ridge to the centre.
///
/// - `form:girth`: the ridge's radius.
/// - `form:crest.spikes` (3; 1 to 8): how many.
/// - `form:crest.height` (4096; 1024 to 4096): the tallest spike's rise.
/// - `form:crest.lean` (0; −2048 to 2048): tips pushed along the long
///   axis.
/// - `form:crest.web` (flag): membranes between neighbouring spikes.
pub(super) fn crest(f: &mut Frame<'_>) {
    let r0 = spar(f);
    let spikes = f.gene("form:crest.spikes", 3, 1, 8);
    let height = f.gene("form:crest.height", GENE_UNIT, 1024, GENE_UNIT);
    let lean = f.gene("form:crest.lean", 0, -2048, 2048);
    let web = f.gene("form:crest.web", 0, 0, 1) != 0;
    let (l, m, top) = (f.reach(0, r0), f.reach(1, r0), f.reach(1, THIN));
    f.cone([-l, -m, 0], [l, -m, 0], r0, r0, MATERIAL_BODY, DOMAIN_CORE);
    f.cone([0, -m, 0], [0; 3], r0, r0, MATERIAL_BODY, DOMAIN_CORE);
    f.joint(MATERIAL_BODY);
    let mut last: Option<([i64; 3], [i64; 3])> = None;
    for i in 0..spikes {
        let long = ease(-l, l, 2 * i + 1, 2 * spikes);
        let fall = GENE_UNIT - 2048 * (2 * i + 1 - spikes).abs() / spikes;
        let jitter = GENE_UNIT - f.draw("crest:spike", i as u64, 1025) as i64;
        let rise = frac(frac(height, fall), jitter);
        let base = [long, -m, 0];
        let tip = [
            (long + frac(lean, l)).clamp(-l, l),
            ease(-m, top, rise, GENE_UNIT),
            0,
        ];
        f.cone(base, tip, r0, THIN, MATERIAL_EDGE, DOMAIN_FEATURE);
        if web && let Some((b0, t0)) = last {
            f.plate([b0, t0, tip], 2 * THIN, MATERIAL_PLATE, DOMAIN_TRIM);
            f.plate([b0, tip, base], 2 * THIN, MATERIAL_PLATE, DOMAIN_TRIM);
        }
        last = Some((base, tip));
    }
}

/// A pincer: a palm over the near half and two claws from it, out across
/// the mid axis and back toward each other at the far face.
///
/// - `form:girth`: the claws' radius at the palm.
/// - `form:pincer.close` (2048; 0 to 4096): how nearly the tips meet.
/// - `form:pincer.hook` (1024; 0 to 4096): how late each claw turns in.
pub(super) fn pincer(f: &mut Frame<'_>) {
    let r0 = paired(f);
    let close = f.gene("form:pincer.close", 2048, 0, GENE_UNIT);
    let hook = f.gene("form:pincer.hook", 1024, 0, GENE_UNIT);
    let palm = [f.half(0) / 2, f.half(1), f.half(2)];
    f.ellipsoid([-2048, 0, 0], palm, MATERIAL_LIMB, DOMAIN_CORE);
    f.joint(MATERIAL_LIMB);
    let (l, m) = (f.reach(0, THIN), f.reach(1, r0));
    let gap = frac(GENE_UNIT - close, f.reach(1, THIN));
    let rm = (r0 + THIN) / 2;
    for side in [1, -1] {
        let root = [-1024, side * m / 2, 0];
        let elbow = [frac(l, 1024 + hook / 2), side * m, 0];
        let tip = [l, side * gap, 0];
        f.cone(root, elbow, r0, rm, MATERIAL_LIMB, DOMAIN_FEATURE);
        f.cone(elbow, tip, rm, THIN, MATERIAL_EDGE, DOMAIN_TRIM);
    }
}
