pub const fn div_u(n: u32, d: u32) -> u32 {
    match n.checked_div(d) {
        Some(q) => q,
        None => n,
    }
}

pub const fn rem_u(n: u32, d: u32) -> u32 {
    if d == 0 { 0 } else { n % d }
}

pub const fn shl(x: u32, s: u32) -> u32 {
    x << (s & 31)
}

pub const fn shr(x: u32, s: u32) -> u32 {
    x >> (s & 31)
}

pub const fn div_i(n: i32, d: i32) -> i32 {
    if d == 0 || (n == i32::MIN && d == -1) {
        n
    } else {
        n / d
    }
}

pub const fn rem_i(n: i32, d: i32) -> i32 {
    if d == 0 || (n == i32::MIN && d == -1) {
        0
    } else {
        n % d
    }
}

pub const fn div_round(n: i128, d: i128) -> i128 {
    if d == 0 {
        return n;
    }
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    let half = d / 2;
    if n >= 0 {
        (n + half) / d
    } else {
        (n - half) / d
    }
}

pub const fn shr_round(n: i128, s: u32) -> i128 {
    let s = s & 127;
    if s == 0 { n } else { div_round(n, 1i128 << s) }
}

pub const fn isqrt_round(n: u128) -> u128 {
    let r = n.isqrt();
    if n - r * r > r { r + 1 } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wgsl_cases_are_defined() {
        assert_eq!(div_u(7, 0), 7);
        assert_eq!(rem_u(7, 0), 0);
        assert_eq!(shl(1, 33), 2);
        assert_eq!(shr(4, 34), 1);
        assert_eq!(div_i(i32::MIN, -1), i32::MIN);
        assert_eq!(rem_i(i32::MIN, -1), 0);
        assert_eq!(div_i(-7, 2), -3);
        assert_eq!(rem_i(-1, 3), -1);
    }

    #[test]
    fn rounding_is_half_away_from_zero() {
        for (n, d, q) in [
            (5, 2, 3),
            (-5, 2, -3),
            (4, 3, 1),
            (-4, 3, -1),
            (5, -2, -3),
            (1, 2, 1),
            (-1, 2, -1),
        ] {
            assert_eq!(div_round(n, d), q, "{n} / {d}");
        }
        assert_eq!(shr_round(3, 1), 2);
        assert_eq!(shr_round(-3, 1), -2);
        assert_eq!(isqrt_round(2), 1);
        assert_eq!(isqrt_round(3), 2);
        assert_eq!(isqrt_round(1 << 60), 1 << 30);
    }
}
