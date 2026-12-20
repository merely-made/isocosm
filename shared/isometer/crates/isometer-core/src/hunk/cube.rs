use serde::{Deserialize, Serialize};

use super::quat::Quat;
use crate::Yaw;
use crate::guarded::isqrt_round;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct CubeRotation(u8);

#[derive(Clone, Copy)]
struct Signed {
    perm: [u8; 3],
    sign: [i8; 3],
}

const PERMS: [[u8; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];
const PARITY: [i8; 6] = [1, -1, -1, 1, 1, -1];

const TABLE: [Signed; 24] = {
    let mut out = [Signed {
        perm: [0, 1, 2],
        sign: [1, 1, 1],
    }; 24];
    let (mut p, mut n) = (0, 0);
    while p < 6 {
        let mut bits = 0;
        while bits < 8 {
            let sign = [
                if bits & 1 == 0 { 1 } else { -1 },
                if bits & 2 == 0 { 1 } else { -1 },
                if bits & 4 == 0 { 1 } else { -1 },
            ];
            if PARITY[p] * sign[0] * sign[1] * sign[2] == 1 {
                out[n] = Signed {
                    perm: PERMS[p],
                    sign,
                };
                n += 1;
            }
            bits += 1;
        }
        p += 1;
    }
    out
};

impl CubeRotation {
    pub const COUNT: u8 = 24;
    pub const IDENTITY: Self = Self(0);

    pub const fn new(index: u8) -> Option<Self> {
        if index < Self::COUNT {
            Some(Self(index))
        } else {
            None
        }
    }

    pub const fn index(self) -> u8 {
        self.0
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..Self::COUNT).map(Self)
    }

    fn signed(self) -> Signed {
        TABLE[usize::from(self.0 % Self::COUNT)]
    }

    pub fn matrix(self) -> [[i8; 3]; 3] {
        let s = self.signed();
        let mut m = [[0; 3]; 3];
        for (row, out) in m.iter_mut().enumerate() {
            out[usize::from(s.perm[row])] = s.sign[row];
        }
        m
    }

    pub fn from_matrix(m: [[i8; 3]; 3]) -> Option<Self> {
        Self::all().find(|r| r.matrix() == m)
    }

    pub fn apply(self, v: [i64; 3]) -> [i64; 3] {
        let s = self.signed();
        [0, 1, 2].map(|k| i64::from(s.sign[k]) * v[usize::from(s.perm[k])])
    }

    pub fn cell(self, v: [i64; 3]) -> [i64; 3] {
        self.apply(v.map(|c| 2 * c + 1)).map(|c| (c - 1) / 2)
    }

    pub fn compose(self, inner: Self) -> Self {
        let (a, b) = (self.matrix(), inner.matrix());
        let mut m = [[0i8; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, out) in row.iter_mut().enumerate() {
                *out = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        Self::from_matrix(m).expect("the cube rotations close under composition")
    }

    pub fn inverse(self) -> Self {
        let m = self.matrix();
        Self::from_matrix([0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i])))
            .expect("a cube rotation's transpose is a cube rotation")
    }

    pub fn from_yaw(yaw: Yaw) -> Self {
        let col = |j: usize| {
            let mut e = [0; 3];
            e[j] = 1;
            yaw.rotate(e)
        };
        let cols = [col(0), col(1), col(2)];
        let m = [0, 1, 2].map(|i| [0, 1, 2].map(|j| cols[j][i] as i8));
        Self::from_matrix(m).expect("a quarter turn is a cube rotation")
    }

    pub fn quat(self) -> Quat {
        let m = self.matrix().map(|row| row.map(i64::from));
        let trace = m[0][0] + m[1][1] + m[2][2];
        let size = |n: i64| isqrt_round((n.max(0) as u128) << 58) as i64;
        let mag = [
            size(1 + trace),
            size(1 + m[0][0] - m[1][1] - m[2][2]),
            size(1 - m[0][0] + m[1][1] - m[2][2]),
            size(1 - m[0][0] - m[1][1] + m[2][2]),
        ];
        let sign = |v: i64| if v < 0 { -1 } else { 1 };
        let [w, x, y, z] = mag;
        let q = if w != 0 {
            [
                w,
                x * sign(m[2][1] - m[1][2]),
                y * sign(m[0][2] - m[2][0]),
                z * sign(m[1][0] - m[0][1]),
            ]
        } else if x != 0 {
            [
                0,
                x,
                y * sign(m[0][1] + m[1][0]),
                z * sign(m[0][2] + m[2][0]),
            ]
        } else {
            [0, 0, y, z * sign(m[1][2] + m[2][1])]
        };
        Quat {
            w: q[0] as i32,
            x: q[1] as i32,
            y: q[2] as i32,
            z: q[3] as i32,
        }
        .canonical()
    }

    pub fn nearest(q: Quat) -> Self {
        let mut best = (Self::IDENTITY, 0u128);
        for r in Self::all() {
            let d = r.quat().dot(q).unsigned_abs();
            if d > best.1 {
                best = (r, d);
            }
        }
        best.0
    }
}
