mod content;
mod bounds;
#[cfg(test)]
mod bounds_tests;
mod oriented;
mod point;
mod replay;
mod shape;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tests_h2;

pub use replay::{Moved, reaching, tally};
pub(crate) use replay::{SiteRule, lift_edited, touched};
pub(crate) use content::cells as content_cells;
pub(crate) use point::inside;
#[cfg(test)]
pub(crate) use shape::runs;
pub(crate) use shape::written;

use crate::{Atlas, Border, Result};
use isometer_core::VolumeRef;
use isometer_core::hunk::{CubeRotation, HunkContent, Quat};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Carve,
    Fill(u8),
    Stamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Sphere { centre: [i64; 3], radius: u64 },
    Box { min: [i64; 3], max: [i64; 3] },
    Route { points: Vec<[i64; 3]>, radius: u64 },
    Content {
        content: VolumeRef,
        at: [i64; 3],
        rotation: CubeRotation,
        flipped: bool,
    },
    OrientedBox {
        centre: [i64; 3],
        half: [u64; 3],
        orientation: Quat,
    },
    Wall {
        points: Vec<[i64; 3]>,
        thickness: u64,
        height: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edit {
    pub op: Op,
    pub shape: Shape,
}

pub const ROUTE_POINTS: usize = 256;

impl Shape {
    pub(crate) fn held<'a, A: Atlas + ?Sized>(&self, a: &'a A) -> Result<Option<&'a HunkContent>> {
        match self {
            Shape::Content { content, .. } => Self::resolve(a, content).map(Some),
            _ => Ok(None),
        }
    }

    pub(crate) fn resolve<'a, A: Atlas + ?Sized>(
        a: &'a A,
        content: &VolumeRef,
    ) -> Result<&'a HunkContent> {
        a.content(*content)
            .ok_or_else(|| "an edit by content the site does not hold".into())
    }

    pub fn across(&self, border: Border, side: u64) -> Result<Shape> {
        let axes = linear(border, 1);
        let shift = across([0; 3], border, 1);
        let transform = |p: [i64; 3], scale: i128| {
            bounds::narrow([0, 1, 2].map(|i| {
                let v: i128 = (0..3).map(|j| i128::from(axes[i][j]) * i128::from(p[j])).sum();
                v + i128::from(shift[i]) * i128::from(side) * scale
            }))
        };
        let map = |p| transform(p, 1);
        Ok(match self {
            Shape::Sphere { centre, radius } => Shape::Sphere {
                centre: map(*centre)?,
                radius: *radius,
            },
            Shape::Box { min, max } => {
                let (a, b) = (map(*min)?, map(*max)?);
                Shape::Box {
                    min: [0, 1, 2].map(|k| a[k].min(b[k])),
                    max: [0, 1, 2].map(|k| a[k].max(b[k])),
                }
            },
            Shape::Route { points, radius } => Shape::Route {
                points: points.iter().copied().map(map).collect::<Result<_>>()?,
                radius: *radius,
            },
            Shape::Content {
                content,
                at,
                rotation,
                flipped,
            } => {
                let (rotation, flipped) = oriented::turn(axes, *rotation, *flipped);
                Shape::Content {
                    content: *content,
                    at: map(*at)?,
                    rotation,
                    flipped,
                }
            },
            Shape::OrientedBox {
                centre,
                half,
                orientation,
            } => {
                Shape::OrientedBox {
                    centre: transform(*centre, 2)?,
                    half: *half,
                    orientation: oriented::turn_quat(axes, *orientation),
                }
            },
            Shape::Wall {
                points,
                thickness,
                height,
            } => Shape::Wall {
                points: points.iter().copied().map(map).collect::<Result<_>>()?,
                thickness: *thickness,
                height: *height,
            },
        })
    }
}

impl Edit {
    pub fn check<A: Atlas + ?Sized>(&self, a: &A) -> Result<()> {
        let footprint = a.footprint();
        if footprint.sides != 4 {
            return Err("edits need square footprints".into());
        }
        if self.op == Op::Stamp && !matches!(self.shape, Shape::Content { .. }) {
            return Err("a stamp of anything but content".into());
        }
        if let Shape::OrientedBox { orientation, .. } = &self.shape
            && !oriented::unit(*orientation)
        {
            return Err("an oriented box whose quat is not a canonical unit".into());
        }
        if let Shape::Content { content, .. } = &self.shape {
            Shape::resolve(a, content)?
                .check(u32::MAX)
                .map_err(|e| format!("content that does not hold together: {e:?}"))?;
        }
        let [lo, hi] = self.shape.extent(a)?;
        if (0..3).any(|k| hi[k].abs_diff(lo[k]) >= footprint.side) {
            return Err("an edit spanning a whole site side".into());
        }
        Ok(())
    }

    pub fn across(&self, border: Border, side: u64) -> Result<Edit> {
        Ok(Edit {
            op: self.op,
            shape: self.shape.across(border, side)?,
        })
    }
}

pub(crate) fn linear(border: Border, side: u64) -> [[i8; 3]; 3] {
    let side = side as i64;
    let o = across([0; 3], border, side);
    let mut m = [[0i8; 3]; 3];
    for col in 0..3 {
        let mut e = [0; 3];
        e[col] = 1;
        let p = across(e, border, side);
        for row in 0..3 {
            m[row][col] = (p[row] - o[row]) as i8;
        }
    }
    m
}

pub(crate) fn frame(k: u8, side: i64) -> ([i64; 2], [i64; 2], [i64; 2]) {
    match k % 4 {
        0 => ([0, 0], [1, 0], [0, 1]),
        1 => ([side, 0], [0, 1], [-1, 0]),
        2 => ([side, side], [-1, 0], [0, -1]),
        _ => ([0, side], [0, -1], [1, 0]),
    }
}

pub(crate) fn across(p: [i64; 3], border: Border, side: i64) -> [i64; 3] {
    let (c, d, n) = frame(border.side, side);
    let rel = [p[0] - c[0], p[2] - c[1]];
    let t = rel[0] * d[0] + rel[1] * d[1];
    let u = rel[0] * n[0] + rel[1] * n[1];
    let t = if border.flipped { t } else { side - t };
    let (c, d, n) = frame(border.enters, side);
    [c[0] + t * d[0] - u * n[0], p[1], c[1] + t * d[1] - u * n[1]]
}
