use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::Index;
use crate::{Key, KindId, Part, Reads, Store};

const PAGE: usize = 4096;
const LANES: usize = PAGE / 64;
const NOBODY: u64 = u64::MAX;

const fn place(id: u64) -> (u32, usize) {
    ((id / PAGE as u64) as u32, (id % PAGE as u64) as usize)
}

#[derive(Clone)]
struct Page {
    present: [u64; LANES],
    count: u32,
    words: Vec<i64>,
}

#[derive(Clone, Default)]
struct Column {
    width: usize,
    pages: BTreeMap<u32, Arc<Page>>,
}

impl Column {
    fn get(&self, id: u64) -> Option<&[i64]> {
        let (page, slot) = place(id);
        let page = self.pages.get(&page)?;
        (page.present[slot / 64] >> (slot % 64) & 1 == 1).then(|| &page.words[slot * self.width..(slot + 1) * self.width])
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut [i64]> {
        let (page, slot) = place(id);
        let width = self.width;
        let page = self.pages.get_mut(&page)?;
        if page.present[slot / 64] >> (slot % 64) & 1 == 0 {
            return None;
        }
        Some(&mut Arc::make_mut(page).words[slot * width..(slot + 1) * width])
    }

    fn set(&mut self, id: u64, value: &[i64]) {
        let (page, slot) = place(id);
        let width = self.width;
        let page = Arc::make_mut(self.pages.entry(page).or_insert_with(|| {
            Arc::new(Page { present: [0; LANES], count: 0, words: vec![0; PAGE * width] })
        }));
        if page.present[slot / 64] >> (slot % 64) & 1 == 0 {
            page.present[slot / 64] |= 1 << (slot % 64);
            page.count += 1;
        }
        page.words[slot * width..(slot + 1) * width].copy_from_slice(&value[..width]);
    }

    fn clear(&mut self, id: u64) -> bool {
        let (at, slot) = place(id);
        let Some(page) = self.pages.get_mut(&at) else { return false };
        if page.present[slot / 64] >> (slot % 64) & 1 == 0 {
            return false;
        }
        let page = Arc::make_mut(page);
        page.present[slot / 64] &= !(1 << (slot % 64));
        page.count -= 1;
        if page.count == 0 {
            self.pages.remove(&at);
        }
        true
    }
}

#[derive(Clone, Copy)]
struct Member {
    key: Key,
    site: u32,
    group: u32,
    carrier: u64,
    kinds: u64,
}

const NOBODY_HERE: Member = Member { key: 0, site: 0, group: 0, carrier: NOBODY, kinds: 0 };

struct Roll {
    live: [u64; LANES],
    count: u32,
    members: Vec<Member>,
}

pub struct Paged {
    tracked: KindId,
    columns: Vec<Column>,
    roll: BTreeMap<u32, Roll>,
    ids: Index<u64>,
    next: u64,
    free: BTreeSet<u64>,
    sites: BTreeMap<u32, BTreeSet<u64>>,
    carried: BTreeMap<u64, BTreeSet<u64>>,
    changed: Vec<Key>,
}

impl Paged {
    fn member(&self, id: u64) -> &Member {
        let (page, slot) = place(id);
        &self.roll[&page].members[slot]
    }

    fn member_mut(&mut self, id: u64) -> &mut Member {
        let (page, slot) = place(id);
        &mut self.roll.get_mut(&page).expect("a realized id has a roll page").members[slot]
    }

    fn id(&self, key: Key) -> Option<u64> {
        self.ids.get(&key).copied()
    }

    fn drop_carrier(&mut self, id: u64) {
        let before = std::mem::replace(&mut self.member_mut(id).carrier, NOBODY);
        if before != NOBODY
            && let Some(objects) = self.carried.get_mut(&before)
        {
            objects.remove(&id);
            if objects.is_empty() {
                self.carried.remove(&before);
            }
        }
    }
}

fn lanes(mask: &[u64; LANES], mut each: impl FnMut(usize)) {
    for (lane, bits) in mask.iter().enumerate() {
        let mut bits = *bits;
        while bits != 0 {
            each(lane * 64 + bits.trailing_zeros() as usize);
            bits &= bits - 1;
        }
    }
}

impl Store for Paged {
    const NAME: &'static str = "paged";
    const KINDS: &'static str = "a column of pages for each kind, made when the pack is read; at most 64 kinds";
    const RELATIONS: &'static str = "fields on a roll of members, with ordered indexes by site and by carrier";
    const TRACKING: &'static str = "a list of keys written at each change";

    fn new(words: &[u8], _everywhere: &[bool], tracked: KindId) -> Self {
        assert!(words.len() <= 64, "a member's kinds are one 64-bit set");
        Self {
            tracked,
            columns: words.iter().map(|width| Column { width: usize::from(*width), pages: BTreeMap::new() }).collect(),
            roll: BTreeMap::new(),
            ids: Index::default(),
            next: 0,
            free: BTreeSet::new(),
            sites: BTreeMap::new(),
            carried: BTreeMap::new(),
            changed: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.ids.len()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        assert!(!self.ids.contains_key(&key), "{key} is already realized");
        let id = self.free.pop_first().unwrap_or_else(|| {
            self.next += 1;
            self.next - 1
        });
        self.ids.insert(key, id);
        let mut kinds = 0u64;
        for (kind, value) in parts {
            self.columns[usize::from(*kind)].set(id, value);
            kinds |= 1 << kind;
        }
        let (page, slot) = place(id);
        let roll = self
            .roll
            .entry(page)
            .or_insert_with(|| Roll { live: [0; LANES], count: 0, members: vec![NOBODY_HERE; PAGE] });
        roll.live[slot / 64] |= 1 << (slot % 64);
        roll.count += 1;
        roll.members[slot] = Member { key, site, group, carrier: NOBODY, kinds };
        self.sites.entry(site).or_default().insert(id);
        if kinds >> self.tracked & 1 == 1 {
            self.changed.push(key);
        }
    }

    fn despawn(&mut self, key: Key) -> bool {
        let Some(id) = self.ids.remove(&key) else { return false };
        self.drop_carrier(id);
        for object in self.carried.remove(&id).unwrap_or_default() {
            self.member_mut(object).carrier = NOBODY;
        }
        let member = *self.member(id);
        lanes_of(member.kinds, |kind| {
            self.columns[kind].clear(id);
        });
        if let Some(ids) = self.sites.get_mut(&member.site) {
            ids.remove(&id);
        }
        let (page, slot) = place(id);
        let roll = self.roll.get_mut(&page).expect("a realized id has a roll page");
        roll.live[slot / 64] &= !(1 << (slot % 64));
        roll.count -= 1;
        if roll.count == 0 {
            self.roll.remove(&page);
        }
        self.free.insert(id);
        if member.kinds >> self.tracked & 1 == 1 {
            self.changed.push(key);
        }
        true
    }

    fn contains(&self, key: Key) -> bool {
        self.ids.contains_key(&key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        let Some(id) = self.id(key) else { return };
        self.columns[usize::from(kind)].set(id, value);
        self.member_mut(id).kinds |= 1 << kind;
        if kind == self.tracked {
            self.changed.push(key);
        }
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let Some(id) = self.id(key) else { return false };
        if !self.columns[usize::from(kind)].clear(id) {
            return false;
        }
        self.member_mut(id).kinds &= !(1 << kind);
        if kind == self.tracked {
            self.changed.push(key);
        }
        true
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        self.id(key).is_some_and(|id| self.member(id).kinds >> kind & 1 == 1)
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        let Some(words) = self.id(key).and_then(|id| self.columns[usize::from(kind)].get(id)) else { return false };
        out.copy_from_slice(&words[..out.len()]);
        true
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        if let Some(id) = self.id(key) {
            lanes_of(self.member(id).kinds, |kind| out.push(kind as KindId));
        }
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        self.id(key).map(|id| self.member(id).site)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.id(key).map(|id| self.member(id).group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        let carrier = self.member(self.id(key)?).carrier;
        (carrier != NOBODY).then(|| self.member(carrier).key)
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let Some(id) = self.id(key) else { return };
        let before = std::mem::replace(&mut self.member_mut(id).site, site);
        if before != site {
            if let Some(ids) = self.sites.get_mut(&before) {
                ids.remove(&id);
            }
            self.sites.entry(site).or_default().insert(id);
        }
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let Some(id) = self.id(key) else { return };
        self.drop_carrier(id);
        if let Some(carrier) = carrier.and_then(|carrier| self.id(carrier)) {
            self.member_mut(id).carrier = carrier;
            self.carried.entry(carrier).or_default().insert(id);
        }
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        if let Some(objects) = self.id(carrier).and_then(|id| self.carried.get(&id)) {
            out.extend(objects.iter().map(|id| self.member(*id).key));
        }
    }

    fn keys<F: FnMut(Key)>(&self, mut f: F) {
        for roll in self.roll.values() {
            lanes(&roll.live, |slot| f(roll.members[slot].key));
        }
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(ids) = self.sites.get(&site) {
            out.extend(ids.iter().map(|id| self.member(*id).key));
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        let mut column = std::mem::take(&mut self.columns[usize::from(write)]);
        let width = column.width;
        let tracked = write == self.tracked;
        for (at, page) in &mut column.pages {
            let mut mask = page.present;
            let mut others: [Option<(&Page, usize)>; 3] = [None; 3];
            let mut missing = false;
            for (slot, kind) in read.iter().enumerate() {
                let other = &self.columns[usize::from(*kind)];
                let Some(found) = other.pages.get(at) else {
                    missing = true;
                    break;
                };
                for (lane, bits) in mask.iter_mut().enumerate() {
                    *bits &= found.present[lane];
                }
                others[slot] = Some((found, other.width));
            }
            if missing || mask.iter().all(|bits| *bits == 0) {
                continue;
            }
            let roll = &self.roll[at];
            let page = Arc::make_mut(page);
            let changed = &mut self.changed;
            lanes(&mask, |slot| {
                let reads: Reads<'_> = [
                    others[0].map_or(&[][..], |(other, wide)| &other.words[slot * wide..(slot + 1) * wide]),
                    others[1].map_or(&[][..], |(other, wide)| &other.words[slot * wide..(slot + 1) * wide]),
                    others[2].map_or(&[][..], |(other, wide)| &other.words[slot * wide..(slot + 1) * wide]),
                ];
                let key = roll.members[slot].key;
                f(key, &mut page.words[slot * width..(slot + 1) * width], &reads);
                if tracked {
                    changed.push(key);
                }
            });
        }
        self.columns[usize::from(write)] = column;
    }

    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        &mut self,
        site: u32,
        write: KindId,
        read: &[KindId],
        mut f: F,
    ) {
        let Some(ids) = self.sites.get(&site) else { return };
        let mut column = std::mem::take(&mut self.columns[usize::from(write)]);
        let wanted = read.iter().fold(1u64 << write, |set, kind| set | 1 << kind);
        for id in ids {
            let (page, slot) = place(*id);
            let member = &self.roll[&page].members[slot];
            if member.kinds & wanted != wanted {
                continue;
            }
            let mut reads: Reads<'_> = [&[], &[], &[]];
            for (at, kind) in read.iter().enumerate() {
                reads[at] = self.columns[usize::from(*kind)].get(*id).expect("the kind set names present kinds");
            }
            f(member.key, column.get_mut(*id).expect("the kind set names present kinds"), &reads);
            if write == self.tracked {
                self.changed.push(member.key);
            }
        }
        self.columns[usize::from(write)] = column;
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let mut column = std::mem::take(&mut self.columns[usize::from(write)]);
        let same = write == carrier_kind;
        for (carrier, objects) in &self.carried {
            let source = if same { &column } else { &self.columns[usize::from(carrier_kind)] };
            let Some(held) = source.get(*carrier) else { continue };
            let mut copy = [0i64; crate::WIDEST];
            copy[..held.len()].copy_from_slice(held);
            let held = held.len();
            for object in objects {
                let Some(words) = column.get_mut(*object) else { continue };
                let key = self.member(*object).key;
                f(key, words, &copy[..held]);
                if write == self.tracked {
                    self.changed.push(key);
                }
            }
        }
        self.columns[usize::from(write)] = column;
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, mut f: F) {
        let column = &self.columns[usize::from(kind)];
        for (at, page) in &column.pages {
            let roll = &self.roll[at];
            lanes(&page.present, |slot| {
                let member = &roll.members[slot];
                f(member.group, member.key, &page.words[slot * column.width..(slot + 1) * column.width]);
            });
        }
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        self.changed.sort_unstable();
        self.changed.dedup();
        out.append(&mut self.changed);
    }
}

fn lanes_of(mut kinds: u64, mut each: impl FnMut(usize)) {
    while kinds != 0 {
        each(kinds.trailing_zeros() as usize);
        kinds &= kinds - 1;
    }
}
