//! Areas into shapes on the lattice. Feet become cells by the lattice's
//! cells a square and the edition's feet a square; spheres and cylinders
//! stand on a grid corner, cones and lines take the lattice's squares (the
//! templates `isocosm_core::lattice` draws), each square a box from the
//! caster's floor.

use super::{Aim, Area, At, Instancing};
use isocosm_core::lattice::{Spot, Square, cone, line};
use isometer_space::Shape;

/// Cells in `feet`, at least one when `feet` is not zero.
pub(super) fn cells(ctx: &Instancing, feet: u32) -> i64 {
    let per_square = i64::from(ctx.lattice.cells_per_square.max(1));
    let n = i64::from(feet) * per_square / i64::from(ctx.edition.feet_per_square().max(1));
    if feet > 0 { n.max(1) } else { 0 }
}

/// Cells in `inches`, at least one.
fn cells_in(ctx: &Instancing, inches: u32) -> i64 {
    let per_square = i64::from(ctx.lattice.cells_per_square.max(1));
    (i64::from(inches) * per_square / (12 * i64::from(ctx.edition.feet_per_square().max(1)))).max(1)
}

/// A spot's low grid corner, at its floor.
pub(super) fn corner(ctx: &Instancing, s: Spot) -> [i64; 3] {
    let [[x0, _], [z0, _]] = ctx.lattice.columns(s.square);
    [x0, s.floor, z0]
}

/// The signs of the step from one square toward another.
fn toward(from: Square, to: Square) -> [i64; 2] {
    [
        (i64::from(to.col) - i64::from(from.col)).signum(),
        (i64::from(to.row) - i64::from(from.row)).signum(),
    ]
}

fn boxed(lo: [i64; 3], hi: [i64; 3]) -> Shape {
    Shape::Box { min: lo, max: hi }
}

fn columns(ctx: &Instancing, s: Square, floor: i64, height: i64) -> Shape {
    let [[x0, x1], [z0, z1]] = ctx.lattice.columns(s);
    boxed([x0, floor, z0], [x1, floor + height.max(1), z1])
}

/// The shapes `area` covers standing at `anchor`.
pub(super) fn shapes(
    ctx: &Instancing,
    area: &Area,
    at: At,
    aim: &Aim,
    anchor: Spot,
) -> Result<Vec<Shape>, String> {
    let side = i64::from(ctx.lattice.cells_per_square.max(1));
    let p = corner(ctx, anchor);
    let dir = toward(aim.from.square, aim.to.square);
    Ok(match area {
        Area::Target => vec![columns(ctx, anchor.square, anchor.floor, side)],
        Area::Sphere { radius } => vec![Shape::Sphere {
            centre: p,
            radius: cells(ctx, *radius) as u64,
        }],
        Area::Cylinder { radius, height } => vec![Shape::Wall {
            points: vec![p],
            thickness: 2 * cells(ctx, *radius) as u64,
            height: cells(ctx, *height) as u64,
        }],
        Area::Cube { side: s } => vec![cube(p, side, cells(ctx, *s), at, dir)],
        Area::Slab { side: s, depth_in } => {
            let (s, d) = (cells(ctx, *s), cells_in(ctx, *depth_in));
            vec![boxed([p[0], p[1] - d, p[2]], [p[0] + s, p[1], p[2] + s])]
        },
        Area::Cone { length } => {
            let d = ctx.edition.diagonals();
            let from = aim.from.square;
            let corner = [
                from.col + i32::from(dir[0] > 0),
                from.row + i32::from(dir[1] > 0),
            ];
            let (num, den) = ctx.edition.cone_spread();
            let height = cells(ctx, *length) * i64::from(num) / i64::from(den.max(1));
            let squares = u64::from(*length / ctx.edition.feet_per_square().max(1));
            cone(corner, facing(dir), squares, (num, den), d)
                .into_iter()
                .map(|s| columns(ctx, s, aim.from.floor, height))
                .collect()
        },
        Area::Line { length, width } => {
            let squares = u64::from(*length / ctx.edition.feet_per_square().max(1));
            line(
                aim.from.square,
                aim.to.square,
                squares,
                ctx.edition.diagonals(),
            )
            .into_iter()
            .map(|s| columns(ctx, s, aim.from.floor, cells(ctx, *width)))
            .collect()
        },
        Area::Wall {
            length,
            height,
            thickness_in,
        } => vec![wall(
            ctx,
            aim,
            p,
            dir,
            cells(ctx, *length),
            cells(ctx, *height),
            cells_in(ctx, *thickness_in),
        )],
        Area::Panels {
            count,
            side: s,
            thickness_in,
        } => vec![wall(
            ctx,
            aim,
            p,
            dir,
            cells(ctx, count.saturating_mul(*s)),
            cells(ctx, *s),
            cells_in(ctx, *thickness_in),
        )],
        Area::Passage {
            width,
            height,
            depth,
        } => vec![passage(ctx, p, dir, [*width, *height, *depth])],
        Area::Shell { side: s, floor } => shell(p, side, cells(ctx, *s), *floor),
        Area::Drawn { side: s } => {
            let shape = aim.drawn.clone().ok_or("this effect needs a drawn shape")?;
            let [lo, hi] = extent(&shape)
                .ok_or("a drawn shape is a sphere, box, route, oriented box or wall")?;
            if (0..3).any(|k| hi[k] - lo[k] > cells(ctx, *s)) {
                return Err("the drawn shape is larger than the effect allows".into());
            }
            vec![shape]
        },
    })
}

/// A cube of `s` cells from `p`, or from the caster's face toward the aim,
/// centred across where the aim is square on.
fn cube(p: [i64; 3], side: i64, s: i64, at: At, dir: [i64; 2]) -> Shape {
    let lo = match at {
        At::Point => p,
        At::Caster => {
            let along = |k: usize, d: i64| match d {
                1 => p[k] + side,
                -1 => p[k] - s,
                _ => p[k] + side / 2 - s / 2,
            };
            [along(0, dir[0]), p[1], along(2, dir[1])]
        },
    };
    boxed(lo, lo.map(|c| c + s))
}

/// A passage `[width, height, depth]` in feet from `p` along the larger
/// step's axis, away from the caster.
fn passage(
    ctx: &Instancing,
    p: [i64; 3],
    dir: [i64; 2],
    [width, height, depth]: [u32; 3],
) -> Shape {
    let side = i64::from(ctx.lattice.cells_per_square.max(1));
    let (w, h, d) = (cells(ctx, width), cells(ctx, height), cells(ctx, depth));
    let (k, j, sign) = if dir[0].abs() >= dir[1].abs() {
        (0, 2, dir[0])
    } else {
        (2, 0, dir[1])
    };
    let sign = if sign == 0 { 1 } else { sign };
    let mut lo = p;
    let mut hi = p;
    lo[k] = if sign > 0 { p[k] } else { p[k] + side - d };
    hi[k] = lo[k] + d;
    lo[j] = p[j] + side / 2 - w / 2;
    hi[j] = lo[j] + w;
    hi[1] = p[1] + h;
    boxed(lo, hi)
}

/// The faces, one cell thick, of a cube of `s` cells centred on the square
/// at `p`; the floor only when `floor`.
fn shell(p: [i64; 3], side: i64, s: i64, floor: bool) -> Vec<Shape> {
    let lo = [p[0] + side / 2 - s / 2, p[1], p[2] + side / 2 - s / 2];
    let hi = lo.map(|c| c + s);
    let face = |k: usize, at: i64| {
        let (mut a, mut b) = (lo, hi);
        a[k] = at;
        b[k] = at + 1;
        boxed(a, b)
    };
    let mut faces = vec![
        face(0, lo[0]),
        face(0, hi[0] - 1),
        face(2, lo[2]),
        face(2, hi[2] - 1),
        face(1, hi[1] - 1),
    ];
    if floor {
        faces.push(face(1, lo[1]));
    }
    faces
}

/// A wall along the aim's further points when it has them, else `length`
/// across the aim's facing from `p`.
fn wall(
    ctx: &Instancing,
    aim: &Aim,
    p: [i64; 3],
    dir: [i64; 2],
    length: i64,
    height: i64,
    thickness: i64,
) -> Shape {
    let points = if aim.points.is_empty() {
        // Across the facing: the facing turned a quarter.
        let across = if dir == [0, 0] {
            [0, 1]
        } else {
            [-dir[1], dir[0]]
        };
        // On a diagonal each axis takes the length over the square root of two.
        let run = if across[0] != 0 && across[1] != 0 {
            length * 7_071 / 10_000
        } else {
            length
        };
        vec![p, [p[0] + across[0] * run, p[1], p[2] + across[1] * run]]
    } else {
        std::iter::once(p)
            .chain(aim.points.iter().map(|s| corner(ctx, *s)))
            .collect()
    };
    Shape::Wall {
        points,
        thickness: thickness as u64,
        height: height as u64,
    }
}

fn facing(dir: [i64; 2]) -> isocosm_core::lattice::Facing8 {
    use isocosm_core::lattice::Facing8::*;
    match dir {
        [1, 1] => PlusXPlusZ,
        [0, 1] => PlusZ,
        [-1, 1] => MinusXPlusZ,
        [-1, 0] => MinusX,
        [-1, -1] => MinusXMinusZ,
        [0, -1] => MinusZ,
        [1, -1] => PlusXMinusZ,
        _ => PlusX,
    }
}

/// A drawn shape's cells, `[lo, hi)`; `None` for content.
fn extent(s: &Shape) -> Option<[[i64; 3]; 2]> {
    let around = |p: [i64; 3], r: i64| [p.map(|c| c - r), p.map(|c| c + r + 1)];
    let hull = |points: &[[i64; 3]], r: i64, up: i64| {
        let first = *points.first()?;
        let mut lo = first;
        let mut hi = first;
        for q in points {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        Some([
            [lo[0] - r, lo[1] - if up > 0 { 0 } else { r }, lo[2] - r],
            [hi[0] + r + 1, hi[1] + up.max(r) + 1, hi[2] + r + 1],
        ])
    };
    match s {
        Shape::Sphere { centre, radius } => Some(around(*centre, *radius as i64)),
        Shape::Box { min, max } => Some([*min, *max]),
        Shape::Route { points, radius } => hull(points, *radius as i64, 0),
        Shape::Wall {
            points,
            thickness,
            height,
        } => hull(points, thickness.div_ceil(2) as i64, *height as i64),
        Shape::OrientedBox { centre, half, .. } => {
            // The halves' sum bounds the turned box's half-diagonal.
            let r = half.iter().sum::<u64>() as i64;
            Some([
                centre.map(|c| (c - r).div_euclid(2) - 1),
                centre.map(|c| (c + r).div_euclid(2) + 2),
            ])
        },
        Shape::Content { .. } => None,
    }
}
