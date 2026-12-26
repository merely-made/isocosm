use super::*;

pub(super) unsafe fn values<T>(table: &Table, id: ComponentId) -> &[UnsafeCell<T>] {
    let column = table.get_column(id).expect("a matched table has the column");
    unsafe { column.get_data_slice::<T>(table.entities().len()) }
}

unsafe fn arrays<const N: usize>(column: &Column, len: usize) -> *mut i64 {
    let slice = unsafe { column.get_data_slice::<[i64; N]>(len) };
    UnsafeCell::raw_get(slice.as_ptr()).cast()
}

unsafe fn words(column: &Column, width: usize, len: usize) -> *mut i64 {
    unsafe {
        match width {
            1 => arrays::<1>(column, len),
            2 => arrays::<2>(column, len),
            3 => arrays::<3>(column, len),
            4 => arrays::<4>(column, len),
            _ => unreachable!("widths are checked when the kinds are registered"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Place {
    entity: Entity,
    pub(super) row: usize,
}

#[derive(Clone, Copy)]
pub(super) struct Stretch<'w> {
    pub(super) table: &'w Table,
    listed: Option<&'w [ArchetypeEntity]>,
}

impl<'w> Stretch<'w> {
    fn len(self) -> usize {
        self.listed.map_or(self.table.entities().len(), <[ArchetypeEntity]>::len)
    }

    pub(super) fn places(self) -> impl Iterator<Item = Place> + 'w {
        (0..self.len()).map(move |at| match self.listed {
            Some(listed) => Place { entity: listed[at].id(), row: listed[at].table_row().index() },
            None => Place { entity: self.table.entities()[at], row: at },
        })
    }
}

pub(super) fn stretches<'w>(
    query: &'w Matched,
    dense: bool,
    archetypes: &'w Archetypes,
    tables: &'w Tables,
) -> impl Iterator<Item = Stretch<'w>> {
    let by_table = dense.then(|| query.matched_tables()).into_iter().flatten();
    let by_archetype = (!dense).then(|| query.matched_archetypes()).into_iter().flatten();
    by_table
        .map(|id| Stretch { table: &tables[id], listed: None })
        .chain(by_archetype.map(|id| {
            let archetype = &archetypes[id];
            Stretch { table: &tables[archetype.table_id()], listed: Some(archetype.entities()) }
        }))
        .filter(|stretch| stretch.len() > 0)
}

#[derive(Clone, Copy)]
pub(super) enum Slot<'w> {
    Column { base: *mut i64, ticks: &'w [UnsafeCell<Tick>] },
    Set(&'w ComponentSparseSet),
}

impl<'w> Slot<'w> {
    pub(super) unsafe fn of(storages: &'w Storages, table: &'w Table, kind: Kind) -> Self {
        if kind.sparse {
            return Self::Set(storages.sparse_sets.get(kind.id).expect("a sparse kind has its set"));
        }
        let column = table.get_column(kind.id).expect("a matched table has the column");
        let len = table.entities().len();
        Self::Column {
            base: unsafe { words(column, kind.width, len) },
            ticks: unsafe { column.get_changed_ticks_slice(len) },
        }
    }

    pub(super) unsafe fn shared(self, place: Place, width: usize) -> *const i64 {
        match self {
            Self::Column { base, .. } => unsafe { base.add(place.row * width) },
            Self::Set(set) => set.get(place.entity).expect("a matched entity is in the set").as_ptr().cast(),
        }
    }

    pub(super) unsafe fn unique(self, place: Place, width: usize) -> (*mut i64, &'w UnsafeCell<Tick>) {
        match self {
            Self::Column { base, ticks } => (unsafe { base.add(place.row * width) }, &ticks[place.row]),
            Self::Set(set) => {
                let (value, ticks) = set.get_with_ticks(place.entity).expect("a matched entity is in the set");
                (unsafe { value.assert_unique() }.as_ptr().cast(), ticks.changed)
            }
        }
    }

    pub(super) fn changed(self, place: Place) -> &'w UnsafeCell<Tick> {
        match self {
            Self::Column { ticks, .. } => &ticks[place.row],
            Self::Set(set) => set.get_changed_tick(place.entity).expect("a matched entity is in the set"),
        }
    }
}
