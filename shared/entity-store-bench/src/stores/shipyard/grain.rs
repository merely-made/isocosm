use shipyard::advanced::StorageId;
use shipyard::sparse_set::SparseSet;
use shipyard::{AddComponent, Component, Delete, EntityId, Get, View, ViewMut, World, track};

use super::rows::{Row, Visit};
use crate::{Key, KindId, WIDEST};

pub(super) struct Cell<const W: usize>([i64; W]);

impl<const W: usize> Component for Cell<W> {
    type Tracking = track::Untracked;
}

pub(super) struct Tracked {
    words: [i64; WIDEST],
    pub(super) key: Key,
}

impl Component for Tracked {
    type Tracking = track::InsertionAndModificationAndDeletion;
}

fn storage(kind: KindId) -> StorageId {
    StorageId::Custom(u64::from(kind))
}

pub(super) trait Grain: Component + Send + Sync {
    fn of(value: &[i64], key: Key) -> Self;
    fn words(&self) -> &[i64];
    fn words_mut(&mut self) -> &mut [i64];
    fn register(world: &World, kind: KindId);
    fn view(world: &World, kind: KindId) -> View<'_, Self>;
    fn view_mut(world: &World, kind: KindId) -> ViewMut<'_, Self>;
}

impl<const W: usize> Grain for Cell<W> {
    fn of(value: &[i64], _key: Key) -> Self {
        Self(std::array::from_fn(|at| value[at]))
    }

    fn words(&self) -> &[i64] {
        &self.0
    }

    fn words_mut(&mut self) -> &mut [i64] {
        &mut self.0
    }

    fn register(world: &World, kind: KindId) {
        world.add_custom_storage(storage(kind), SparseSet::<Self>::new_custom_storage()).expect("a new world is free");
    }

    fn view(world: &World, kind: KindId) -> View<'_, Self> {
        let all = world.all_storages().expect("the storages are free to read");
        View::<Self>::new_for_custom_storage(storage(kind), all).expect("the kind has a storage")
    }

    fn view_mut(world: &World, kind: KindId) -> ViewMut<'_, Self> {
        let all = world.all_storages().expect("the storages are free to read");
        ViewMut::<Self>::new_for_custom_storage(storage(kind), all).expect("the kind has a storage")
    }
}

impl Grain for Tracked {
    fn of(value: &[i64], key: Key) -> Self {
        let mut words = [0i64; WIDEST];
        words[..value.len()].copy_from_slice(value);
        Self { words, key }
    }

    fn words(&self) -> &[i64] {
        &self.words
    }

    fn words_mut(&mut self) -> &mut [i64] {
        &mut self.words
    }

    fn register(_world: &World, _kind: KindId) {}

    fn view(world: &World, _kind: KindId) -> View<'_, Self> {
        world.borrow::<View<Self>>().expect("the tracked storage is free to read")
    }

    fn view_mut(world: &World, _kind: KindId) -> ViewMut<'_, Self> {
        world.borrow::<ViewMut<Self>>().expect("the tracked storage is free to write")
    }
}

#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub(super) code: u8,
    pub(super) width: usize,
    pub(super) register: fn(&World, KindId),
    pub(super) attach: fn(&World, KindId, EntityId, Key, &[i64]),
    pub(super) remove: fn(&World, KindId, EntityId) -> bool,
    pub(super) holds: fn(&World, KindId, EntityId) -> bool,
    pub(super) read: fn(&World, KindId, EntityId, &mut [i64]) -> bool,
}

pub(super) struct Shaped {
    pub(super) code: u8,
    pub(super) width: usize,
}

impl Visit for Shaped {
    type Out = Shape;

    fn at<G: Row>(self) -> Shape {
        Shape {
            code: self.code,
            width: self.width,
            register: G::register,
            attach: |world, kind, id, key, value| {
                G::view_mut(world, kind).add_component_unchecked(id, G::of(value, key));
            },
            remove: |world, kind, id| G::view_mut(world, kind).delete(id),
            holds: |world, kind, id| G::view(world, kind).contains(id),
            read: |world, kind, id, out| {
                let view = G::view(world, kind);
                let Ok(cell) = (&view).get(id) else {
                    return false;
                };
                out.copy_from_slice(&cell.words()[..out.len()]);
                true
            },
        }
    }
}
