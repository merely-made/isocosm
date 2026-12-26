use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::{Key, KindId, Part, Reads, Store, WIDEST};

#[derive(Clone)]
struct Row {
    site: u32,
    group: u32,
    carrier: Option<Key>,
    parts: Vec<Part>,
}

impl Row {
    fn find(&self, kind: KindId) -> Option<usize> {
        self.parts.binary_search_by_key(&kind, |part| part.0).ok()
    }
}

pub struct Maps {
    words: Vec<u8>,
    tracked: KindId,
    rows: BTreeMap<Key, Arc<Row>>,
    sites: BTreeMap<u32, BTreeSet<Key>>,
    carried: BTreeMap<Key, BTreeSet<Key>>,
    changed: BTreeSet<Key>,
}

fn visit<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
    words: &[u8],
    key: Key,
    row: &mut Arc<Row>,
    write: KindId,
    read: &[KindId],
    f: &mut F,
) -> bool {
    let Some(at) = row.find(write) else { return false };
    let mut copies = [[0i64; WIDEST]; 3];
    let mut lengths = [0usize; 3];
    for (slot, kind) in read.iter().enumerate() {
        let Some(found) = row.find(*kind) else { return false };
        copies[slot] = row.parts[found].1;
        lengths[slot] = usize::from(words[usize::from(*kind)]);
    }
    let reads: Reads<'_> = [&copies[0][..lengths[0]], &copies[1][..lengths[1]], &copies[2][..lengths[2]]];
    let row = Arc::make_mut(row);
    f(key, &mut row.parts[at].1[..usize::from(words[usize::from(write)])], &reads);
    true
}

impl Store for Maps {
    const NAME: &'static str = "maps";
    const KINDS: &'static str = "a sorted list of parts on each row";
    const RELATIONS: &'static str = "fields on the row, with ordered indexes by site and by carrier";
    const TRACKING: &'static str = "a set of keys written at each change";

    fn new(words: &[u8], _everywhere: &[bool], tracked: KindId) -> Self {
        Self {
            words: words.to_vec(),
            tracked,
            rows: BTreeMap::new(),
            sites: BTreeMap::new(),
            carried: BTreeMap::new(),
            changed: BTreeSet::new(),
        }
    }

    fn len(&self) -> usize {
        self.rows.len()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        let row = Row { site, group, carrier: None, parts: parts.to_vec() };
        if row.find(self.tracked).is_some() {
            self.changed.insert(key);
        }
        assert!(self.rows.insert(key, Arc::new(row)).is_none(), "{key} is already realized");
        self.sites.entry(site).or_default().insert(key);
    }

    fn despawn(&mut self, key: Key) -> bool {
        let Some(row) = self.rows.remove(&key) else { return false };
        if let Some(keys) = self.sites.get_mut(&row.site) {
            keys.remove(&key);
        }
        if let Some(carrier) = row.carrier
            && let Some(objects) = self.carried.get_mut(&carrier)
        {
            objects.remove(&key);
            if objects.is_empty() {
                self.carried.remove(&carrier);
            }
        }
        for object in self.carried.remove(&key).unwrap_or_default() {
            if let Some(row) = self.rows.get_mut(&object) {
                Arc::make_mut(row).carrier = None;
            }
        }
        if row.find(self.tracked).is_some() {
            self.changed.insert(key);
        }
        true
    }

    fn contains(&self, key: Key) -> bool {
        self.rows.contains_key(&key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        let Some(row) = self.rows.get_mut(&key) else { return };
        let row = Arc::make_mut(row);
        let mut whole = [0i64; WIDEST];
        whole[..value.len()].copy_from_slice(value);
        match row.parts.binary_search_by_key(&kind, |part| part.0) {
            Ok(at) => row.parts[at].1 = whole,
            Err(at) => row.parts.insert(at, (kind, whole)),
        }
        if kind == self.tracked {
            self.changed.insert(key);
        }
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let Some(row) = self.rows.get_mut(&key) else { return false };
        let Some(at) = row.find(kind) else { return false };
        Arc::make_mut(row).parts.remove(at);
        if kind == self.tracked {
            self.changed.insert(key);
        }
        true
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        self.rows.get(&key).is_some_and(|row| row.find(kind).is_some())
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        let Some(row) = self.rows.get(&key) else { return false };
        let Some(at) = row.find(kind) else { return false };
        out.copy_from_slice(&row.parts[at].1[..out.len()]);
        true
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        if let Some(row) = self.rows.get(&key) {
            out.extend(row.parts.iter().map(|part| part.0));
        }
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        self.rows.get(&key).map(|row| row.site)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.rows.get(&key).map(|row| row.group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        self.rows.get(&key).and_then(|row| row.carrier)
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let Some(row) = self.rows.get_mut(&key) else { return };
        if row.site == site {
            return;
        }
        if let Some(keys) = self.sites.get_mut(&row.site) {
            keys.remove(&key);
        }
        Arc::make_mut(row).site = site;
        self.sites.entry(site).or_default().insert(key);
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let carrier = carrier.filter(|carrier| self.rows.contains_key(carrier));
        let Some(row) = self.rows.get_mut(&key) else { return };
        if let Some(before) = row.carrier
            && let Some(objects) = self.carried.get_mut(&before)
        {
            objects.remove(&key);
            if objects.is_empty() {
                self.carried.remove(&before);
            }
        }
        Arc::make_mut(row).carrier = carrier;
        if let Some(carrier) = carrier {
            self.carried.entry(carrier).or_default().insert(key);
        }
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        if let Some(objects) = self.carried.get(&carrier) {
            out.extend(objects.iter().copied());
        }
    }

    fn keys<F: FnMut(Key)>(&self, f: F) {
        self.rows.keys().copied().for_each(f);
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(keys) = self.sites.get(&site) {
            out.extend(keys.iter().copied());
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        for (key, row) in &mut self.rows {
            if visit(&self.words, *key, row, write, read, &mut f) && write == self.tracked {
                self.changed.insert(*key);
            }
        }
    }

    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        &mut self,
        site: u32,
        write: KindId,
        read: &[KindId],
        mut f: F,
    ) {
        let Some(keys) = self.sites.get(&site) else { return };
        for key in keys {
            let row = self.rows.get_mut(key).expect("the site index names realized keys");
            if visit(&self.words, *key, row, write, read, &mut f) && write == self.tracked {
                self.changed.insert(*key);
            }
        }
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let width = usize::from(self.words[usize::from(write)]);
        let carrier_width = usize::from(self.words[usize::from(carrier_kind)]);
        for (carrier, objects) in &self.carried {
            let Some(carrier_row) = self.rows.get(carrier) else { continue };
            let Some(at) = carrier_row.find(carrier_kind) else { continue };
            let held = carrier_row.parts[at].1;
            for object in objects {
                let row = self.rows.get_mut(object).expect("the carrier index names realized keys");
                let Some(at) = row.find(write) else { continue };
                f(*object, &mut Arc::make_mut(row).parts[at].1[..width], &held[..carrier_width]);
                if write == self.tracked {
                    self.changed.insert(*object);
                }
            }
        }
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, mut f: F) {
        let width = usize::from(self.words[usize::from(kind)]);
        for (key, row) in &self.rows {
            if let Some(at) = row.find(kind) {
                f(row.group, *key, &row.parts[at].1[..width]);
            }
        }
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        out.extend(std::mem::take(&mut self.changed));
    }
}
