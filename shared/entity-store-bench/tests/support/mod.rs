use std::cell::Cell;
use std::collections::BTreeMap;

use entity_store_bench::stores::paged::Paged;
use entity_store_bench::{Key, KindId, Part, Reads, Store};

pub const NOTHING: u8 = 0;
pub const SPAWN: u8 = 1;
pub const DESPAWN: u8 = 2;
pub const INSERT: u8 = 3;
pub const REMOVE: u8 = 4;
pub const EACH: u8 = 5;
pub const EACH_IN_SITE: u8 = 6;
pub const EACH_CARRIED: u8 = 7;
const CLASSES: usize = 8;

#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub touched: [u64; CLASSES],
    pub withheld: u64,
}

thread_local! {
    static TALLY: Cell<Tally> = Cell::new(Tally::default());
}

pub fn take_tally() -> Tally {
    TALLY.take()
}

fn count(change: impl FnOnce(&mut Tally)) {
    let mut tally = TALLY.get();
    change(&mut tally);
    TALLY.set(tally);
}

fn mark(touched: &mut BTreeMap<Key, u8>, key: Key, class: u8) {
    *touched.entry(key).or_default() |= 1 << class;
    count(|tally| tally.touched[usize::from(class)] += 1);
}

pub struct Mutant<const WITHHELD: u8> {
    inner: Paged,
    tracked: KindId,
    touched: BTreeMap<Key, u8>,
}

impl<const WITHHELD: u8> Store for Mutant<WITHHELD> {
    const NAME: &'static str = "mutant";
    const KINDS: &'static str = Paged::KINDS;
    const RELATIONS: &'static str = Paged::RELATIONS;
    const TRACKING: &'static str = "paged, less the keys touched only by one class of operation";

    fn new(words: &[u8], everywhere: &[bool], tracked: KindId) -> Self {
        Self { inner: Paged::new(words, everywhere, tracked), tracked, touched: BTreeMap::new() }
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        self.inner.spawn(key, site, group, parts);
        if parts.iter().any(|part| part.0 == self.tracked) {
            mark(&mut self.touched, key, SPAWN);
        }
    }

    fn despawn(&mut self, key: Key) -> bool {
        let held = self.inner.has(key, self.tracked);
        let gone = self.inner.despawn(key);
        if gone && held {
            mark(&mut self.touched, key, DESPAWN);
        }
        gone
    }

    fn contains(&self, key: Key) -> bool {
        self.inner.contains(key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        self.inner.insert(key, kind, value);
        if kind == self.tracked && self.inner.contains(key) {
            mark(&mut self.touched, key, INSERT);
        }
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let gone = self.inner.remove(key, kind);
        if gone && kind == self.tracked {
            mark(&mut self.touched, key, REMOVE);
        }
        gone
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        self.inner.has(key, kind)
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        self.inner.read(key, kind, out)
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        self.inner.kinds_of(key, out);
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        self.inner.site_of(key)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.inner.group_of(key)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        self.inner.carrier_of(key)
    }

    fn set_site(&mut self, key: Key, site: u32) {
        self.inner.set_site(key, site);
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        self.inner.set_carrier(key, carrier);
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        self.inner.carried(carrier, out);
    }

    fn keys<F: FnMut(Key)>(&self, f: F) {
        self.inner.keys(f);
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        self.inner.keys_in_site(site, out);
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        let tracked = write == self.tracked;
        let touched = &mut self.touched;
        self.inner.each(write, read, |key, words, reads| {
            f(key, words, reads);
            if tracked {
                mark(touched, key, EACH);
            }
        });
    }

    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        &mut self,
        site: u32,
        write: KindId,
        read: &[KindId],
        mut f: F,
    ) {
        let tracked = write == self.tracked;
        let touched = &mut self.touched;
        self.inner.each_in_site(site, write, read, |key, words, reads| {
            f(key, words, reads);
            if tracked {
                mark(touched, key, EACH_IN_SITE);
            }
        });
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let tracked = write == self.tracked;
        let touched = &mut self.touched;
        self.inner.each_carried(write, carrier_kind, |key, words, carrier| {
            f(key, words, carrier);
            if tracked {
                mark(touched, key, EACH_CARRIED);
            }
        });
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, f: F) {
        self.inner.each_member(kind, f);
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        let mut reported = Vec::new();
        self.inner.drain_changes(&mut reported);
        let before = reported.len();
        reported.retain(|key| self.touched.get(key) != Some(&(1 << WITHHELD)));
        count(|tally| tally.withheld += (before - reported.len()) as u64);
        self.touched.clear();
        out.append(&mut reported);
    }

    fn tidy(&mut self) {
        self.inner.tidy();
    }
}
