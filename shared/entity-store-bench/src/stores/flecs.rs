use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::slice;

use flecs_ecs::prelude::*;
use flecs_ecs::sys;

use super::Index;
use crate::{Key, KindId, Part, Reads, Store, WIDEST};

#[repr(C)]
#[derive(Clone, Copy)]
struct Identity {
    key: Key,
    group: u32,
}

#[derive(Clone, Copy)]
struct Kind {
    id: u64,
    width: usize,
    sparse: bool,
}

#[derive(Clone, Copy, Default)]
struct Field {
    width: usize,
    sparse: bool,
}

type Pattern = (KindId, [KindId; 3], usize);

pub struct Flecs<const SPARSE: bool, const SWEEP: bool> {
    each: HashMap<Pattern, Query<()>>,
    each_in_site: HashMap<Pattern, Query<()>>,
    each_carried: HashMap<(KindId, KindId), Query<()>>,
    each_member: RefCell<HashMap<KindId, Query<()>>>,
    changes: Query<()>,
    removed: Rc<RefCell<Vec<Key>>>,
    ids: Index<u64>,
    kinds: Vec<Kind>,
    sites: HashMap<u32, u64>,
    site_numbers: HashMap<u64, u32>,
    identity: u64,
    in_site: u64,
    carried_by: u64,
    spawn_ids: Vec<u64>,
    world: World,
}

fn register(world: &World, name: &str, size: usize, alignment: usize) -> u64 {
    let entity = *world.component_untyped_named(name).id();
    let mut desc: sys::ecs_component_desc_t = unsafe { std::mem::zeroed() };
    desc.entity = entity;
    desc.type_.size = i32::try_from(size).expect("a component is small");
    desc.type_.alignment = i32::try_from(alignment).expect("a component is small");
    unsafe { sys::ecs_component_init(world.ptr_mut(), &desc) }
}

fn relation(world: &World, name: &str, traversable: bool) -> u64 {
    let entity = world.entity_named(name).add_trait::<flecs::Exclusive>();
    if traversable {
        entity.add_trait::<flecs::Traversable>();
    }
    *entity.id()
}

fn pair(first: u64, second: u64) -> u64 {
    unsafe { sys::ecs_make_pair(first, second) }
}

unsafe fn column<'a, T, P: ComponentId>(it: &TableIter<true, P>, field: i8, length: usize) -> &'a [T] {
    unsafe { slice::from_raw_parts(it.field_untyped(field).at(0).cast::<T>(), length) }
}

unsafe fn sparse_first(it: &TableIter<true, ()>, index: i8, row: usize, width: usize) -> *mut i64 {
    unsafe { sys::ecs_field_at_w_size(it.iter, width * size_of::<i64>(), index, row as i32).cast::<i64>() }
}

unsafe fn read_words<'a>(it: &TableIter<true, ()>, index: i8, row: usize, field: Field) -> &'a [i64] {
    unsafe {
        let first = if field.sparse {
            sparse_first(it, index, row, field.width).cast_const()
        } else {
            it.field_untyped(index).at(0).cast::<i64>().add(row * field.width)
        };
        slice::from_raw_parts(first, field.width)
    }
}

unsafe fn write_words<'a>(it: &TableIter<true, ()>, index: i8, row: usize, field: Field) -> &'a mut [i64] {
    unsafe {
        let first = if field.sparse {
            sparse_first(it, index, row, field.width)
        } else {
            it.field_untyped_mut(index).at(0).cast_mut().cast::<i64>().add(row * field.width)
        };
        slice::from_raw_parts_mut(first, field.width)
    }
}

fn visit<F: FnMut(Key, &mut [i64], &Reads<'_>)>(it: &mut TableIter<true, ()>, fields: &[Field; 4], f: &mut F) {
    while it.next() {
        let identities: &[Identity] = unsafe { column(it, 0, it.count()) };
        for (row, identity) in identities.iter().enumerate() {
            let written = unsafe { write_words(it, 1, row, fields[0]) };
            let reads: Reads<'_> = std::array::from_fn(|at| match fields[1 + at] {
                Field { width: 0, .. } => &[][..],
                field => unsafe { read_words(it, 2 + at as i8, row, field) },
            });
            f(identity.key, written, &reads);
        }
    }
}

impl<const SPARSE: bool, const SWEEP: bool> Flecs<SPARSE, SWEEP> {
    fn entity(&self, key: Key) -> Option<u64> {
        self.ids.get(&key).copied()
    }

    fn raw(&self) -> *mut sys::ecs_world_t {
        self.world.ptr_mut()
    }

    fn kind(&self, kind: KindId) -> Kind {
        self.kinds[usize::from(kind)]
    }

    fn identity_of(&self, entity: u64) -> Identity {
        unsafe { *sys::ecs_get_id(self.raw(), entity, self.identity).cast::<Identity>() }
    }

    fn target(&self, entity: u64, relation: u64) -> Option<u64> {
        let target = unsafe { sys::ecs_get_target(self.raw(), entity, relation, 0) };
        (target != 0).then_some(target)
    }

    fn site_entity(&mut self, site: u32) -> u64 {
        if let Some(entity) = self.sites.get(&site) {
            return *entity;
        }
        let entity = unsafe { sys::ecs_new(self.world.ptr_mut()) };
        self.sites.insert(site, entity);
        self.site_numbers.insert(entity, site);
        entity
    }

    fn in_chain(&self, from: u64, sought: u64) -> bool {
        std::iter::successors(Some(from), |at| self.target(*at, self.carried_by)).any(|at| at == sought)
    }

    fn set_words(&self, entity: u64, kind: KindId, value: &[i64]) {
        let Kind { id, width, .. } = self.kind(kind);
        let words = &value[..width];
        unsafe { sys::ecs_set_id(self.raw(), entity, id, size_of_val(words), words.as_ptr().cast()) };
    }

    fn tables(&self, id: u64, mut f: impl FnMut(&[Identity])) {
        let mut it = unsafe { sys::ecs_each_id(self.raw(), id) };
        while unsafe { sys::ecs_each_next(&mut it) } {
            let count = usize::try_from(it.count).expect("a count is not negative");
            if count == 0 {
                continue;
            }
            let identities = unsafe {
                let first = sys::ecs_table_get_id(self.raw(), it.table, self.identity, it.offset);
                slice::from_raw_parts(first.cast::<Identity>(), count)
            };
            f(identities);
        }
    }

    fn field(&self, kind: KindId) -> Field {
        let Kind { width, sparse, .. } = self.kind(kind);
        Field { width, sparse }
    }

    fn pattern(&self, write: KindId, read: &[KindId]) -> (Pattern, [Field; 4]) {
        assert!(!read.contains(&write), "kind {write} is written and read in one pass");
        let mut kinds = [0; 3];
        kinds[..read.len()].copy_from_slice(read);
        let mut fields = [Field::default(); 4];
        fields[0] = self.field(write);
        for (field, kind) in fields[1..].iter_mut().zip(read) {
            *field = self.field(*kind);
        }
        ((write, kinds, read.len()), fields)
    }

    fn matching(world: &World, identity: u64, kinds: &[Kind], pattern: Pattern, group: Option<u64>) -> Query<()> {
        let (write, read, reads) = pattern;
        let mut builder = world.query::<()>();
        builder.with(identity).set_in();
        builder.with(kinds[usize::from(write)].id).set_inout();
        for kind in &read[..reads] {
            builder.with(kinds[usize::from(*kind)].id).set_in();
        }
        if let Some(relation) = group {
            builder.group_by(relation);
        }
        builder.set_cached();
        builder.build()
    }
}

impl<const SPARSE: bool, const SWEEP: bool> Store for Flecs<SPARSE, SWEEP> {
    const NAME: &'static str = match (SPARSE, SWEEP) {
        (false, true) => "flecs",
        (true, true) => "flecs-sparse",
        (false, false) => "flecs-no-sweep",
        (true, false) => "flecs-sparse-no-sweep",
    };
    const KINDS: &'static str = if SPARSE {
        "a component per kind, registered from the pack with ecs_component_init; the kinds every individual has and \
         the tracked kind in tables, every other with the DontFragment trait"
    } else {
        "a component per kind, registered from the pack with ecs_component_init; every kind in tables, the library's \
         default storage"
    };
    const RELATIONS: &'static str = "exclusive pairs (InSite, site) and (CarriedBy, carrier), both fragmenting tables; \
         site queries grouped by InSite, carried queries traverse up CarriedBy; group is a field beside the key";
    const TRACKING: &'static str = if SWEEP {
        "a cached query with change detection by table column on the tracked kind, and an OnRemove observer; each \
         tick ecs_delete_empty_tables deletes a table the third time it finds it empty"
    } else {
        "a cached query with change detection by table column on the tracked kind, and an OnRemove observer; empty \
         tables are kept"
    };

    fn new(words: &[u8], everywhere: &[bool], tracked: KindId) -> Self {
        let world = World::new();
        let identity = register(&world, "Identity", size_of::<Identity>(), align_of::<Identity>());
        let dont_fragment = *world.component_id::<flecs::DontFragment>();
        let kinds: Vec<Kind> = words
            .iter()
            .enumerate()
            .map(|(at, width)| {
                let width = usize::from(*width);
                assert!((1..=WIDEST).contains(&width), "a kind is 1 to {WIDEST} words");
                let id = register(&world, &format!("kind_{at}"), width * size_of::<i64>(), align_of::<i64>());
                let sparse = SPARSE && at != usize::from(tracked) && !everywhere[at];
                if sparse {
                    unsafe { sys::ecs_add_id(world.ptr_mut(), id, dont_fragment) };
                }
                Kind { id, width, sparse }
            })
            .collect();
        let in_site = relation(&world, "InSite", false);
        let carried_by = relation(&world, "CarriedBy", true);

        let tracked_id = kinds[usize::from(tracked)].id;
        let changes = {
            let mut builder = world.query::<()>();
            builder.with(identity).set_in();
            builder.with(tracked_id).set_in();
            builder.set_cached();
            builder.detect_changes();
            builder.build()
        };
        let removed = Rc::new(RefCell::new(Vec::new()));
        {
            let removed = Rc::clone(&removed);
            let mut builder = world.observer::<flecs::OnRemove, ()>();
            builder.with(tracked_id).set_in();
            builder.with(identity).set_in();
            builder.run(move |mut it| {
                while it.next() {
                    let identities: &[Identity] = unsafe { column(&it, 1, it.count()) };
                    removed.borrow_mut().extend(identities.iter().map(|identity| identity.key));
                }
            });
        }

        Self {
            each: HashMap::new(),
            each_in_site: HashMap::new(),
            each_carried: HashMap::new(),
            each_member: RefCell::default(),
            changes,
            removed,
            ids: Index::default(),
            kinds,
            sites: HashMap::new(),
            site_numbers: HashMap::new(),
            identity,
            in_site,
            carried_by,
            spawn_ids: Vec::new(),
            world,
        }
    }

    fn len(&self) -> usize {
        self.ids.len()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        assert!(!self.ids.contains_key(&key), "{key} is already realized");
        let in_site = pair(self.in_site, self.site_entity(site));
        let identity = Identity { key, group };
        self.spawn_ids.clear();
        self.spawn_ids.push(self.identity);
        let held = parts.iter().map(|(kind, _)| self.kinds[usize::from(*kind)]);
        self.spawn_ids.extend(held.filter(|kind| !kind.sparse).map(|kind| kind.id));
        self.spawn_ids.push(in_site);
        self.spawn_ids.sort_unstable();
        assert!(self.spawn_ids.windows(2).all(|pair| pair[0] < pair[1]), "an individual is spawned with a kind once");
        let entity = unsafe {
            let table = sys::ecs_table_find(self.raw(), self.spawn_ids.as_ptr(), self.spawn_ids.len() as i32);
            let entity = sys::ecs_new_w_table(self.raw(), table);
            sys::ecs_set_id(self.raw(), entity, self.identity, size_of::<Identity>(), (&raw const identity).cast());
            entity
        };
        for (kind, value) in parts {
            self.set_words(entity, *kind, value);
        }
        self.ids.insert(key, entity);
    }

    fn despawn(&mut self, key: Key) -> bool {
        let Some(entity) = self.ids.remove(&key) else { return false };
        unsafe { sys::ecs_delete(self.raw(), entity) };
        true
    }

    fn contains(&self, key: Key) -> bool {
        self.ids.contains_key(&key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        if let Some(entity) = self.entity(key) {
            self.set_words(entity, kind, value);
        }
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let Some(entity) = self.entity(key) else { return false };
        let id = self.kind(kind).id;
        let there = unsafe { sys::ecs_has_id(self.raw(), entity, id) };
        if there {
            unsafe { sys::ecs_remove_id(self.raw(), entity, id) };
        }
        there
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        self.entity(key).is_some_and(|entity| unsafe { sys::ecs_has_id(self.raw(), entity, self.kind(kind).id) })
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        let Some(entity) = self.entity(key) else { return false };
        let Kind { id, width, .. } = self.kind(kind);
        let found = unsafe { sys::ecs_get_id(self.raw(), entity, id) };
        if found.is_null() {
            return false;
        }
        let words = unsafe { slice::from_raw_parts(found.cast::<i64>(), width) };
        out.copy_from_slice(&words[..out.len()]);
        true
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        let Some(entity) = self.entity(key) else { return };
        for (at, kind) in self.kinds.iter().enumerate() {
            if unsafe { sys::ecs_has_id(self.raw(), entity, kind.id) } {
                out.push(at as KindId);
            }
        }
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        let site = self.target(self.entity(key)?, self.in_site)?;
        self.site_numbers.get(&site).copied()
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.entity(key).map(|entity| self.identity_of(entity).group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        let carrier = self.target(self.entity(key)?, self.carried_by)?;
        Some(self.identity_of(carrier).key)
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let Some(entity) = self.entity(key) else { return };
        let site = self.site_entity(site);
        unsafe { sys::ecs_add_id(self.raw(), entity, pair(self.in_site, site)) };
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let Some(entity) = self.entity(key) else { return };
        let carrier = carrier.and_then(|carrier| self.entity(carrier));
        if let Some(carrier) = carrier.filter(|carrier| !self.in_chain(*carrier, entity)) {
            unsafe { sys::ecs_add_id(self.raw(), entity, pair(self.carried_by, carrier)) };
        } else if let Some(before) = self.target(entity, self.carried_by) {
            unsafe { sys::ecs_remove_id(self.raw(), entity, pair(self.carried_by, before)) };
        }
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        if let Some(carrier) = self.entity(carrier) {
            self.tables(pair(self.carried_by, carrier), |identities| {
                out.extend(identities.iter().map(|identity| identity.key));
            });
        }
    }

    fn keys<F: FnMut(Key)>(&self, mut f: F) {
        self.tables(self.identity, |identities| identities.iter().for_each(|identity| f(identity.key)));
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(site) = self.sites.get(&site) {
            self.tables(pair(self.in_site, *site), |identities| {
                out.extend(identities.iter().map(|identity| identity.key));
            });
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], mut f: F) {
        let (pattern, fields) = self.pattern(write, read);
        let query = self
            .each
            .entry(pattern)
            .or_insert_with(|| Self::matching(&self.world, self.identity, &self.kinds, pattern, None));
        query.run(|mut it| visit(&mut it, &fields, &mut f));
    }

    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        &mut self,
        site: u32,
        write: KindId,
        read: &[KindId],
        mut f: F,
    ) {
        let Some(site) = self.sites.get(&site).copied() else { return };
        let (pattern, fields) = self.pattern(write, read);
        let query = self
            .each_in_site
            .entry(pattern)
            .or_insert_with(|| Self::matching(&self.world, self.identity, &self.kinds, pattern, Some(self.in_site)));
        query.set_group(site).run(|mut it| visit(&mut it, &fields, &mut f));
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, mut f: F) {
        let written = self.field(write);
        let held = self.field(carrier_kind);
        let written_id = self.kind(write).id;
        let held_id = self.kind(carrier_kind).id;
        let query = self.each_carried.entry((write, carrier_kind)).or_insert_with(|| {
            let mut builder = self.world.query::<()>();
            builder.with(self.identity).set_in();
            builder.with(written_id).set_inout();
            builder.with(held_id).up_id(self.carried_by).set_in();
            builder.set_cached();
            builder.build()
        });
        query.run(|mut it| {
            while it.next() {
                let identities: &[Identity] = unsafe { column(&it, 0, it.count()) };
                for (row, identity) in identities.iter().enumerate() {
                    let target = unsafe { write_words(&it, 1, row, written) };
                    let source = unsafe { read_words(&it, 2, if held.sparse { row } else { 0 }, held) };
                    f(identity.key, target, source);
                }
            }
        });
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, mut f: F) {
        let field = self.field(kind);
        let id = self.kind(kind).id;
        let mut queries = self.each_member.borrow_mut();
        let query = queries.entry(kind).or_insert_with(|| {
            let mut builder = self.world.query::<()>();
            builder.with(self.identity).set_in();
            builder.with(id).set_in();
            builder.set_cached();
            builder.build()
        });
        query.run(|mut it| {
            while it.next() {
                let identities: &[Identity] = unsafe { column(&it, 0, it.count()) };
                for (row, identity) in identities.iter().enumerate() {
                    f(identity.group, identity.key, unsafe { read_words(&it, 1, row, field) });
                }
            }
        });
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        out.append(&mut self.removed.borrow_mut());
        self.changes.run(|mut it| {
            while it.next() {
                if it.is_changed() {
                    let identities: &[Identity] = unsafe { column(&it, 0, it.count()) };
                    out.extend(identities.iter().map(|identity| identity.key));
                }
            }
        });
    }

    fn tidy(&mut self) {
        if SWEEP {
            let sweep =
                sys::ecs_delete_empty_tables_desc_t { clear_generation: 1, delete_generation: 2, time_budget_seconds: 0.0 };
            unsafe { sys::ecs_delete_empty_tables(self.raw(), &raw const sweep) };
        }
    }
}
