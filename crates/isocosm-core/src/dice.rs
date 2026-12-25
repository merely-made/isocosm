use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn die(&mut self, sides: u32) -> u32 {
        (self.next_u64() % sides as u64) as u32 + 1
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollRecord {
    pub by: String,
    pub expr: String,
    pub dice: Vec<u16>,
    pub total: i32,
}

const MAX_COUNT: u32 = 100;
const MAX_SIDES: u32 = 1000;

pub fn roll(expr: &str, rng: &mut Rng) -> Option<(i32, Vec<u16>)> {
    roll_scaled_dice(expr, 1, rng)
}

pub fn roll_scaled_dice(expr: &str, dice_scale: u32, rng: &mut Rng) -> Option<(i32, Vec<u16>)> {
    if dice_scale == 0 || dice_scale > MAX_COUNT {
        return None;
    }
    let s: String = expr
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    if s.is_empty() {
        return None;
    }
    let mut total = 0i32;
    let mut dice = Vec::new();
    for piece in s.replace('-', "+-").split('+') {
        if piece.is_empty() {
            continue;
        }
        let neg = piece.starts_with('-');
        let body = piece.trim_start_matches('-');
        if body.is_empty() {
            return None;
        }
        let value = if let Some((count, sides)) = body.split_once('d') {
            let count: u32 = if count.is_empty() {
                1
            } else {
                count.parse().ok()?
            };
            let count = count.checked_mul(dice_scale)?;
            let sides: u32 = sides.parse().ok()?;
            if count == 0 || sides == 0 || count > MAX_COUNT || sides > MAX_SIDES {
                return None;
            }
            let mut sum = 0i32;
            for _ in 0..count {
                let face = rng.die(sides) as u16;
                dice.push(face);
                sum += face as i32;
            }
            sum
        } else {
            body.parse::<i32>().ok()?
        };
        total = if neg {
            total.checked_sub(value)?
        } else {
            total.checked_add(value)?
        };
    }
    Some((total, dice))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_seed_is_reproducible() {
        let (a, da) = roll("2d6+3", &mut Rng::new(42)).unwrap();
        let (b, db) = roll("2d6+3", &mut Rng::new(42)).unwrap();
        assert_eq!((a, &da), (b, &db));
    }

    #[test]
    fn dice_stay_in_range_and_modifier_applies() {
        let mut rng = Rng::new(7);
        for _ in 0..500 {
            let (total, dice) = roll("1d20+5", &mut rng).unwrap();
            assert_eq!(dice.len(), 1);
            assert!((1..=20).contains(&dice[0]));
            assert_eq!(total, dice[0] as i32 + 5);
        }
    }

    #[test]
    fn multiple_terms_and_signs() {
        let mut rng = Rng::new(1);
        let (total, dice) = roll("3d8-1d4+2", &mut rng).unwrap();
        assert_eq!(dice.len(), 4);
        let sum3d8: i32 = dice[..3].iter().map(|&d| d as i32).sum();
        let d4 = dice[3] as i32;
        assert_eq!(total, sum3d8 - d4 + 2);
        assert!((1..=4).contains(&dice[3]));
    }

    #[test]
    fn bare_die_and_constant() {
        let mut rng = Rng::new(3);
        let (t, d) = roll("d20", &mut rng).unwrap();
        assert_eq!(d.len(), 1);
        assert_eq!(t, d[0] as i32);
        assert_eq!(roll("7", &mut rng), Some((7, vec![])));
    }

    #[test]
    fn rejects_garbage_and_overflow() {
        let mut rng = Rng::new(1);
        assert_eq!(roll("", &mut rng), None);
        assert_eq!(roll("d", &mut rng), None);
        assert_eq!(roll("2d", &mut rng), None);
        assert_eq!(roll("hello", &mut rng), None);
        assert_eq!(roll("999d6", &mut rng), None);
        assert_eq!(roll("1d0", &mut rng), None);
    }

    #[test]
    fn arithmetic_past_the_largest_number_is_refused() {
        let mut rng = Rng::new(1);
        assert_eq!(roll("2147483647+1", &mut rng), None);
        assert_eq!(roll("-2147483647-2", &mut rng), None);
        assert_eq!(roll("1d4+2147483647", &mut rng), None);
        assert_eq!(roll("2147483646+1", &mut rng), Some((i32::MAX, vec![])));
    }

    #[test]
    fn repeated_dice_preserve_flat_modifiers_and_the_existing_limits() {
        let (total, dice) = roll_scaled_dice("1d8+3", 2, &mut Rng::new(14)).unwrap();
        assert_eq!(dice.len(), 2);
        assert_eq!(
            total,
            dice.iter().map(|die| i32::from(*die)).sum::<i32>() + 3
        );
        assert!(roll_scaled_dice("51d8", 2, &mut Rng::new(14)).is_none());
        assert_eq!(
            roll_scaled_dice("7", 2, &mut Rng::new(14)),
            Some((7, vec![]))
        );
    }
}
