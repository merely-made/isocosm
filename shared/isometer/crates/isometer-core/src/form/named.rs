use super::*;

fn membrane(f: &Frame<'_>) -> i64 {
    let share = f.gene("form:thickness", 1024, 512, GENE_UNIT);
    (2 * frac(f.half(2), share)).max(2 * THIN)
}

fn spar(f: &Frame<'_>) -> i64 {
    let girth = f.gene("form:girth", GENE_UNIT, 1024, GENE_UNIT);
    frac(f.half(2), girth).max(THIN)
}

fn paired(f: &Frame<'_>) -> i64 {
    let girth = f.gene("form:girth", GENE_UNIT, 1024, GENE_UNIT);
    frac((f.half(1) / 2).min(f.half(2)), girth).max(THIN)
}

pub(super) fn snout(f: &mut Frame<'_>) {
    let r0 = f.slim();
    let taper = f.gene("form:taper", 2048, 0, 3584);
    let r1 = frac(r0, GENE_UNIT - taper).max(THIN);
    let length = f.gene("form:snout.length", GENE_UNIT, 1024, GENE_UNIT);
    let droop = f.gene("form:snout.droop", 0, -2048, 2048);
    let back = [-f.reach(0, r0), 0, 0];
    let front = ease(back[0], f.reach(0, r1), length, GENE_UNIT);
    let tip = [front, -frac(droop, f.reach(1, r1)), 0];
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
