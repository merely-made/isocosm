//! Dress a figure in a finer frame than the pack's original 10 x 24 x 8.
//! Y is up, -Z is forward. Keep the item sockets and the floor at the same
//! fractions of the frame in both the live volume and the baked picture.
use crate::voxel::{Rgb, Voxels};
use isometer_core::{Role, form};
use serde::Deserialize;

mod articulated;
pub use articulated::articulate_dressed;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sculpt {
    Regular,
    Slight,
    Stocky,
    Goblin,
    Orc,
    Bones,
    Wolf,
    Tunic,
    Robe,
    Coat,
    Mail,
    Short,
    Long,
    Crop,
    Cap,
    Brim,
    Cowl,
    Helm,
}
use Sculpt::*;

const SKIN: u8 = 0;
const DYE: u8 = 1;
const LEG: u8 = 2;
const BOOT: u8 = 3;
const HAIR: u8 = 4;
const BELT: u8 = 5;
const INK: u8 = 6;
const STEEL: u8 = 7;
const HIDE: u8 = 8;
const WRAP: u8 = 9;
// The first 26 entries are the pack's swatches and its four equipment slots.
const SHADE: u8 = 26;
const LIGHT: u8 = 36;
const BRASS: u8 = 46;
const FLAX: u8 = 47;
const LINEN: u8 = 48;
const RUST: u8 = 49;
const BLUSH: u8 = 50;

fn dyes(p: &mut Vec<Rgb>) {
    p.resize(p.len().max(51), [0; 3]);
    for i in 0..10 {
        p[SHADE as usize + i] = p[i].map(|v| (u16::from(v) * 64 / 100) as u8);
        p[LIGHT as usize + i] = p[i].map(|v| (u16::from(v) * 3 / 4 + 60) as u8);
    }
    let [r, g, b] = p[0];
    p[46..51].copy_from_slice(&[
        [233, 174, 77],
        [188, 119, 45],
        [234, 213, 165],
        [126, 61, 33],
        [r, g.saturating_sub(30), b.saturating_sub(24)],
    ]);
}

pub fn dress(parts: &[Sculpt], palette: &mut Vec<Rgb>) -> Option<Voxels> {
    let cloth = *parts
        .iter()
        .find(|p| matches!(p, Tunic | Robe | Coat | Mail))?;
    let frame = parts
        .iter()
        .find(|p| matches!(p, Regular | Slight | Stocky | Goblin | Orc | Bones | Wolf))
        .copied()
        .unwrap_or(Regular);
    let hat = parts
        .iter()
        .find(|p| matches!(p, Short | Long | Crop | Cap | Brim | Cowl | Helm))
        .copied();
    dyes(palette);
    if frame == Wolf {
        return Some(wolf());
    }
    let mut f = Figure(Voxels::new(28, 48, 24));
    let width = match frame {
        Stocky | Orc => 1,
        Slight | Goblin | Bones => -1,
        _ => 0,
    };
    f.legs(width, frame);
    f.coat(width, cloth, frame);
    f.sleeves(width, cloth, frame);
    f.head(frame, hat);
    Some(f.0)
}

/// Fit original pack layers, including imported voxels and worn equipment,
/// into the same sockets. The extra space allows flared hems and hat brims.
pub fn over(target: &mut Voxels, layer: &Voxels) {
    for (x, y, z, i) in layer.iter() {
        let (a, b, c) = (2 * x + 4, 2 * y, 2 * z + 4);
        target.fill(a, a + 2, b, b + 2, c, c + 2, i);
    }
}

struct Figure(Voxels);
impl Figure {
    fn put(&mut self, x: i32, y: i32, z: i32, i: u8) {
        self.0.set(x + 14, y, z + 12, i);
    }

    // Use the same solid expression as developed parts, in finer visual cells.
    fn mass(&mut self, [x, y, z]: [i32; 3], half: [i32; 3], i: u8) {
        let part = form::express(Role::Mass, "lump", half, &[], 0);
        for ([a, b, c], _, _) in form::solid(&part, half) {
            self.put(
                x + a as i32 - half[0],
                y + b as i32 - half[1],
                z + c as i32 - half[2],
                i,
            );
        }
    }

    fn oval(&mut self, x: i32, y: i32, z: i32, w: i32, d: i32, i: u8) {
        for a in -w..=w {
            for b in -d..=d {
                if a * a * d * d + b * b * w * w <= w * w * d * d + w * d {
                    self.put(x + a, y, z + b, i);
                }
            }
        }
    }

    fn legs(&mut self, w: i32, frame: Sculpt) {
        for s in [-1, 1] {
            // One foot forward. The supporting leg stays under the hip.
            let z = if s < 0 { -1 } else { 1 };
            for y in 0..24 {
                let x = s * (3 + i32::from(y < 8) + w.max(0));
                let at = if y < 11 { z } else { z * (23 - y) / 12 };
                let (r, d, cloth) = match y {
                    0 => (2, 4, INK),
                    1..=2 => (2, 4, BOOT),
                    3..=6 => (2, 2, BOOT),
                    7 => (2, 3, HIDE),
                    8 => (2, 3, LIGHT + HIDE),
                    9 => (2, 2, SHADE + LEG),
                    10..=13 => (2, 2, LEG),
                    14 => (2, 3, LIGHT + LEG),
                    _ => (2 + w.max(0), 3, LEG),
                };
                if frame == Bones && y > 2 {
                    self.oval(x, y, at, 1, 1, SKIN);
                } else {
                    self.oval(x, y, at - i32::from(y < 3), r, d, cloth);
                    if y == 2 {
                        self.put(x, y, at - 5, LIGHT + HIDE);
                    }
                    if (4..7).contains(&y) {
                        self.put(x + s, y, at - 2, HIDE);
                    }
                }
            }
        }
    }

    fn coat(&mut self, w: i32, cloth: Sculpt, frame: Sculpt) {
        let robe = cloth == Robe;
        let hem = match cloth {
            Robe => 6,
            Coat => 12,
            Mail => 15,
            _ => 17,
        };
        for y in hem..=34 {
            let [mut r, mut d] = match y {
                0..=21 => [5 + (22 - y) / 5, 4 + (22 - y) / 8],
                22..=25 => [5, 4],
                26..=31 => [6, 4],
                32..=33 => [6, 3],
                _ => [4, 3],
            };
            r += w;
            if frame == Stocky {
                d += 1;
            }
            for x in -r..=r {
                let fold = (x + 12).rem_euclid(4) == 0;
                let depth = d - i32::from(fold && y < 21);
                for z in -depth..=depth {
                    if x * x * depth * depth + z * z * r * r > r * r * depth * depth + r * depth {
                        continue;
                    }
                    let mut c = match y {
                        22 | 23 => BELT,
                        24 => HIDE,
                        _ if y == hem || y == hem + 2 => {
                            if robe {
                                FLAX
                            } else {
                                SHADE + DYE
                            }
                        },
                        _ if cloth == Mail && y >= 18 => {
                            if (x + z + y).rem_euclid(4) == 0 {
                                LIGHT + STEEL
                            } else {
                                STEEL
                            }
                        },
                        _ if y >= 32 => SHADE + DYE,
                        _ if fold && y < 22 => SHADE + DYE,
                        _ if x == 1 && y < 22 => LIGHT + DYE,
                        _ => DYE,
                    };
                    if z < 0 && (25..=32).contains(&y) {
                        let strap = x - (y - 28);
                        if (0..=1).contains(&strap) {
                            c = if strap == 0 { HIDE } else { LIGHT + HIDE };
                        }
                    }
                    if frame == Bones && y > 24 {
                        if y % 2 == 1 && x.abs() > 1 {
                            continue;
                        }
                        c = SKIN;
                    }
                    self.put(x, y, z, c);
                }
            }
        }
        // Buckle and a hip pouch stand proud of the waist.
        for y in 22..=23 {
            for x in -1..=1 {
                self.put(x, y, if frame == Stocky { -6 } else { -5 }, BRASS);
            }
        }
        for y in 19..=23 {
            self.oval(
                4 + w,
                y,
                -3,
                2,
                1,
                match y {
                    23 => LIGHT + HIDE,
                    22 => RUST,
                    _ => HIDE,
                },
            );
        }
        self.put(4 + w, 21, -4, BRASS);

        // A short mantle hangs behind the arms, with a broken edge and
        // vertical folds that remain readable when viewed from the back.
        let tail = match cloth {
            Robe => 19,
            Coat | Mail => 12,
            _ => 27,
        };
        for y in tail..=34 {
            let width = if y > 31 { 7 + w } else { 6 + w + (31 - y) / 8 };
            for x in -width..=width {
                let lift = (x + width) / 5;
                if y < tail + lift {
                    continue;
                }
                let pleat = (x + 18).rem_euclid(4);
                let z = 4 + (32 - y) / 7 + i32::from(pleat == 1) - x.abs() / 4;
                let c = if y == tail + lift {
                    FLAX
                } else if pleat == 0 {
                    SHADE + WRAP
                } else {
                    WRAP
                };
                for k in 0..=2 {
                    self.put(x, y, z - k, c);
                }
            }
        }
        for y in 33..=36 {
            let r = if y == 33 { 7 + w } else { 5 };
            self.oval(
                0,
                y,
                0,
                r,
                4,
                match y {
                    33 => RUST,
                    36 => BRASS,
                    _ => FLAX,
                },
            );
        }
        for x in -5i32..=5 {
            let y = 32 + x.abs() / 2;
            for k in 0..3 {
                self.put(x, y + k, -4 + x.abs() / 3, if k == 0 { RUST } else { FLAX });
            }
        }
        self.put(-3, 32, -4, BRASS);
    }

    fn sleeves(&mut self, w: i32, cloth: Sculpt, frame: Sculpt) {
        for s in [-1, 1] {
            for y in 19..=33 {
                let x = s * (7 + w + i32::from(y < 29) - i32::from(y > 31));
                let z = if y >= 26 {
                    1
                } else {
                    1 - (26 - y) * if s > 0 { 5 } else { 3 } / 6
                };
                let (r, c) = match y {
                    19..=21 => (1, SKIN),
                    22 => (2, LIGHT + HIDE),
                    23..=24 => (2, BELT),
                    25 => (2, BRASS),
                    26 => (2, SHADE + DYE),
                    27..=30 => (2, if cloth == Mail { SHADE + STEEL } else { DYE }),
                    31 => (2, if cloth == Mail { BRASS } else { SHADE + WRAP }),
                    32 => (2, if cloth == Mail { STEEL } else { WRAP }),
                    _ => (2, if cloth == Mail { LIGHT + STEEL } else { FLAX }),
                };
                let bone = frame == Bones && y > 21;
                let r = if bone { 1 } else { r };
                self.oval(x, y, z, r, r, if bone { SKIN } else { c });
                if y == 20 || y == 21 {
                    self.put(x - s, y, z - 1, BLUSH);
                }
            }
        }
    }

    fn head(&mut self, frame: Sculpt, hat: Option<Sculpt>) {
        let w = if matches!(frame, Goblin | Orc | Stocky) {
            5
        } else {
            4
        };
        self.mass([0, 41, 0], [w, 5, 4], SKIN);
        for y in 37..=43 {
            self.oval(
                0,
                y,
                0,
                w - i32::from(y < 39),
                if y == 37 { 3 } else { 4 },
                SKIN,
            );
        }
        let beard = matches!(hat, Some(Short | Brim | Helm)) && !matches!(frame, Goblin | Bones);
        for s in [-1, 1] {
            self.oval(s * w, 40, 0, 1, 1, BLUSH);
            if frame == Goblin {
                for i in 1..=4 {
                    self.oval(s * (w + i), 39 + i, 0, 1, if i == 4 { 1 } else { 2 }, SKIN);
                }
            }
            for x in 1..=3 {
                let z = if x == 3 { -3 } else { -4 };
                self.put(
                    s * x,
                    42,
                    z,
                    if frame == Bones {
                        SHADE + SKIN
                    } else {
                        SHADE + HAIR
                    },
                );
                self.put(
                    s * x,
                    41,
                    z,
                    if x == 2 || frame == Bones {
                        INK
                    } else {
                        SHADE + SKIN
                    },
                );
                if frame == Bones {
                    self.put(s * x, 40, z, INK);
                }
                if frame == Orc {
                    self.put(s * 2, 38, -4, LINEN);
                }
                if beard {
                    for y in (36 + x / 2)..=(37 + x / 2) {
                        self.put(s * x, y, z, if x == 2 { SHADE + HAIR } else { HAIR });
                    }
                }
            }
        }
        self.put(0, 41, -5, SKIN);
        self.put(0, 40, -5, if frame == Bones { INK } else { BLUSH });
        self.put(0, 38, -4, if beard { SHADE + HAIR } else { BLUSH });
        if beard {
            self.put(0, 37, -4, HAIR);
            self.put(0, 36, -4, HAIR);
        }
        let Some(hat) = hat else { return };
        let colour = match hat {
            Cowl | Cap => WRAP,
            Brim => FLAX,
            Helm => STEEL,
            _ => HAIR,
        };
        let long = matches!(hat, Long | Cowl);
        for y in 43..=46 {
            let cut = match y {
                46 => 2,
                45 => 1,
                _ => 0,
            };
            self.oval(
                0,
                y,
                0,
                w + 1 - cut,
                5 - cut,
                if y != 46 { colour } else if hat == Brim { BRASS } else { LIGHT + colour },
            );
        }
        for x in -w..=w {
            let len = match hat {
                Long => 13,
                Cowl => 8,
                Crop => 2,
                _ => 5,
            };
            for y in 43 - len + (x * x + 3 * x).rem_euclid(3)..=43 {
                let z = 4 - x.abs() / 3;
                self.oval(
                    x,
                    y,
                    z,
                    1,
                    1,
                    if matches!(hat, Brim | Helm | Cap) {
                        HAIR
                    } else if x % 3 == 0 { SHADE + colour } else { colour },
                );
            }
        }
        for s in [-1, 1] {
            let cut = if long {
                36
            } else if hat == Crop {
                42
            } else {
                40
            };
            for y in cut..=43 {
                let lock = if matches!(hat, Brim | Cap) { HAIR } else { colour };
                self.oval(s * w, y, if long { -1 } else { 1 }, 1, 2, lock);
            }
        }
        match hat {
            Brim | Helm => {
                let r = if hat == Brim { 9 } else { w + 2 };
                self.oval(
                    0,
                    43,
                    0,
                    r,
                    r - 1,
                    if hat == Brim { BRASS } else { LIGHT + STEEL },
                );
                self.oval(
                    0,
                    44,
                    0,
                    w + 1,
                    5,
                    if hat == Brim { BELT } else { SHADE + STEEL },
                );
                if hat == Helm {
                    for z in -4i32..=4 {
                        self.put(0, 47 - z.abs() / 2, z, LIGHT + STEEL);
                    }
                    self.put(0, 43, -5, BRASS);
                }
            },
            Cap => {
                self.oval(0, 43, 0, w + 1, 5, LIGHT + WRAP);
                self.oval(2, 46, 1, w, 4, WRAP);
                self.oval(4, 47, 2, 2, 2, WRAP);
            },
            Cowl => {
                for y in 36..=43 {
                    for s in [-1, 1] {
                        self.put(s * w, y, -3, LIGHT + WRAP);
                        self.put(s * (w + 1), y, -2, WRAP);
                    }
                }
            },
            _ => {
                for x in -3i32..=3 {
                    let y = 42 + (x + 4).rem_euclid(3);
                    self.put(
                        x,
                        y,
                        -4 + x.abs() / 3,
                        if x % 2 == 0 { LIGHT + HAIR } else { HAIR },
                    );
                }
            },
        }
    }
}

fn wolf() -> Voxels {
    let mut f = Figure(Voxels::new(28, 48, 64));
    // Local z origin is twelve cells from the front of the frame.
    f.mass([0, 18, 17], [6, 7, 14], SKIN);
    f.mass([0, 20, 9], [6, 9, 7], DYE);
    f.mass([0, 25, 6], [5, 7, 6], SKIN);
    f.mass([0, 26, 1], [5, 5, 5], SKIN);
    f.mass([0, 25, -4], [3, 3, 5], LIGHT + SKIN);
    f.mass([0, 26, -8], [2, 2, 2], INK);
    for s in [-1, 1] {
        for z in [9, 26] {
            let x = s * 4;
            let foot = z + s * 2;
            for y in 0..16 {
                let depth = if y > 7 { z } else { foot };
                f.oval(
                    x,
                    y,
                    depth,
                    if y < 3 || y > 11 { 2 } else { 1 },
                    if y < 3 { 3 } else { 2 },
                    if y < 6 { LIGHT + SKIN } else { DYE },
                );
            }
        }
        for y in 29..=35 {
            let r = if y < 33 { 2 } else { 1 };
            f.oval(4 * s, y, 2, r, r, DYE);
        }
        f.put(s * 3, 27, -3, INK);
    }
    for i in 0..18 {
        let r = if i > 14 { 1 } else { 3 };
        f.oval(
            i / 4,
            20 - i * 2 / 3,
            28 + i,
            r,
            r,
            if i < 11 { DYE } else { LIGHT + SKIN },
        );
    }
    f.0
}
