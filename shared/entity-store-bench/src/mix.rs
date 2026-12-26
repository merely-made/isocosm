pub type Key = u64;

pub const SERIAL_BITS: u32 = 40;
pub const MASK: i64 = 0xF_FFFF;
pub const OUTCOME_MASK: i64 = 1023;
pub const OUTCOME_MARK: i64 = 7;

#[must_use]
pub const fn key(group: u32, serial: u64) -> Key {
    ((group as u64) << SERIAL_BITS) | serial
}

#[must_use]
pub const fn group_of(key: Key) -> u32 {
    (key >> SERIAL_BITS) as u32
}

#[must_use]
pub const fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(31);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[must_use]
pub const fn mix3(a: u64, b: u64, c: u64) -> u64 {
    mix(mix(a, b), c)
}

#[must_use]
pub fn unit(hash: u64) -> f64 {
    (hash >> 11) as f64 / (1u64 << 53) as f64
}

#[must_use]
pub fn chosen(hash: u64, rate: f64) -> bool {
    unit(hash) < rate
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Digest(pub u64);

impl Digest {
    pub fn push(&mut self, value: u64) {
        self.0 = mix(self.0, value);
    }

    pub fn push_signed(&mut self, value: i64) {
        self.push(value.cast_unsigned());
    }
}
