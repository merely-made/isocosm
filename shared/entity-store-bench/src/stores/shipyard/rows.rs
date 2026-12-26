use std::collections::BTreeMap;
use std::marker::PhantomData;

use shipyard::{EntityId, Get, IntoIter, View, World};

use super::Member;
use super::grain::{Cell, Grain, Shape, Tracked};
use crate::{Key, KindId, Reads, WIDEST};

pub(super) trait Visit {
    type Out;
    fn at<G: Row>(self) -> Self::Out;
}

#[derive(Clone, Copy)]
pub(super) struct Plan<'a> {
    world: &'a World,
    ids: &'a [EntityId],
    write: KindId,
    read: [KindId; 3],
    codes: [u8; 3],
    order: [usize; 3],
    count: usize,
    width: usize,
    wide: [usize; 3],
}

pub(super) trait Row: Grain {
    fn pick<V: Visit>(code: u8, visit: V) -> V::Out;

    fn none<const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(plan: Plan<'_>, f: F);

    fn one<A: Grain, const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(plan: Plan<'_>, f: F);

    fn two<A: Grain, B: Grain, const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(plan: Plan<'_>, f: F);

    fn three<A: Grain, B: Grain, C: Grain, const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        plan: Plan<'_>,
        f: F,
    );

    fn carried<S: Grain, F: FnMut(Key, &mut [i64], &[i64])>(haul: Hauled<'_, F>);
}

macro_rules! visit {
    ([$($list:ident $id:ident)?], $written:ident, $members:ident, $plan:ident, $f:ident, [$($at:literal $view:ident $part:ident),*]) => {
        ($($list,)? &mut $written, $(&$view,)* &$members).iter().for_each(
            #[allow(unused_mut)]
            |($($id,)? mut cell, $($part,)* member)| {
                $(let _ = $id;)?
                let given: &[&[i64]] = &[$(&$part.words()[..$plan.wide[$at]]),*];
                let mut reads: Reads<'_> = [&[], &[], &[]];
                for (at, words) in $plan.order.iter().zip(given) {
                    reads[*at] = words;
                }
                $f(member.key, &mut cell.words_mut()[..$plan.width], &reads);
            },
        )
    };
}

macro_rules! join {
    ($plan:ident, $sited:ident, $f:ident, [$($source:ident $at:literal $view:ident $part:ident),*]) => {{
        let members = $plan.world.borrow::<View<Member>>().expect("the members are free to read");
        let mut written = Self::view_mut($plan.world, $plan.write);
        $(let $view = $source::view($plan.world, $plan.read[$at]);)*
        if $sited {
            let ids = $plan.ids;
            visit!([ids id], written, members, $plan, $f, [$($at $view $part),*]);
        } else {
            visit!([], written, members, $plan, $f, [$($at $view $part),*]);
        }
    }};
}

macro_rules! row {
    ($grain:ty => $($code:literal $later:ty),*) => {
        impl Row for $grain {
            fn pick<V: Visit>(code: u8, visit: V) -> V::Out {
                match code {
                    $($code => visit.at::<$later>(),)*
                    _ => panic!("reads are picked in the order of their codes"),
                }
            }

            fn none<const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(plan: Plan<'_>, mut f: F) {
                join!(plan, SITED, f, []);
            }

            fn one<A: Grain, const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(plan: Plan<'_>, mut f: F) {
                join!(plan, SITED, f, [A 0 va pa]);
            }

            fn two<A: Grain, B: Grain, const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(
                plan: Plan<'_>,
                mut f: F,
            ) {
                join!(plan, SITED, f, [A 0 va pa, B 1 vb pb]);
            }

            fn three<A: Grain, B: Grain, C: Grain, const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(
                plan: Plan<'_>,
                mut f: F,
            ) {
                join!(plan, SITED, f, [A 0 va pa, B 1 vb pb, C 2 vc pc]);
            }

            fn carried<S: Grain, F: FnMut(Key, &mut [i64], &[i64])>(haul: Hauled<'_, F>) {
                let Hauled { world, links, write, source, width, held, mut f, .. } = haul;
                let members = world.borrow::<View<Member>>().expect("the members are free to read");
                let mut written = Self::view_mut(world, write);
                macro_rules! hand {
                    ($objects:ident, $words:expr) => {
                        ($objects.as_slice(), &mut written, &members).iter().for_each(
                            #[allow(unused_mut)]
                            |(_, mut cell, member)| f(member.key, &mut cell.words_mut()[..width], $words),
                        )
                    };
                }
                if write == source {
                    for (carrier, objects) in links {
                        let Ok(cell) = (&written).get(*carrier) else { continue };
                        let mut copy = [0i64; WIDEST];
                        copy[..held].copy_from_slice(&cell.words()[..held]);
                        hand!(objects, &copy[..held]);
                    }
                } else {
                    let view = S::view(world, source);
                    for (carrier, objects) in links {
                        let Ok(cell) = (&view).get(*carrier) else { continue };
                        hand!(objects, &cell.words()[..held]);
                    }
                }
            }
        }
    };
}

row!(Cell<1> => 0 Cell<1>, 1 Cell<2>, 2 Cell<3>, 3 Cell<4>, 4 Tracked);
row!(Cell<2> => 1 Cell<2>, 2 Cell<3>, 3 Cell<4>, 4 Tracked);
row!(Cell<3> => 2 Cell<3>, 3 Cell<4>, 4 Tracked);
row!(Cell<4> => 3 Cell<4>, 4 Tracked);
row!(Tracked => 4 Tracked);

pub(super) type Root = Cell<1>;

struct Written<'a, F, const SITED: bool> {
    plan: Plan<'a>,
    f: F,
}

impl<F: FnMut(Key, &mut [i64], &Reads<'_>), const SITED: bool> Visit for Written<'_, F, SITED> {
    type Out = ();

    fn at<W: Row>(self) {
        let Self { plan, f } = self;
        if plan.count == 0 {
            W::none::<SITED, F>(plan, f);
        } else {
            Root::pick(plan.codes[0], First::<W, F, SITED> { plan, f, rows: PhantomData });
        }
    }
}

struct First<'a, W, F, const SITED: bool> {
    plan: Plan<'a>,
    f: F,
    rows: PhantomData<W>,
}

impl<W: Row, F: FnMut(Key, &mut [i64], &Reads<'_>), const SITED: bool> Visit for First<'_, W, F, SITED> {
    type Out = ();

    fn at<A: Row>(self) {
        let Self { plan, f, .. } = self;
        if plan.count == 1 {
            W::one::<A, SITED, F>(plan, f);
        } else {
            A::pick(plan.codes[1], Second::<W, A, F, SITED> { plan, f, rows: PhantomData });
        }
    }
}

struct Second<'a, W, A, F, const SITED: bool> {
    plan: Plan<'a>,
    f: F,
    rows: PhantomData<(W, A)>,
}

impl<W: Row, A: Row, F: FnMut(Key, &mut [i64], &Reads<'_>), const SITED: bool> Visit for Second<'_, W, A, F, SITED> {
    type Out = ();

    fn at<B: Row>(self) {
        let Self { plan, f, .. } = self;
        if plan.count == 2 {
            W::two::<A, B, SITED, F>(plan, f);
        } else {
            B::pick(plan.codes[2], Third::<W, A, B, F, SITED> { plan, f, rows: PhantomData });
        }
    }
}

struct Third<'a, W, A, B, F, const SITED: bool> {
    plan: Plan<'a>,
    f: F,
    rows: PhantomData<(W, A, B)>,
}

impl<W: Row, A: Row, B: Row, F: FnMut(Key, &mut [i64], &Reads<'_>), const SITED: bool> Visit
    for Third<'_, W, A, B, F, SITED>
{
    type Out = ();

    fn at<C: Row>(self) {
        W::three::<A, B, C, SITED, F>(self.plan, self.f);
    }
}

pub(super) struct Hauled<'a, F> {
    pub(super) world: &'a World,
    pub(super) links: &'a BTreeMap<EntityId, Vec<EntityId>>,
    pub(super) write: KindId,
    pub(super) source: KindId,
    pub(super) source_code: u8,
    pub(super) width: usize,
    pub(super) held: usize,
    pub(super) f: F,
}

impl<F: FnMut(Key, &mut [i64], &[i64])> Visit for Hauled<'_, F> {
    type Out = ();

    fn at<W: Row>(self) {
        Root::pick(self.source_code, Hauling::<W, F> { haul: self, rows: PhantomData });
    }
}

struct Hauling<'a, W, F> {
    haul: Hauled<'a, F>,
    rows: PhantomData<W>,
}

impl<W: Row, F: FnMut(Key, &mut [i64], &[i64])> Visit for Hauling<'_, W, F> {
    type Out = ();

    fn at<S: Row>(self) {
        W::carried::<S, F>(self.haul);
    }
}

pub(super) struct Roll<'a, F> {
    pub(super) world: &'a World,
    pub(super) kind: KindId,
    pub(super) width: usize,
    pub(super) f: F,
}

impl<F: FnMut(u32, Key, &[i64])> Visit for Roll<'_, F> {
    type Out = ();

    fn at<G: Row>(mut self) {
        let members = self.world.borrow::<View<Member>>().expect("the members are free to read");
        let view = G::view(self.world, self.kind);
        (&view, &members)
            .iter()
            .for_each(|(cell, member)| (self.f)(member.group, member.key, &cell.words()[..self.width]));
    }
}

pub(super) fn walk<const SITED: bool, F: FnMut(Key, &mut [i64], &Reads<'_>)>(
    world: &World,
    shapes: &[Shape],
    ids: &[EntityId],
    write: KindId,
    read: &[KindId],
    f: F,
) {
    assert!(read.len() <= 3, "a rule reads at most three kinds");
    let shape = |kind: KindId| shapes[usize::from(kind)];
    let code = |kind: KindId| shape(kind).code;
    let mut order = [0, 1, 2];
    order[..read.len()].sort_by_key(|at| code(read[*at]));
    let mut plan = Plan {
        world,
        ids,
        write,
        read: [0; 3],
        codes: [0; 3],
        order,
        count: read.len(),
        width: shape(write).width,
        wide: [0; 3],
    };
    for (slot, at) in order[..read.len()].iter().enumerate() {
        plan.read[slot] = read[*at];
        plan.codes[slot] = code(read[*at]);
        plan.wide[slot] = shape(read[*at]).width;
    }
    Root::pick(code(write), Written::<F, SITED> { plan, f });
}
