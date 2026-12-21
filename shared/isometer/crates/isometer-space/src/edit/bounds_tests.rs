use super::*;
use crate::{fixture::Grid, store};

#[test]
fn a_high_voxel_is_not_aliased_into_the_dense_window() {
    use crate::volume::Volume;

    let a = grid();
    let mut dense = Volume::lift(&a, 0, [0; 2], [16; 2], 8, &[]).unwrap();
    let height = (1 << 29) - 1;
    let edit = Edit {
        op: Op::Fill(3),
        shape: Shape::Box { min: [4, height, 4], max: [5, height + 1, 5] },
    };
    let before = dense.revision();
    assert!(dense.apply(&a, 0, &edit).is_err());
    assert_eq!(dense.revision(), before);
    assert_eq!(dense.material([4, height, 4]), Some(0));
    let paged = Volume::paged(&a, 0, [0; 2], [16; 2], 8, &[(0, edit)]).unwrap();
    assert_eq!(paged.material([4, height, 4]), Some(3));
    assert_eq!(paged.material([4, height + 1, 4]), Some(0));
}

fn grid() -> Grid {
    Grid::drawn(7, 2, 1, 64, false)
}

fn carve(shape: Shape) -> Edit {
    Edit {
        op: Op::Carve,
        shape,
    }
}

#[test]
fn every_kind_of_edit_has_an_exclusive_ceiling() {
    let a = grid();
    for start in [
        -(1 << 29),
        (1 << 29) - 2,
        1i64 << 59,
        i64::MIN,
        i64::MAX - 2,
    ] {
        let p = [4, start + 1, 4];
        let shapes = [
            Shape::Box {
                min: [3, start, 3],
                max: [5, start + 2, 5],
            },
            Shape::Sphere {
                centre: p,
                radius: 1,
            },
            Shape::Route {
                points: vec![p, [6, start + 1, 4]],
                radius: 1,
            },
            Shape::Wall {
                points: vec![[4, start, 4], [6, start, 4]],
                thickness: 2,
                height: 2,
            },
        ];
        for shape in shapes {
            let [lo, hi] = shape.extent(&a).unwrap();
            assert_eq!([lo[1], hi[1]], [start, start + 2]);
            assert_eq!(runs(&shape, 4, 4), vec![[start, start + 2]]);
            assert!(shape.holds(None, [4, start + 1, 4]));
            assert!(!shape.holds(None, [4, start + 2, 4]));
        }
    }
    let top = 1 << 29;
    let shape = Shape::OrientedBox {
        centre: [8, 2 * top - 2, 8],
        half: [2; 3],
        orientation: Quat::IDENTITY,
    };
    assert_eq!(shape.extent(&a).unwrap()[1][1], top);
    assert_eq!(runs(&shape, 4, 4), vec![[top - 2, top]]);
}

#[test]
fn no_wrapped_coordinates_reach_a_cell_or_change_a_store() {
    let a = grid();
    for shape in [
        Shape::Sphere {
            centre: [4, i64::MAX, 4],
            radius: 1,
        },
        Shape::Route {
            points: vec![[0; 3], [i64::MIN, 1, 0]],
            radius: 1,
        },
        Shape::Route {
            points: vec![[i64::MIN; 3], [i64::MAX; 3]],
            radius: 0,
        },
        Shape::Box {
            min: [i64::MIN; 3],
            max: [i64::MAX; 3],
        },
        Shape::Wall {
            points: vec![[2; 3]],
            thickness: 2,
            height: u64::MAX,
        },
        Shape::OrientedBox {
            centre: [i64::MAX; 3],
            half: [u64::MAX; 3],
            orientation: Quat::IDENTITY,
        },
    ] {
        assert!(shape.extent(&a).is_err(), "{shape:?}");
        assert!(carve(shape).check(&a).is_err());
    }
    let bad = carve(Shape::Box {
        min: [i64::MIN, 0, 0],
        max: [i64::MIN + 2, 2, 2],
    });
    let mut stores = std::collections::BTreeMap::new();
    assert!(store::write(&a, &mut stores, 0, &bad, 8).is_err());
    assert!(stores.is_empty());
    assert!(reaching(&a, 1, &[(0, bad)]).is_err());
}

#[test]
fn held_content_and_resolved_content_refuse_the_same_overflow() {
    let mut a = grid();
    let body = HunkContent::from_fn([2; 3], |_| 3);
    let content = body.volume_ref();
    a.contents.insert(content, body.clone());
    for (at, flipped) in [([i64::MAX - 1, 0, 0], false), ([i64::MIN, 0, 0], true)] {
        let shape = Shape::Content {
            content,
            at,
            rotation: CubeRotation::IDENTITY,
            flipped,
        };
        assert!(shape.extent(&a).is_err());
        assert!(shape.extent_holding(&a, Some(&body)).is_err());
        assert!(store::cells_holding(&a, 0, &carve(shape), Some(&body)).is_err());
    }
}
