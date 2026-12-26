use std::any::TypeId;
use std::num::NonZeroU64;
use std::ptr::NonNull;

use edict::bundle::DynamicBundle;
use edict::component::{Component, ComponentBorrow};
use edict::entity::{EntityId, IdRange, OneRangeAllocator};
use edict::epoch::EpochId;
use edict::query::{BorrowOne, DefaultQuery, Entities, Modified, Read, With, Write};
use edict::relation::{ExclusiveRelation, Related, Relates, Relation};
use edict::world::World;

use super::Index;
use crate::{Key, KindId, Part, Reads, Store, WIDEST};

const BANK: usize = 64;
const ALLOCATED_FROM: u64 = 1 << 63;

#[repr(transparent)]
struct Slot<const N: usize, const W: usize>([i64; W]);

impl<const N: usize, const W: usize> Component for Slot<N, W> {
    fn borrows() -> Vec<ComponentBorrow> {
        let words = ComponentBorrow::make::<[i64]>(
            |ptr, _| unsafe { &ptr.cast::<Self>().as_ref().0 },
            Some(|ptr, _| unsafe { &mut ptr.cast::<Self>().as_mut().0 }),
        );
        vec![ComponentBorrow::auto::<Self>(), words]
    }
}

#[derive(Clone, Copy)]
struct Place {
    site: u32,
    group: u32,
}

impl Component for Place {}

#[derive(Clone, Copy)]
struct InSite;

impl Relation for InSite {
    const EXCLUSIVE: bool = true;
}

impl ExclusiveRelation for InSite {}

#[derive(Clone, Copy)]
struct CarriedBy;

impl Relation for CarriedBy {
    const EXCLUSIVE: bool = true;
}

impl ExclusiveRelation for CarriedBy {}

#[derive(Clone, Copy)]
struct Ops {
    ty: TypeId,
    size: usize,
    register: fn(&mut World),
    insert: fn(&mut World, EntityId, &[i64]),
    has: fn(&World, EntityId) -> bool,
    changed: fn(&mut World, EpochId, &mut Vec<Key>),
}

fn ops<const N: usize, const W: usize>() -> Ops {
    Ops {
        ty: TypeId::of::<Slot<N, W>>(),
        size: size_of::<Slot<N, W>>(),
        register: |world| world.ensure_component_registered::<Slot<N, W>>(),
        insert: |world, id, value| {
            let mut words = [0i64; W];
            words.copy_from_slice(&value[..W]);
            let _ = world.insert(id, Slot::<N, W>(words));
        },
        has: |world, id| world.try_has_component::<Slot<N, W>>(id).unwrap_or(false),
        changed: |world, since, out| {
            let query = (Entities, Modified::<With<Slot<N, W>>>::new(since));
            out.extend(world.view_with_mut(query).into_iter().map(|(entity, ())| key_of(entity.id())));
        },
    }
}

macro_rules! bank {
    ($($at:literal)*) => {
        [$([ops::<$at, 1>(), ops::<$at, 2>(), ops::<$at, 3>(), ops::<$at, 4>()]),*]
    };
}

fn bank() -> [[Ops; WIDEST]; BANK] {
    bank!(
        0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
        16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
        32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47
        48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63
    )
}

struct Arrival<'a> {
    place: Place,
    ids: &'a [TypeId],
    slots: &'a [Ops],
    parts: &'a [Part],
}

unsafe impl DynamicBundle for Arrival<'_> {
    fn valid(&self) -> bool {
        self.ids.iter().enumerate().all(|(at, id)| !self.ids[..at].contains(id))
    }

    fn contains_id(&self, ty: TypeId) -> bool {
        self.ids.contains(&ty)
    }

    fn with_ids<R>(&self, f: impl FnOnce(&[TypeId]) -> R) -> R {
        f(self.ids)
    }

    fn put(self, mut f: impl FnMut(NonNull<u8>, TypeId, usize)) {
        let mut place = self.place;
        f(NonNull::from(&mut place).cast(), self.ids[0], size_of::<Place>());
        for ((kind, words), ty) in self.parts.iter().zip(&self.ids[1..]) {
            let mut words = *words;
            f(NonNull::from(&mut words).cast(), *ty, self.slots[usize::from(*kind)].size);
        }
    }
}

fn id_of(key: Key) -> EntityId {
    assert!(key < ALLOCATED_FROM - 1, "{key} is in the range kept for sites");
    EntityId::from_bits(key + 1).expect("a key plus one is not zero")
}

fn key_of(id: EntityId) -> Key {
    id.bits() - 1
}

pub struct Edict {
    world: World,
    slots: Vec<Ops>,
    tracked: KindId,
    sites: Index<EntityId>,
    len: usize,
    since: EpochId,
    gone: Vec<Key>,
}

impl Edict {
    fn slot(&self, kind: KindId) -> Ops {
        self.slots[usize::from(kind)]
    }

    fn place(&self, key: Key) -> Option<Place> {
        self.world.view::<&Place>().try_map(id_of(key), |place| *place).ok()
    }

    fn site_entity(&mut self, site: u32) -> EntityId {
        let world = &mut self.world;
        *self.sites.entry(u64::from(site)).or_insert_with(|| world.spawn_empty().id())
    }

    fn enter_site(&mut self, id: EntityId, site: u32) {
        let at = self.site_entity(site);
        self.world.insert_relation(id, InSite, at).expect("both entities are alive");
    }

    fn target_of<R: ExclusiveRelation>(&self, id: EntityId) -> Option<EntityId> {
        let view = self.world.view_with(Relates::<With<R>>::default_query());
        view.try_map(id, |mut targets| targets.next().map(|target| target.id())).ok().flatten()
    }

    fn origins_of<R: Relation>(&self, id: EntityId, out: &mut Vec<Key>) {
        let view = self.world.view_with(Related::<With<R>>::default_query());
        let _ = view.try_map(id, |origins| out.extend(origins.map(|origin| key_of(origin.id()))));
    }
}

macro_rules! by_arity {
    ($read:expr, $walk:ident, $($given:tt)*) => {
        match *$read {
            [] => $walk!($($given)*;),
            [a] => $walk!($($given)*; a),
            [a, b] => $walk!($($given)*; a b),
            [a, b, c] => $walk!($($given)*; a b c),
            _ => panic!("a rule reads at most three kinds"),
        }
    };
}

macro_rules! reads {
    ($($kind:ident)*) => {{
        let found: &[&[i64]] = &[$($kind),*];
        let mut reads: Reads<'_> = [&[], &[], &[]];
        reads[..found.len()].copy_from_slice(found);
        reads
    }};
}

macro_rules! walk_all {
    ($store:ident, $write:ident, $f:ident; $($kind:ident)*) => {{
        let query = (
            Entities,
            BorrowOne::<Write<[i64]>>::new($store.slot($write).ty),
            $(BorrowOne::<Read<[i64]>>::new($store.slot($kind).ty),)*
        );
        $store.world.view_with_mut(query).into_iter().for_each(|(entity, words, $($kind,)*)| {
            let reads = reads!($($kind)*);
            $f(key_of(entity.id()), words, &reads);
        });
    }};
}

macro_rules! walk_site {
    ($store:ident, $at:ident, $write:ident, $f:ident; $($kind:ident)*) => {{
        let query = (
            Entities,
            BorrowOne::<Write<[i64]>>::new($store.slot($write).ty),
            $(BorrowOne::<Read<[i64]>>::new($store.slot($kind).ty),)*
        );
        let residents = $store.world.view_with(Related::<With<InSite>>::default_query());
        let mut rows = $store.world.view_with(query);
        let _ = residents.try_map($at, |origins| {
            for origin in origins {
                let id = origin.id();
                let _ = rows.try_map_mut(id, |(_, words, $($kind,)*)| {
                    let reads = reads!($($kind)*);
                    $f(key_of(id), words, &reads);
                });
            }
        });
    }};
}

impl Store for Edict {
    const NAME: &'static str = "edict";
    const KINDS: &'static str = "a bank of 64 by 4 slot types, one for each width; the pack maps onto it and queries choose a slot with BorrowOne";
    const RELATIONS: &'static str =
        "exclusive relations InSite and CarriedBy, the site number and group in a component; a key plus one is the EntityId";
    const TRACKING: &'static str = "epochs through a Modified query, and a list of keys for removals";

    fn new(words: &[u8], _everywhere: &[bool], tracked: KindId) -> Self {
        assert!(words.len() <= BANK, "the slot bank holds {BANK} kinds");
        let range = IdRange {
            start: NonZeroU64::new(ALLOCATED_FROM).expect("not zero"),
            end: NonZeroU64::MAX,
        };
        let mut world = World::builder().with_id_range_allocator(Box::new(OneRangeAllocator::new(range))).build();
        let bank = bank();
        let slots: Vec<Ops> =
            words.iter().enumerate().map(|(kind, width)| bank[kind][usize::from(*width) - 1]).collect();
        world.ensure_component_registered::<Place>();
        for slot in &slots {
            (slot.register)(&mut world);
        }
        let since = world.epoch();
        Self {
            world,
            slots,
            tracked,
            sites: Index::default(),
            len: 0,
            since,
            gone: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        let id = id_of(key);
        let mut ids = [TypeId::of::<Place>(); BANK + 1];
        for (to, (kind, _)) in ids[1..].iter_mut().zip(parts) {
            *to = self.slot(*kind).ty;
        }
        self.world.spawn_at(id, ());
        self.enter_site(id, site);
        let arrival = Arrival { place: Place { site, group }, ids: &ids[..=parts.len()], slots: &self.slots, parts };
        self.world.insert_external_bundle(id, arrival).expect("the entity is alive");
        self.len += 1;
    }

    fn despawn(&mut self, key: Key) -> bool {
        let tracked = self.has(key, self.tracked);
        if self.world.despawn(id_of(key)).is_err() {
            return false;
        }
        self.len -= 1;
        if tracked {
            self.gone.push(key);
        }
        true
    }

    fn contains(&self, key: Key) -> bool {
        self.world.is_alive(id_of(key))
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        (self.slot(kind).insert)(&mut self.world, id_of(key), value);
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        if !self.has(key, kind) {
            return false;
        }
        self.world.drop_erased(id_of(key), self.slot(kind).ty).expect("the entity is alive");
        if kind == self.tracked {
            self.gone.push(key);
        }
        true
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        (self.slot(kind).has)(&self.world, id_of(key))
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        let view = self.world.view_with(BorrowOne::<Read<[i64]>>::new(self.slot(kind).ty));
        view.try_map(id_of(key), |words| out.copy_from_slice(&words[..out.len()])).is_ok()
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        let id = id_of(key);
        out.extend(
            self.slots
                .iter()
                .enumerate()
                .filter(|(_, slot)| (slot.has)(&self.world, id))
                .map(|(kind, _)| kind as KindId),
        );
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        self.place(key).map(|place| place.site)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.place(key).map(|place| place.group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        self.target_of::<CarriedBy>(id_of(key)).map(key_of)
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let id = id_of(key);
        let Ok(place) = self.world.get::<&mut Place>(id) else { return };
        if place.site == site {
            return;
        }
        place.site = site;
        self.enter_site(id, site);
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let id = id_of(key);
        if !self.world.is_alive(id) {
            return;
        }
        match carrier.map(id_of).filter(|carrier| self.world.is_alive(*carrier)) {
            Some(carrier) => {
                self.world.insert_relation(id, CarriedBy, carrier).expect("both entities are alive");
            }
            None => {
                if let Some(before) = self.target_of::<CarriedBy>(id) {
                    self.world.remove_relation::<CarriedBy>(id, before).expect("both entities are alive");
                }
            }
        }
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        self.origins_of::<CarriedBy>(id_of(carrier), out);
    }

    fn keys<F: FnMut(Key)>(&self, mut f: F) {
        let view = self.world.view_with((Entities, With::<Place>::default_query()));
        view.iter().for_each(|(entity, ())| f(key_of(entity.id())));
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(at) = self.sites.get(&u64::from(site)) {
            self.origins_of::<InSite>(*at, out);
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        by_arity!(read, walk_all, self, write, f);
    }

    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        &mut self,
        site: u32,
        write: KindId,
        read: &[KindId],
        mut f: F,
    ) {
        let Some(at) = self.sites.get(&u64::from(site)).copied() else { return };
        by_arity!(read, walk_site, self, at, write, f);
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let carriers = self.world.view_with((
            BorrowOne::<Read<[i64]>>::new(self.slot(carrier_kind).ty),
            Related::<With<CarriedBy>>::default_query(),
        ));
        let mut objects = self.world.view_with((
            Relates::<With<CarriedBy>>::default_query(),
            BorrowOne::<Write<[i64]>>::new(self.slot(write).ty),
        ));
        for (held, origins) in carriers.iter() {
            for origin in origins {
                let id = origin.id();
                let _ = objects.try_map_mut(id, |(_, words)| {
                    f(key_of(id), words, held);
                });
            }
        }
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, mut f: F) {
        let query = (Entities, <Read<Place> as DefaultQuery>::default_query(), BorrowOne::<Read<[i64]>>::new(self.slot(kind).ty));
        let view = self.world.view_with(query);
        view.iter().for_each(|(entity, place, words)| f(place.group, key_of(entity.id()), words));
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        let changed = self.slot(self.tracked).changed;
        changed(&mut self.world, self.since, out);
        out.append(&mut self.gone);
        self.since = self.world.epoch();
    }
}
