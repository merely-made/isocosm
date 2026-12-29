//! An in-memory revision belongs to a particular value, not a tick or a
//! serialized world. Two independently edited branches must not alias.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    ops::{Deref, DerefMut},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

fn next() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Debug)]
pub struct SitePage<T> {
    data: Arc<T>,
    revision: u64,
}

impl<T> SitePage<T> {
    pub fn cache_revision(&self) -> u64 {
        self.revision
    }
}

impl<T> From<T> for SitePage<T> {
    fn from(data: T) -> Self {
        Self {
            data: Arc::new(data),
            revision: next(),
        }
    }
}
impl<T: Default> Default for SitePage<T> {
    fn default() -> Self {
        Self::from(T::default())
    }
}
impl<T> Deref for SitePage<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.data
    }
}
impl<T: Clone> DerefMut for SitePage<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.revision = next();
        Arc::make_mut(&mut self.data)
    }
}

impl<T: PartialEq> PartialEq for SitePage<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.data, &other.data) || self.data == other.data
    }
}
impl<T: Eq> Eq for SitePage<T> {}

impl<T: Serialize> Serialize for SitePage<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.data.as_ref().serialize(s)
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for SitePage<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        T::deserialize(d).map(Self::from)
    }
}

#[test]
fn forked_sites_detach_on_write_and_keep_cache_identity_off_the_wire() {
    let a = SitePage::from(vec![4u64]);
    let mut b = a.clone();
    assert!(Arc::ptr_eq(&a.data, &b.data));
    assert_eq!(a.cache_revision(), b.cache_revision());
    b.push(5);
    assert_ne!(a.cache_revision(), b.cache_revision());
    assert_eq!(&*a, &[4]);
    let bytes = postcard::to_allocvec(&b).unwrap();
    assert_eq!(bytes, postcard::to_allocvec(&*b).unwrap());
    let c: SitePage<Vec<u64>> = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(b, c);
    assert_ne!(b.cache_revision(), c.cache_revision());
}
