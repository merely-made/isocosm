use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ptr::NonNull;

use hecs::{Archetype, ChangeTracker, Entity, EntityBuilder, EntityRef, TypeIdMap, World};

use super::Index;
use crate::{Key, KindId, Part, Reads, Store, WIDEST};

const SLOTS: usize = 64;
const UNREAD: KindId = KindId::MAX;

#[derive(Clone, PartialEq)]
#[repr(transparent)]
struct Slot<const N: usize, const W: usize>([i64; W]);

impl<const N: usize, const W: usize> Slot<N, W> {
    fn of(value: &[i64]) -> Self {
        Self(std::array::from_fn(|at| value[at]))
    }
}

struct Member {
    key: Key,
    site: u32,
    group: u32,
}

struct Carrier(Entity);

trait Tracking {
    fn drain(&mut self, world: &mut World, out: &mut Vec<Entity>);
}

impl<const N: usize, const W: usize> Tracking for ChangeTracker<Slot<N, W>> {
    fn drain(&mut self, world: &mut World, out: &mut Vec<Entity>) {
        let mut changes = self.track(world);
        out.extend(changes.added().map(|(entity, _)| entity));
        out.extend(changes.changed().map(|(entity, _, _)| entity));
        out.extend(changes.removed().map(|(entity, _)| entity));
    }
}

type Visit<'a> = &'a mut dyn FnMut(Key, &mut [i64]);

#[derive(Clone, Copy)]
struct Ops {
    width: usize,
    id: fn() -> TypeId,
    add: fn(&mut EntityBuilder, &[i64]),
    insert: fn(&mut World, Entity, &[i64]),
    remove: fn(&mut World, Entity) -> bool,
    has: fn(EntityRef<'_>) -> bool,
    read: fn(EntityRef<'_>, &mut [i64]) -> bool,
    visit: fn(EntityRef<'_>, Visit<'_>),
    column: fn(&Archetype) -> Option<NonNull<i64>>,
    column_mut: fn(&Archetype) -> Option<NonNull<i64>>,
    tracker: fn() -> Box<dyn Tracking>,
}

const fn ops<const N: usize, const W: usize>() -> Ops {
    Ops {
        width: W,
        id: || TypeId::of::<Slot<N, W>>(),
        add: |builder, value| {
            builder.add(Slot::<N, W>::of(value));
        },
        insert: |world, entity, value| {
            world.insert_one(entity, Slot::<N, W>::of(value)).expect("an indexed entity is alive");
        },
        remove: |world, entity| world.remove_one::<Slot<N, W>>(entity).is_ok(),
        has: |entity| entity.has::<Slot<N, W>>(),
        read: |entity, out| match entity.get::<&Slot<N, W>>() {
            Some(slot) => {
                out.copy_from_slice(&slot.0[..out.len()]);
                true
            }
            None => false,
        },
        visit: |entity, f| {
            if let Ok((member, slot)) = entity.query::<(&Member, &mut Slot<N, W>)>().get() {
                f(member.key, &mut slot.0);
            }
        },
        column: |archetype| archetype.get::<&Slot<N, W>>().map(|column| NonNull::from(&column[..]).cast()),
        column_mut: |archetype| {
            archetype.get::<&mut Slot<N, W>>().map(|mut column| NonNull::from(&mut column[..]).cast())
        },
        tracker: || Box::new(ChangeTracker::<Slot<N, W>>::new()),
    }
}

macro_rules! bank {
    ($($slot:literal)*) => {
        [$([ops::<$slot, 1>(), ops::<$slot, 2>(), ops::<$slot, 3>(), ops::<$slot, 4>()]),*]
    };
}

static BANK: [[Ops; WIDEST]; SLOTS] = bank!(
    0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
    16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
    32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47
    48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63
);

#[derive(Default)]
struct Matches {
    seen: usize,
    at: Vec<usize>,
}

impl Matches {
    fn refresh(&mut self, world: &World, wanted: &[TypeId]) {
        let archetypes = world.archetypes();
        let total = archetypes.len();
        for (at, archetype) in archetypes.enumerate().skip(self.seen) {
            if wanted.iter().all(|id| archetype.has_dynamic(*id)) {
                self.at.push(at);
            }
        }
        self.seen = total;
    }

    fn walk<'a>(&'a self, world: &'a World) -> impl Iterator<Item = &'a Archetype> {
        let mut archetypes = world.archetypes();
        let mut next = 0;
        self.at.iter().map(move |&at| {
            let archetype = archetypes.nth(at - next).expect("archetypes are never removed");
            next = at + 1;
            archetype
        })
    }
}

pub struct Hecs {
    world: World,
    kinds: Vec<Ops>,
    names: TypeIdMap<KindId>,
    tracked: KindId,
    tracker: Box<dyn Tracking>,
    ids: Index<Entity>,
    sites: BTreeMap<u32, BTreeSet<Entity>>,
    carried: BTreeMap<Entity, BTreeSet<Entity>>,
    queries: HashMap<(KindId, [KindId; 3]), Matches>,
    carrying: HashMap<KindId, Matches>,
    builder: EntityBuilder,
    lost: Vec<Key>,
    found: Vec<Entity>,
}

impl Hecs {
    fn entity(&self, key: Key) -> Option<EntityRef<'_>> {
        let entity = *self.ids.get(&key)?;
        self.world.entity(entity).ok()
    }

    fn member<T>(&self, key: Key, take: impl FnOnce(&Member) -> T) -> Option<T> {
        self.entity(key)?.get::<&Member>().map(|member| take(&member))
    }

    fn drop_carrier(&mut self, entity: Entity) {
        let Ok(Carrier(before)) = self.world.remove_one::<Carrier>(entity) else { return };
        self.forget(before, entity);
    }

    fn forget(&mut self, carrier: Entity, object: Entity) {
        if let Some(objects) = self.carried.get_mut(&carrier) {
            objects.remove(&object);
            if objects.is_empty() {
                self.carried.remove(&carrier);
            }
        }
    }

    fn key_of(&self, entity: Entity) -> Key {
        self.world.get::<&Member>(entity).expect("an indexed entity is alive").key
    }
}

impl Store for Hecs {
    const NAME: &'static str = "hecs";
    const KINDS: &'static str = "a bank of slot types, 64 slots by 4 widths; the pack maps onto it";
    const RELATIONS: &'static str =
        "hecs has none; a member component and a carrier component, with ordered indexes by site and by carrier";
    const TRACKING: &'static str = "hecs ChangeTracker on the tracked slot, which compares each value with a stored copy \
                                    and reports differences, plus a list of keys at each removal and despawn";

    fn new(words: &[u8], _everywhere: &[bool], tracked: KindId) -> Self {
        assert!(words.len() <= SLOTS, "the bank has {SLOTS} slot types");
        let kinds: Vec<Ops> =
            words.iter().enumerate().map(|(kind, width)| BANK[kind][usize::from(*width) - 1]).collect();
        let names = kinds.iter().enumerate().map(|(kind, ops)| ((ops.id)(), kind as KindId)).collect();
        let tracker = (kinds[usize::from(tracked)].tracker)();
        Self {
            world: World::new(),
            kinds,
            names,
            tracked,
            tracker,
            ids: Index::default(),
            sites: BTreeMap::new(),
            carried: BTreeMap::new(),
            queries: HashMap::new(),
            carrying: HashMap::new(),
            builder: EntityBuilder::new(),
            lost: Vec::new(),
            found: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.ids.len()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        self.builder.add(Member { key, site, group });
        for (kind, value) in parts {
            (self.kinds[usize::from(*kind)].add)(&mut self.builder, value);
        }
        let entity = self.world.spawn(self.builder.build());
        assert!(self.ids.insert(key, entity).is_none(), "{key} is already realized");
        self.sites.entry(site).or_default().insert(entity);
    }

    fn despawn(&mut self, key: Key) -> bool {
        let held = self.has(key, self.tracked);
        let Some(entity) = self.ids.remove(&key) else { return false };
        let carrier = self.world.get::<&Carrier>(entity).ok().map(|carrier| carrier.0);
        if let Some(carrier) = carrier {
            self.forget(carrier, entity);
        }
        for object in self.carried.remove(&entity).unwrap_or_default() {
            self.world.remove_one::<Carrier>(object).expect("the carrier index names carried entities");
        }
        let site = self.world.get::<&Member>(entity).expect("an indexed entity is alive").site;
        if let Some(entities) = self.sites.get_mut(&site) {
            entities.remove(&entity);
        }
        self.world.despawn(entity).expect("an indexed entity is alive");
        if held {
            self.lost.push(key);
        }
        true
    }

    fn contains(&self, key: Key) -> bool {
        self.ids.contains_key(&key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        let Some(entity) = self.ids.get(&key).copied() else { return };
        (self.kinds[usize::from(kind)].insert)(&mut self.world, entity, value);
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let Some(entity) = self.ids.get(&key).copied() else { return false };
        let removed = (self.kinds[usize::from(kind)].remove)(&mut self.world, entity);
        if removed && kind == self.tracked {
            self.lost.push(key);
        }
        removed
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        self.entity(key).is_some_and(|entity| (self.kinds[usize::from(kind)].has)(entity))
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        self.entity(key).is_some_and(|entity| (self.kinds[usize::from(kind)].read)(entity, out))
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        if let Some(entity) = self.entity(key) {
            out.extend(entity.component_types().filter_map(|id| self.names.get(&id).copied()));
        }
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        self.member(key, |member| member.site)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.member(key, |member| member.group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        let carrier = self.entity(key)?.get::<&Carrier>()?.0;
        Some(self.key_of(carrier))
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let Some(entity) = self.ids.get(&key).copied() else { return };
        let before = {
            let mut member = self.world.get::<&mut Member>(entity).expect("an indexed entity is alive");
            std::mem::replace(&mut member.site, site)
        };
        if before != site {
            if let Some(entities) = self.sites.get_mut(&before) {
                entities.remove(&entity);
            }
            self.sites.entry(site).or_default().insert(entity);
        }
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let Some(entity) = self.ids.get(&key).copied() else { return };
        let Some(carrier) = carrier.and_then(|carrier| self.ids.get(&carrier).copied()) else {
            self.drop_carrier(entity);
            return;
        };
        let before = self.world.get::<&Carrier>(entity).ok().map(|before| before.0);
        if let Some(before) = before {
            self.forget(before, entity);
        }
        self.world.insert_one(entity, Carrier(carrier)).expect("an indexed entity is alive");
        self.carried.entry(carrier).or_default().insert(entity);
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        if let Some(objects) = self.ids.get(&carrier).and_then(|entity| self.carried.get(entity)) {
            out.extend(objects.iter().map(|object| self.key_of(*object)));
        }
    }

    fn keys<F: FnMut(Key)>(&self, mut f: F) {
        for member in self.world.query::<&Member>().iter() {
            f(member.key);
        }
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(entities) = self.sites.get(&site) {
            out.extend(entities.iter().map(|entity| self.key_of(*entity)));
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        let written = self.kinds[usize::from(write)];
        let mut signature = [UNREAD; 3];
        signature[..read.len()].copy_from_slice(read);
        let mut wanted = [(written.id)(); 4];
        for (slot, kind) in read.iter().enumerate() {
            wanted[slot + 1] = (self.kinds[usize::from(*kind)].id)();
        }
        let matches = self.queries.entry((write, signature)).or_default();
        matches.refresh(&self.world, &wanted[..=read.len()]);

        for archetype in matches.walk(&self.world) {
            if archetype.is_empty() {
                continue;
            }
            let members = archetype.get::<&Member>().expect("every entity is a member");
            let base = (written.column_mut)(archetype).expect("the archetype matched");
            let mut others = [(NonNull::<i64>::dangling(), 0usize, false); 3];
            for (slot, kind) in read.iter().enumerate() {
                let other = self.kinds[usize::from(*kind)];
                let aliased = *kind == write;
                let column = if aliased { base } else { (other.column)(archetype).expect("the archetype matched") };
                others[slot] = (column, other.width, aliased);
            }
            let aliases = others.iter().any(|other| other.2);
            for (row, member) in members.iter().enumerate() {
                let mut copy = [0i64; WIDEST];
                if aliases {
                    let own = unsafe { std::slice::from_raw_parts(base.add(row * written.width).as_ptr(), written.width) };
                    copy[..written.width].copy_from_slice(own);
                }
                let reads: Reads<'_> = std::array::from_fn(|slot| {
                    let (column, width, aliased) = others[slot];
                    if aliased {
                        &copy[..width]
                    } else {
                        unsafe { std::slice::from_raw_parts(column.add(row * width).as_ptr(), width) }
                    }
                });
                let words = unsafe {
                    std::slice::from_raw_parts_mut(base.add(row * written.width).as_ptr(), written.width)
                };
                f(member.key, words, &reads);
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
        let Some(entities) = self.sites.get(&site) else { return };
        let written = self.kinds[usize::from(write)];
        for &entity in entities {
            let found = self.world.entity(entity).expect("the site index names live entities");
            (written.visit)(found, &mut |key, words| {
                let mut copies = [[0i64; WIDEST]; 3];
                let mut widths = [0usize; 3];
                for (slot, kind) in read.iter().enumerate() {
                    let other = self.kinds[usize::from(*kind)];
                    let copy = &mut copies[slot][..other.width];
                    if *kind == write {
                        copy.copy_from_slice(words);
                    } else if !(other.read)(found, copy) {
                        return;
                    }
                    widths[slot] = other.width;
                }
                let reads: Reads<'_> = std::array::from_fn(|slot| &copies[slot][..widths[slot]]);
                f(key, words, &reads);
            });
        }
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let written = self.kinds[usize::from(write)];
        let held = self.kinds[usize::from(carrier_kind)];
        let matches = self.carrying.entry(write).or_default();
        matches.refresh(&self.world, &[TypeId::of::<Carrier>(), (written.id)()]);
        for archetype in matches.walk(&self.world) {
            if archetype.is_empty() {
                continue;
            }
            let carriers = archetype.get::<&Carrier>().expect("the archetype matched");
            let base = (written.column_mut)(archetype).expect("the archetype matched");
            let members = archetype.get::<&Member>().expect("every entity is a member");
            for (row, (member, carrier)) in members.iter().zip(carriers.iter()).enumerate() {
                let carrier = self.world.entity(carrier.0).expect("a carrier link names a live entity");
                let mut copy = [0i64; WIDEST];
                if !(held.read)(carrier, &mut copy[..held.width]) {
                    continue;
                }
                let words = unsafe {
                    std::slice::from_raw_parts_mut(base.add(row * written.width).as_ptr(), written.width)
                };
                f(member.key, words, &copy[..held.width]);
            }
        }
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, mut f: F) {
        let ops = self.kinds[usize::from(kind)];
        for archetype in self.world.archetypes() {
            if archetype.is_empty() {
                continue;
            }
            let Some(base) = (ops.column)(archetype) else { continue };
            let members = archetype.get::<&Member>().expect("every entity is a member");
            for (row, member) in members.iter().enumerate() {
                let words = unsafe { std::slice::from_raw_parts(base.add(row * ops.width).as_ptr(), ops.width) };
                f(member.group, member.key, words);
            }
        }
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        self.tracker.drain(&mut self.world, &mut self.found);
        for entity in self.found.drain(..) {
            out.push(self.world.get::<&Member>(entity).expect("a tracked entity is alive").key);
        }
        out.append(&mut self.lost);
    }
}
