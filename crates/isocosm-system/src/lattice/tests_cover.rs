//! Cover against the editions' printed examples, on fixture windows.

use super::tests::{CPS, ROCK, boxed, flat, ground, lattice, window};
use super::*;
use isocosm_core::lattice::{Spot, Square};
use isometer_space::{Edit, Op, SiteId};

/// Square side in cells.
const C: i64 = CPS as i64;

struct Scene {
    view: Volume,
    lattice: Lattice,
    g: i64,
}

impl Scene {
    fn new(edits: impl Fn(i64) -> Vec<(SiteId, Edit)>) -> Self {
        let g = ground(&window(&flat(), &[]));
        Self {
            view: window(&flat(), &edits(g)),
            lattice: lattice(g),
            g,
        }
    }

    fn body(&self, col: i32, row: i32, size: Size) -> BodySpace {
        BodySpace {
            spot: Spot {
                square: Square { col, row },
                floor: self.g,
            },
            size,
        }
    }

    fn cover(&self, e: Edition, a: BodySpace, t: BodySpace, others: &[BodySpace]) -> u8 {
        cover(e, &self.view, &self.lattice, a, t, others)
    }
}

/// The attacker at square (1, 3), the target four squares along x at
/// (5, 3); obstacles stand between them in row 3, whose cells are
/// `3 * C..4 * C` along z.
const Z0: i64 = 3 * C;

#[test]
fn in_the_open_nobody_has_cover() {
    let s = Scene::new(|_| vec![]);
    let (a, t) = (s.body(1, 3, Size::Medium), s.body(5, 3, Size::Medium));
    assert_eq!(
        Cover5e::of(s.cover(Edition::Srd5e, a, t, &[])),
        Cover5e::None
    );
    assert_eq!(
        CoverPf2e::of(s.cover(Edition::Pf2e, a, t, &[])),
        CoverPf2e::None
    );
}

#[test]
fn a_low_wall_a_narrow_trunk_and_a_creature_give_5e_half_cover() {
    // A wall half the band high just before the target, across its row.
    let low = Scene::new(|g| {
        vec![boxed(
            Op::Fill(ROCK),
            [5 * C - 1, g, Z0 - 2],
            [5 * C, g + 2, Z0 + C + 2],
        )]
    });
    // A trunk two cells wide midway, the full height.
    let trunk = Scene::new(|g| {
        vec![boxed(
            Op::Fill(ROCK),
            [3 * C + 2, g, Z0 + 1],
            [3 * C + 3, g + 12, Z0 + 3],
        )]
    });
    let open = Scene::new(|_| vec![]);
    for s in [&low, &trunk] {
        let (a, t) = (s.body(1, 3, Size::Medium), s.body(5, 3, Size::Medium));
        assert_eq!(
            Cover5e::of(s.cover(Edition::Srd5e, a, t, &[])),
            Cover5e::Half
        );
    }
    let (a, t) = (open.body(1, 3, Size::Medium), open.body(5, 3, Size::Medium));
    let between = open.body(3, 3, Size::Medium);
    assert_eq!(
        Cover5e::of(open.cover(Edition::Srd5e, a, t, &[between])),
        Cover5e::Half
    );
    // A body of any size gives no more than half.
    let huge = open.body(2, 2, Size::Huge);
    assert_eq!(
        Cover5e::of(open.cover(Edition::Srd5e, a, t, &[huge])),
        Cover5e::Half
    );
    assert_eq!(Cover5e::Half.bonus(), 2);
}

/// A wall one cell thick before the target, the full height and wider than
/// its row, with a one-cell slit at mid-band height in the row's middle
/// when `slit`.
fn walled(slit: bool) -> Scene {
    Scene::new(move |g| {
        let mut e = vec![boxed(
            Op::Fill(ROCK),
            [5 * C - 1, g, Z0 - 4],
            [5 * C, g + 12, Z0 + C + 4],
        )];
        if slit {
            e.push(boxed(
                Op::Carve,
                [5 * C - 1, g + 2, Z0 + 2],
                [5 * C, g + 3, Z0 + 3],
            ));
        }
        e
    })
}

#[test]
fn an_arrow_slit_gives_three_quarters_and_a_solid_wall_total() {
    let slit = walled(true);
    let (a, t) = (slit.body(1, 3, Size::Medium), slit.body(5, 3, Size::Medium));
    assert_eq!(
        Cover5e::of(slit.cover(Edition::Srd5e, a, t, &[])),
        Cover5e::ThreeQuarters
    );
    assert_eq!(Cover5e::ThreeQuarters.bonus(), 5);
    let wall = walled(false);
    assert_eq!(
        Cover5e::of(wall.cover(Edition::Srd5e, a, t, &[])),
        Cover5e::Total
    );
    assert_eq!(
        CoverPf2e::of(wall.cover(Edition::Pf2e, a, t, &[])),
        CoverPf2e::Total
    );
}

#[test]
fn pf2e_reads_its_centre_line_and_its_arrow_slit() {
    let open = Scene::new(|_| vec![]);
    let (a, t) = (open.body(1, 3, Size::Medium), open.body(5, 3, Size::Medium));
    // A creature on the line: lesser; one two sizes larger than both:
    // standard.
    assert_eq!(
        CoverPf2e::of(open.cover(Edition::Pf2e, a, t, &[open.body(3, 3, Size::Medium)])),
        CoverPf2e::Lesser
    );
    assert_eq!(
        CoverPf2e::of(open.cover(Edition::Pf2e, a, t, &[open.body(2, 2, Size::Huge)])),
        CoverPf2e::Standard
    );
    assert_eq!(
        CoverPf2e::of(open.cover(Edition::Pf2e, a, t, &[open.body(2, 2, Size::Large)])),
        CoverPf2e::Lesser
    );
    // Terrain on the line: standard.
    let trunk = Scene::new(|g| {
        vec![boxed(
            Op::Fill(ROCK),
            [3 * C + 2, g, Z0 + 1],
            [3 * C + 3, g + 12, Z0 + 3],
        )]
    });
    let (a, t) = (
        trunk.body(1, 3, Size::Medium),
        trunk.body(5, 3, Size::Medium),
    );
    assert_eq!(
        CoverPf2e::of(trunk.cover(Edition::Pf2e, a, t, &[])),
        CoverPf2e::Standard
    );
    // Behind an arrow slit, against an archer far off: greater. The archer
    // right at the slit shoots out without penalty.
    let slit = walled(true);
    let (far, behind) = (slit.body(1, 3, Size::Medium), slit.body(5, 3, Size::Medium));
    assert_eq!(
        CoverPf2e::of(slit.cover(Edition::Pf2e, far, behind, &[])),
        CoverPf2e::Greater
    );
    assert_eq!(
        CoverPf2e::of(slit.cover(Edition::Pf2e, behind, far, &[])),
        CoverPf2e::None
    );
    assert_eq!(
        (
            CoverPf2e::Lesser.bonus(),
            CoverPf2e::Standard.bonus(),
            CoverPf2e::Greater.bonus()
        ),
        (1, 2, 4)
    );
}

#[test]
fn a_reading_keeps_cover_by_attacker_until_the_view_or_bodies_change() {
    let s = walled(true);
    let mut r = Readings::read(
        &s.view,
        s.lattice,
        Edition::Srd5e.rule(Size::Medium, CPS, &isometer_core::hunk::Settings::default()),
        super::tests::AREA,
    );
    let (a, t) = (s.body(1, 3, Size::Medium), s.body(5, 3, Size::Medium));
    let grade = r.cover(Edition::Srd5e, &s.view, a, t, &[]);
    let memo = &r.squares[&t.spot.square].spot(s.g).unwrap().cover_from;
    assert_eq!(memo.get(a.spot), Some(grade));
    r.clear_cover();
    assert_eq!(
        r.squares[&t.spot.square]
            .spot(s.g)
            .unwrap()
            .cover_from
            .get(a.spot),
        None
    );
}
