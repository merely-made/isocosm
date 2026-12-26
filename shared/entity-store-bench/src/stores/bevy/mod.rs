use std::alloc::Layout;
use std::cell::{RefCell, UnsafeCell};
use std::ptr::NonNull;
use std::slice;

use bevy_ecs::archetype::{ArchetypeEntity, Archetypes};
use bevy_ecs::change_detection::Tick;
use bevy_ecs::component::{ComponentCloneBehavior, ComponentDescriptor, ComponentId, StorageType};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::{Component, Entity, Resource, World};
use bevy_ecs::ptr::OwningPtr;
use bevy_ecs::query::{QueryBuilder, QueryState};
use bevy_ecs::relationship::RelationshipTarget;
use bevy_ecs::storage::{Column, ComponentSparseSet, Storages, Table, Tables};
use bevy_ecs::world::{DeferredWorld, FilteredEntityMut};

use super::Index;
use crate::{Key, KindId, Part, Reads, Store, WIDEST};

mod walk;

use walk::{Slot, stretches, values};

#[derive(Component, Clone, Copy)]
struct Realized {
    key: Key,
    group: u32,
}

#[derive(Component)]
struct Site(u32);

#[derive(Component)]
#[relationship(relationship_target = Occupants)]
struct InSite(Entity);

#[derive(Component)]
#[relationship_target(relationship = InSite)]
struct Occupants(Vec<Entity>);

#[derive(Component, Clone, Copy)]
#[relationship(relationship_target = Carrying, allow_self_referential)]
struct CarriedBy(Entity);

#[derive(Component)]
#[relationship_target(relationship = CarriedBy)]
struct Carrying(Vec<Entity>);

#[derive(Resource, Default)]
struct Gone(Vec<Key>);

fn record_removal(mut world: DeferredWorld, context: HookContext) {
    if let Some(key) = world.get::<Realized>(context.entity).map(|realized| realized.key) {
        world.resource_mut::<Gone>().0.push(key);
    }
}

#[derive(Clone, Copy)]
struct Kind {
    id: ComponentId,
    width: usize,
    sparse: bool,
}

type Matched = QueryState<FilteredEntityMut<'static, 'static>>;

struct Ids {
    realized: ComponentId,
    in_site: ComponentId,
    carried_by: ComponentId,
}

pub struct Bevy<const SPARSE: bool> {
    world: World,
    kinds: Vec<Kind>,
    kind_of: Vec<Option<KindId>>,
    tracked: KindId,
    ids: Ids,
    entities: Index<Entity>,
    sites: Index<Entity>,
    queries: Index<Matched>,
    carried_queries: Index<Matched>,
    members: Vec<RefCell<Matched>>,
    listed: Vec<Entity>,
    spawning: Vec<ComponentId>,
    values: Vec<[i64; WIDEST]>,
}

fn packed(write: KindId, read: &[KindId]) -> u64 {
    read.iter()
        .enumerate()
        .fold(u64::from(write), |packed, (at, kind)| packed | (u64::from(*kind) + 1) << (16 * (at + 1)))
}

impl<const SPARSE: bool> Bevy<SPARSE> {
    fn entity(&self, key: Key) -> Option<Entity> {
        self.entities.get(&key).copied()
    }

    fn key_of(&self, entity: Entity) -> Key {
        self.world.get::<Realized>(entity).expect("a related entity is realized").key
    }

    fn site_entity(&mut self, site: u32) -> Entity {
        let world = &mut self.world;
        *self.sites.entry(u64::from(site)).or_insert_with(|| world.spawn(Site(site)).id())
    }

    fn occupants(&self, site: u32) -> Option<&Occupants> {
        self.sites.get(&u64::from(site)).and_then(|entity| self.world.get::<Occupants>(*entity))
    }
}

impl<const SPARSE: bool> Store for Bevy<SPARSE> {
    const NAME: &'static str = if SPARSE { "bevy-sparse" } else { "bevy" };
    const KINDS: &'static str = if SPARSE {
        "registered from the pack with register_component_with_descriptor, kinds every individual has in tables and \
         the others in sparse sets; each kind's single-component bundle registered before any spawn"
    } else {
        "registered from the pack with register_component_with_descriptor, all in tables; each kind's \
         single-component bundle registered before any spawn"
    };
    const RELATIONS: &'static str = "Relationship components to the carrier and to an entity for each site, their \
        bundles registered before any spawn; group is a field";
    const TRACKING: &'static str = if SPARSE {
        "change ticks in table columns and sparse sets, stamped by hand in each and each_carried; an on_remove hook \
         for removals"
    } else {
        "change ticks in table columns, stamped by hand in each and each_carried; an on_remove hook for removals"
    };

    fn new(words: &[u8], everywhere: &[bool], tracked: KindId) -> Self {
        let mut world = World::new();
        let kinds: Vec<Kind> = words
            .iter()
            .zip(everywhere)
            .enumerate()
            .map(|(at, (width, everywhere))| {
                let width = usize::from(*width);
                assert!((1..=WIDEST).contains(&width), "a kind is 1 to {WIDEST} words");
                let layout = Layout::array::<i64>(width).expect("a few words have a layout");
                let sparse = SPARSE && !everywhere;
                let descriptor = unsafe {
                    ComponentDescriptor::new_with_layout(
                        format!("kind {at}"),
                        if sparse { StorageType::SparseSet } else { StorageType::Table },
                        layout,
                        None,
                        true,
                        false,
                        ComponentCloneBehavior::Ignore,
                        None,
                    )
                };
                Kind { id: world.register_component_with_descriptor(descriptor), width, sparse }
            })
            .collect();
        let mut kind_of = Vec::new();
        for (at, kind) in kinds.iter().enumerate() {
            kind_of.resize(kind_of.len().max(kind.id.index() + 1), None);
            kind_of[kind.id.index()] = Some(at as KindId);
        }
        world
            .register_component_hooks_by_id(kinds[usize::from(tracked)].id)
            .expect("the kind was just registered")
            .on_remove(record_removal);
        world.insert_resource(Gone::default());
        let ids = Ids {
            realized: world.register_component::<Realized>(),
            in_site: world.register_component::<InSite>(),
            carried_by: world.register_component::<CarriedBy>(),
        };
        register_bundles_early(&mut world, &kinds);
        let members = kinds
            .iter()
            .map(|kind| {
                RefCell::new(QueryBuilder::new(&mut world).ref_id(ids.realized).ref_id(kind.id).build())
            })
            .collect();
        Self {
            world,
            kinds,
            kind_of,
            tracked,
            ids,
            entities: Index::default(),
            sites: Index::default(),
            queries: Index::default(),
            carried_queries: Index::default(),
            members,
            listed: Vec::new(),
            spawning: Vec::new(),
            values: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.entities.len()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        let mut realized = Realized { key, group };
        let mut in_site = InSite(self.site_entity(site));
        self.spawning.clear();
        self.spawning.extend([self.ids.realized, self.ids.in_site]);
        self.spawning.extend(parts.iter().map(|(kind, _)| self.kinds[usize::from(*kind)].id));
        self.values.clear();
        self.values.extend(parts.iter().map(|(_, value)| *value));
        let pointers = [NonNull::from(&mut realized).cast::<u8>(), NonNull::from(&mut in_site).cast::<u8>()]
            .into_iter()
            .chain(self.values.iter_mut().map(|value| NonNull::from(value).cast::<u8>()))
            .map(|pointer| unsafe { OwningPtr::new(pointer) });
        let mut entity = self.world.spawn_empty();
        unsafe { entity.insert_by_ids(&self.spawning, pointers) };
        let entity = entity.id();
        assert!(self.entities.insert(key, entity).is_none(), "{key} is already realized");
    }

    fn despawn(&mut self, key: Key) -> bool {
        let Some(entity) = self.entities.remove(&key) else { return false };
        self.world.despawn(entity)
    }

    fn contains(&self, key: Key) -> bool {
        self.entities.contains_key(&key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        let Some(entity) = self.entity(key) else { return };
        let kind = self.kinds[usize::from(kind)];
        let mut whole = [0i64; WIDEST];
        whole[..value.len()].copy_from_slice(value);
        let pointer = unsafe { OwningPtr::new(NonNull::from(&mut whole).cast::<u8>()) };
        unsafe { self.world.entity_mut(entity).insert_by_id(kind.id, pointer) };
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let Some(entity) = self.entity(key) else { return false };
        let id = self.kinds[usize::from(kind)].id;
        let mut entity = self.world.entity_mut(entity);
        if !entity.contains_id(id) {
            return false;
        }
        entity.remove_by_id(id);
        true
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        let id = self.kinds[usize::from(kind)].id;
        self.entity(key).is_some_and(|entity| self.world.entity(entity).contains_id(id))
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        let kind = self.kinds[usize::from(kind)];
        let Some(entity) = self.entity(key) else { return false };
        let Some(pointer) = self.world.get_by_id(entity, kind.id) else { return false };
        let words = unsafe { slice::from_raw_parts(pointer.as_ptr().cast::<i64>(), kind.width) };
        out.copy_from_slice(&words[..out.len()]);
        true
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        let Some(entity) = self.entity(key) else { return };
        let entity = self.world.entity(entity);
        let held = entity.archetype().components();
        out.extend(held.iter().filter_map(|id| self.kind_of.get(id.index()).copied().flatten()));
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        let site = self.world.get::<InSite>(self.entity(key)?)?.0;
        self.world.get::<Site>(site).map(|site| site.0)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.world.get::<Realized>(self.entity(key)?).map(|realized| realized.group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        let carrier = self.world.get::<CarriedBy>(self.entity(key)?)?.0;
        Some(self.key_of(carrier))
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let Some(entity) = self.entity(key) else { return };
        let site = self.site_entity(site);
        if self.world.get::<InSite>(entity).is_some_and(|before| before.0 != site) {
            self.world.entity_mut(entity).insert(InSite(site));
        }
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let Some(entity) = self.entity(key) else { return };
        let carrier = carrier.and_then(|carrier| self.entity(carrier));
        let mut entity = self.world.entity_mut(entity);
        match carrier {
            Some(carrier) => entity.insert(CarriedBy(carrier)),
            None => entity.remove::<CarriedBy>(),
        };
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        if let Some(carrying) = self.entity(carrier).and_then(|entity| self.world.get::<Carrying>(entity)) {
            out.extend(carrying.iter().map(|object| self.key_of(object)));
        }
    }

    fn keys<F: FnMut(Key)>(&self, mut f: F) {
        for table in self.world.storages().tables.iter() {
            if table.is_empty() || !table.has_column(self.ids.realized) {
                continue;
            }
            for realized in unsafe { values::<Realized>(table, self.ids.realized) } {
                f(unsafe { (*realized.get()).key });
            }
        }
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(occupants) = self.occupants(site) {
            out.extend(occupants.iter().map(|entity| self.key_of(entity)));
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        assert!(!read.contains(&write), "the written kind is not also read");
        let written = self.kinds[usize::from(write)];
        let mut held: [Option<Kind>; 3] = [None; 3];
        for (held, kind) in held.iter_mut().zip(read) {
            *held = Some(self.kinds[usize::from(*kind)]);
        }
        let dense = !written.sparse && held.iter().flatten().all(|kind| !kind.sparse);
        let query = self
            .queries
            .entry(packed(write, read))
            .or_insert_with(|| build(&mut self.world, &self.kinds, self.ids.realized, write, read));
        query.update_archetypes(&self.world);
        let cell = self.world.as_unsafe_world_cell();
        let now = cell.change_tick();
        let storages = unsafe { cell.storages() };
        for stretch in stretches(query, dense, cell.archetypes(), &storages.tables) {
            let members = unsafe { values::<Realized>(stretch.table, self.ids.realized) };
            let target = unsafe { Slot::of(storages, stretch.table, written) };
            let others =
                held.map(|held| held.map(|kind| (unsafe { Slot::of(storages, stretch.table, kind) }, kind.width)));
            for place in stretch.places() {
                let reads: Reads<'_> = others.map(|other| {
                    other.map_or(&[][..], |(slot, width)| unsafe {
                        slice::from_raw_parts(slot.shared(place, width), width)
                    })
                });
                let key = unsafe { (*members[place.row].get()).key };
                let (value, tick) = unsafe { target.unique(place, written.width) };
                let value = unsafe { slice::from_raw_parts_mut(value, written.width) };
                f(key, value, &reads);
                unsafe { *tick.get() = now };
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
        assert!(!read.contains(&write), "the written kind is not also read");
        let mut listed = std::mem::take(&mut self.listed);
        listed.clear();
        if let Some(occupants) = self.occupants(site) {
            listed.extend(occupants.iter());
        }
        let written = self.kinds[usize::from(write)];
        let realized = self.ids.realized;
        let query = self
            .queries
            .entry(packed(write, read))
            .or_insert_with(|| build(&mut self.world, &self.kinds, realized, write, read));
        let mut found = query.iter_many_mut(&mut self.world, listed.iter().copied());
        while let Some(item) = found.fetch_next() {
            let Ok(mut entity) = item else { continue };
            let key = unsafe { entity.get_by_id(realized).expect("the query reads it").deref::<Realized>() }.key;
            let mut copies = [[0i64; WIDEST]; 3];
            let mut widths = [0usize; 3];
            for (at, kind) in read.iter().enumerate() {
                let kind = self.kinds[usize::from(*kind)];
                let pointer = entity.get_by_id(kind.id).expect("the query requires it");
                let held = unsafe { slice::from_raw_parts(pointer.as_ptr().cast::<i64>(), kind.width) };
                copies[at][..kind.width].copy_from_slice(held);
                widths[at] = kind.width;
            }
            let reads: Reads<'_> = [&copies[0][..widths[0]], &copies[1][..widths[1]], &copies[2][..widths[2]]];
            let pointer = entity.get_mut_by_id(written.id).expect("the query requires it").into_inner();
            let value = unsafe { slice::from_raw_parts_mut(pointer.as_ptr().cast::<i64>(), written.width) };
            f(key, value, &reads);
        }
        self.listed = listed;
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let written = self.kinds[usize::from(write)];
        let held = self.kinds[usize::from(carrier_kind)];
        let query = self.carried_queries.entry(u64::from(write)).or_insert_with(|| {
            QueryBuilder::<FilteredEntityMut>::new(&mut self.world)
                .ref_id(self.ids.realized)
                .ref_id(self.ids.carried_by)
                .mut_id(written.id)
                .build()
        });
        query.update_archetypes(&self.world);
        let cell = self.world.as_unsafe_world_cell();
        let now = cell.change_tick();
        let storages = unsafe { cell.storages() };
        for stretch in stretches(query, !written.sparse, cell.archetypes(), &storages.tables) {
            let members = unsafe { values::<Realized>(stretch.table, self.ids.realized) };
            let carriers = unsafe { values::<CarriedBy>(stretch.table, self.ids.carried_by) };
            let target = unsafe { Slot::of(storages, stretch.table, written) };
            for place in stretch.places() {
                let carrier = unsafe { (*carriers[place.row].get()).0 };
                let Ok(carrier) = cell.get_entity(carrier) else { continue };
                let Some(pointer) = (unsafe { carrier.get_by_id(held.id) }) else { continue };
                let mut copy = [0i64; WIDEST];
                copy[..held.width]
                    .copy_from_slice(unsafe { slice::from_raw_parts(pointer.as_ptr().cast::<i64>(), held.width) });
                let key = unsafe { (*members[place.row].get()).key };
                let (value, tick) = unsafe { target.unique(place, written.width) };
                let value = unsafe { slice::from_raw_parts_mut(value, written.width) };
                f(key, value, &copy[..held.width]);
                unsafe { *tick.get() = now };
            }
        }
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, mut f: F) {
        let held = self.kinds[usize::from(kind)];
        let mut query = self.members[usize::from(kind)].borrow_mut();
        query.update_archetypes(&self.world);
        let storages = self.world.storages();
        for stretch in stretches(&query, !held.sparse, self.world.archetypes(), &storages.tables) {
            let members = unsafe { values::<Realized>(stretch.table, self.ids.realized) };
            let source = unsafe { Slot::of(storages, stretch.table, held) };
            for place in stretch.places() {
                let member = unsafe { *members[place.row].get() };
                let value = unsafe { slice::from_raw_parts(source.shared(place, held.width), held.width) };
                f(member.group, member.key, value);
            }
        }
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        let last = self.world.last_change_tick();
        let now = self.world.change_tick();
        let held = self.kinds[usize::from(self.tracked)];
        let query = self.members[usize::from(self.tracked)].get_mut();
        query.update_archetypes(&self.world);
        let storages = self.world.storages();
        for stretch in stretches(query, !held.sparse, self.world.archetypes(), &storages.tables) {
            let members = unsafe { values::<Realized>(stretch.table, self.ids.realized) };
            let source = unsafe { Slot::of(storages, stretch.table, held) };
            for place in stretch.places() {
                if unsafe { *source.changed(place).get() }.is_newer_than(last, now) {
                    out.push(unsafe { (*members[place.row].get()).key });
                }
            }
        }
        out.append(&mut self.world.resource_mut::<Gone>().0);
        self.world.clear_trackers();
        self.world.check_change_ticks();
    }
}

fn register_bundles_early(world: &mut World, kinds: &[Kind]) {
    let target = world.spawn_empty().id();
    let source = world.spawn_empty().id();
    let mut entity = world.entity_mut(source);
    entity.insert(InSite(target));
    entity.insert(CarriedBy(target));
    entity.remove::<CarriedBy>();
    entity.remove::<InSite>();
    for kind in kinds {
        let mut zero = [0i64; WIDEST];
        let pointer = unsafe { OwningPtr::new(NonNull::from(&mut zero).cast::<u8>()) };
        let mut entity = world.entity_mut(source);
        unsafe { entity.insert_by_id(kind.id, pointer) };
        entity.remove_by_id(kind.id);
    }
    world.despawn(source);
    world.despawn(target);
    world.clear_trackers();
}

fn build(
    world: &mut World,
    kinds: &[Kind],
    realized: ComponentId,
    write: KindId,
    read: &[KindId],
) -> QueryState<FilteredEntityMut<'static, 'static>> {
    let mut builder = QueryBuilder::<FilteredEntityMut>::new(world);
    builder.ref_id(realized).mut_id(kinds[usize::from(write)].id);
    for kind in read {
        builder.ref_id(kinds[usize::from(*kind)].id);
    }
    builder.build()
}
