use super::*;

pub(super) fn narrow(point: [i128; 3]) -> Result<[i64; 3]> {
    let [x, y, z] =
        point.map(|v| i64::try_from(v).map_err(|_| "edit coordinate overflow".to_owned()));
    Ok([x?, y?, z?])
}

pub(super) fn bounds(lo: [i128; 3], hi: [i128; 3]) -> Result<[[i64; 3]; 2]> {
    let (lo, hi) = (narrow(lo)?, narrow(hi)?);
    if (0..3).any(|k| hi[k].checked_sub(lo[k]).is_none()) {
        return Err("edit span overflow".into());
    }
    Ok([lo, hi])
}

fn path(points: &[[i64; 3]], lower: [u64; 3], upper: [u64; 3]) -> Result<[[i64; 3]; 2]> {
    if points.is_empty() || points.len() > ROUTE_POINTS {
        return Err("a route of no points or too many".into());
    }
    let mut lo = [i128::MAX; 3];
    let mut hi = [i128::MIN; 3];
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(i128::from(p[k]) - i128::from(lower[k]));
            hi[k] = hi[k].max(i128::from(p[k]) + i128::from(upper[k]));
        }
    }
    bounds(lo, hi)
}

impl Shape {
    pub fn extent<A: Atlas + ?Sized>(&self, a: &A) -> Result<[[i64; 3]; 2]> {
        self.extent_holding(a, None)
    }

    pub(crate) fn extent_holding<A: Atlas + ?Sized>(
        &self,
        a: &A,
        held: Option<&HunkContent>,
    ) -> Result<[[i64; 3]; 2]> {
        match self {
            Shape::Sphere { centre, radius } => path(&[*centre], [*radius; 3], [*radius; 3]),
            Shape::Box { min, max } => {
                if (0..3).any(|k| min[k] > max[k]) {
                    return Err("a box turned inside out".into());
                }
                bounds(min.map(i128::from), max.map(i128::from))
            },
            Shape::Route { points, radius } => path(points, [*radius; 3], [*radius; 3]),
            Shape::Content {
                content,
                at,
                rotation,
                flipped,
            } => {
                let body = match held {
                    Some(c) => c,
                    None => Self::resolve(a, content)?,
                };
                content::extent(body, *at, *rotation, *flipped)
            },
            Shape::OrientedBox {
                centre,
                half,
                orientation,
            } => oriented::extent(*centre, *half, *orientation),
            Shape::Wall {
                points,
                thickness,
                height,
            } => {
                let r = thickness.div_ceil(2);
                path(points, [r, 0, r], [r, *height, r])
            },
        }
    }
}
