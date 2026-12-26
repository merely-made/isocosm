use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use crate::mix::{Key, mix};

pub mod maps;
pub mod paged;

#[cfg(feature = "bevy")]
pub mod bevy;
#[cfg(feature = "edict")]
pub mod edict;
#[cfg(feature = "flecs")]
pub mod flecs;
#[cfg(feature = "hecs")]
pub mod hecs;
#[cfg(feature = "shipyard")]
pub mod shipyard;

#[derive(Clone, Copy, Default)]
pub struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = mix(self.0, u64::from(*byte));
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = mix(self.0, value);
    }

    fn write_u32(&mut self, value: u32) {
        self.0 = mix(self.0, u64::from(value));
    }
}

pub type Index<V> = HashMap<Key, V, BuildHasherDefault<KeyHasher>>;
