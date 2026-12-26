mod grain;
mod rows;

use std::collections::BTreeMap;

use shipyard::{Component, EntityId, Get, IntoIter, View, ViewMut, World, track};

use self::grain::{Shape, Shaped, Tracked};
use self::rows::{Hauled, Roll, Root, Row, walk};
use super::Index;
use crate::{Key, KindId, Part, Reads, Store, WIDEST};

struct Member {
    key: Key,
    site: u32,
    group: u32,
    carrier: Option<EntityId>,
}

impl Component for Member {
    type Tracking = track::Untracked;
}

pub struct Shipyard {
    world: World,
    shapes: Vec<Shape>,
    ids: Index<EntityId>,
    sites: BTreeMap<u32, Vec<EntityId>>,
    carried: BTreeMap<EntityId, Vec<EntityId>>,
}

fn enrol(list: &mut Vec<EntityId>, id: EntityId) {
    if let Err(at) = list.binary_search(&id) {
        list.insert(at, id);
    }
}

fn strike(list: &mut Vec<EntityId>, id: EntityId) {
    if let Ok(at) = list.binary_search(&id) {
        list.remove(at);
    }
}

impl Shipyard {
    fn id(&self, key: Key) -> Option<EntityId> {
        self.ids.get(&key).copied()
    }

    fn shape(&self, kind: KindId) -> Shape {
        self.shapes[usize::from(kind)]
    }

    fn members(&self) -> View<'_, Member> {
        self.world.borrow::<View<Member>>().expect("the members are free to read")
    }

    fn members_mut(&self) -> ViewMut<'_, Member> {
        self.world.borrow::<ViewMut<Member>>().expect("the members are free to write")
    }

    fn member<T>(&self, key: Key, take: impl FnOnce(&Member) -> T) -> Option<T> {
        let id = self.id(key)?;
        let members = self.members();
        Some(take((&members).get(id).expect("a realized entity is a member")))
    }

    fn attach(&self, id: EntityId, key: Key, kind: KindId, value: &[i64]) {
        (self.shape(kind).attach)(&self.world, kind, id, key, value);
    }

    fn holds(&self, id: EntityId, kind: KindId) -> bool {
        (self.shape(kind).holds)(&self.world, kind, id)
    }

    fn drop_carrier(&mut self, id: EntityId) {
        let before = {
            let mut members = self.members_mut();
            (&mut members).get(id).expect("a realized entity is a member").carrier.take()
        };
        if let Some(before) = before
            && let Some(objects) = self.carried.get_mut(&before)
        {
            strike(objects, id);
            if objects.is_empty() {
                self.carried.remove(&before);
            }
        }
    }
}

impl Store for Shipyard {
    const NAME: &'static str = "shipyard";
    const KINDS: &'static str = "a SparseSet for each kind, added from the pack with add_custom_storage over a \
                                 compile-time type of the kind's width; the tracked kind is a typed component \
                                 padded to four words";
    const RELATIONS: &'static str =
        "shipyard has none; a member component, with sorted entity lists by site and by carrier";
    const TRACKING: &'static str = "shipyard insertion, modification and deletion tracking on the tracked component";

    fn new(words: &[u8], _everywhere: &[bool], tracked: KindId) -> Self {
        let world = World::new();
        let shapes: Vec<Shape> = words
            .iter()
            .enumerate()
            .map(|(kind, width)| {
                let width = usize::from(*width);
                assert!((1..=WIDEST).contains(&width), "a kind is one to four words");
                let code = if kind == usize::from(tracked) { WIDEST as u8 } else { width as u8 - 1 };
                Root::pick(code, Shaped { code, width })
            })
            .collect();
        for (kind, shape) in shapes.iter().enumerate() {
            (shape.register)(&world, kind as KindId);
        }
        Self { world, shapes, ids: Index::default(), sites: BTreeMap::new(), carried: BTreeMap::new() }
    }

    fn len(&self) -> usize {
        self.ids.len()
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]) {
        let id = self.world.add_entity(Member { key, site, group, carrier: None });
        assert!(self.ids.insert(key, id).is_none(), "{key} is already realized");
        for (kind, words) in parts {
            self.attach(id, key, *kind, words);
        }
        enrol(self.sites.entry(site).or_default(), id);
    }

    fn despawn(&mut self, key: Key) -> bool {
        let Some(id) = self.ids.remove(&key) else {
            return false;
        };
        self.drop_carrier(id);
        let objects = self.carried.remove(&id).unwrap_or_default();
        let site = {
            let mut members = self.members_mut();
            for object in objects {
                (&mut members).get(object).expect("a carried entity is a member").carrier = None;
            }
            (&members).get(id).expect("a realized entity is a member").site
        };
        if let Some(ids) = self.sites.get_mut(&site) {
            strike(ids, id);
        }
        self.world.delete_entity(id);
        true
    }

    fn contains(&self, key: Key) -> bool {
        self.ids.contains_key(&key)
    }

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]) {
        let Some(id) = self.id(key) else { return };
        self.attach(id, key, kind, value);
    }

    fn remove(&mut self, key: Key, kind: KindId) -> bool {
        let Some(id) = self.id(key) else { return false };
        (self.shape(kind).remove)(&self.world, kind, id)
    }

    fn has(&self, key: Key, kind: KindId) -> bool {
        self.id(key).is_some_and(|id| self.holds(id, kind))
    }

    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool {
        self.id(key).is_some_and(|id| (self.shape(kind).read)(&self.world, kind, id, out))
    }

    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>) {
        if let Some(id) = self.id(key) {
            out.extend((0..self.shapes.len() as KindId).filter(|kind| self.holds(id, *kind)));
        }
    }

    fn site_of(&self, key: Key) -> Option<u32> {
        self.member(key, |member| member.site)
    }

    fn group_of(&self, key: Key) -> Option<u32> {
        self.member(key, |member| member.group)
    }

    fn carrier_of(&self, key: Key) -> Option<Key> {
        let carrier = self.member(key, |member| member.carrier)??;
        let members = self.members();
        Some((&members).get(carrier).expect("a carrier is a member").key)
    }

    fn set_site(&mut self, key: Key, site: u32) {
        let Some(id) = self.id(key) else { return };
        let before = {
            let mut members = self.members_mut();
            std::mem::replace(&mut (&mut members).get(id).expect("a realized entity is a member").site, site)
        };
        if before != site {
            if let Some(ids) = self.sites.get_mut(&before) {
                strike(ids, id);
            }
            enrol(self.sites.entry(site).or_default(), id);
        }
    }

    fn set_carrier(&mut self, key: Key, carrier: Option<Key>) {
        let Some(id) = self.id(key) else { return };
        self.drop_carrier(id);
        if let Some(carrier) = carrier.and_then(|carrier| self.id(carrier)) {
            (&mut self.members_mut()).get(id).expect("a realized entity is a member").carrier = Some(carrier);
            enrol(self.carried.entry(carrier).or_default(), id);
        }
    }

    fn carried(&self, carrier: Key, out: &mut Vec<Key>) {
        if let Some(objects) = self.id(carrier).and_then(|id| self.carried.get(&id)) {
            let members = self.members();
            (objects.as_slice(), &members).iter().for_each(|(_, member)| out.push(member.key));
        }
    }

    fn keys<F: FnMut(Key)>(&self, mut f: F) {
        self.members().iter().for_each(|member| f(member.key));
    }

    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>) {
        if let Some(ids) = self.sites.get(&site) {
            let members = self.members();
            (ids.as_slice(), &members).iter().for_each(|(_, member)| out.push(member.key));
        }
    }

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], f: F) {
        walk::<false, F>(&self.world, &self.shapes, &[], write, read, f);
    }

    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, site: u32, write: KindId, read: &[KindId], f: F) {
        let Some(ids) = self.sites.get(&site) else {
            return;
        };
        walk::<true, F>(&self.world, &self.shapes, ids, write, read, f);
    }

    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, f: F) {
        let haul = Hauled {
            world: &self.world,
            links: &self.carried,
            write,
            source: carrier_kind,
            source_code: self.shape(carrier_kind).code,
            width: self.shape(write).width,
            held: self.shape(carrier_kind).width,
            f,
        };
        Root::pick(self.shape(write).code, haul);
    }

    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, f: F) {
        Root::pick(self.shape(kind).code, Roll { world: &self.world, kind, width: self.shape(kind).width, f });
    }

    fn drain_changes(&mut self, out: &mut Vec<Key>) {
        let mut tracked = self.world.borrow::<ViewMut<Tracked>>().expect("the tracked storage is free to write");
        tracked.inserted_or_modified().iter().for_each(|cell| out.push(cell.key));
        out.extend(tracked.deleted().map(|(_, cell)| cell.key));
        tracked.clear_all_deleted();
        tracked.clear_all_inserted_and_modified();
    }
}
