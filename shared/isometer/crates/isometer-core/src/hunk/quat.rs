use serde::{Deserialize, Serialize};

use crate::guarded::{div_round, shr_round};

pub const ONE: i64 = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Quat {
    pub w: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Quat {
    pub const IDENTITY: Self = Self {
        w: ONE as i32,
        x: 0,
        y: 0,
        z: 0,
    };

    pub fn parts(self) -> [i64; 4] {
        [self.w, self.x, self.y, self.z].map(i64::from)
    }

    fn from_parts(c: [i64; 4]) -> Option<Self> {
        let [w, x, y, z] = c.map(i32::try_from);
        Some(Self {
            w: w.ok()?,
            x: x.ok()?,
            y: y.ok()?,
            z: z.ok()?,
        })
    }

    pub fn canonical(self) -> Self {
        let lead = [self.w, self.x, self.y, self.z]
            .into_iter()
            .find(|c| *c != 0);
        match lead {
            Some(c) if c < 0 => Self {
                w: self.w.saturating_neg(),
                x: self.x.saturating_neg(),
                y: self.y.saturating_neg(),
                z: self.z.saturating_neg(),
            },
            _ => self,
        }
    }

    pub fn is_canonical(self) -> bool {
        self.canonical() == self
    }

    pub fn normalized(c: [i64; 4]) -> Option<Self> {
        let sum: u128 = c.iter().map(|v| i128::from(*v).unsigned_abs().pow(2)).sum();
        let n = sum.isqrt();
        if n == 0 {
            return None;
        }
        let n = i128::try_from(n).ok()?;
        let scaled = c.map(|v| div_round(i128::from(v) << 30, n));
        Self::from_parts(scaled.map(|v| i64::try_from(v).unwrap_or(i64::MAX))).map(Self::canonical)
    }

    pub fn compose(self, inner: Self) -> Self {
        let [aw, ax, ay, az] = self.parts().map(i128::from);
        let [bw, bx, by, bz] = inner.parts().map(i128::from);
        let product = [
            aw * bw - ax * bx - ay * by - az * bz,
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
        ];
        let shifted = product.map(|v| i64::try_from(shr_round(v, 30)).unwrap_or(i64::MAX));
        Self::normalized(shifted).unwrap_or(Self::IDENTITY)
    }

    pub fn conjugate(self) -> Self {
        Self {
            w: self.w,
            x: self.x.saturating_neg(),
            y: self.y.saturating_neg(),
            z: self.z.saturating_neg(),
        }
        .canonical()
    }

    pub fn dot(self, other: Self) -> i128 {
        let (a, b) = (self.parts(), other.parts());
        (0..4).map(|k| i128::from(a[k]) * i128::from(b[k])).sum()
    }

    pub fn matrix(self) -> [[i64; 3]; 3] {
        let [w, x, y, z] = self.parts().map(i128::from);
        let q = |v: i128| shr_round(v, 30) as i64;
        [
            [
                q(w * w + x * x - y * y - z * z),
                q(2 * (x * y - w * z)),
                q(2 * (x * z + w * y)),
            ],
            [
                q(2 * (x * y + w * z)),
                q(w * w - x * x + y * y - z * z),
                q(2 * (y * z - w * x)),
            ],
            [
                q(2 * (x * z - w * y)),
                q(2 * (y * z + w * x)),
                q(w * w - x * x - y * y + z * z),
            ],
        ]
    }

    pub fn rotate(self, v: [i64; 3]) -> Option<[i64; 3]> {
        let m = self.matrix();
        let row = |r: [i64; 3]| -> Option<i64> {
            let sum: i128 = (0..3).map(|k| i128::from(r[k]) * i128::from(v[k])).sum();
            i64::try_from(div_round(sum, i128::from(ONE))).ok()
        };
        Some([row(m[0])?, row(m[1])?, row(m[2])?])
    }
}
