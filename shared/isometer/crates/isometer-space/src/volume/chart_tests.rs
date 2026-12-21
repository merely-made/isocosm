use super::*;
use crate::{Op, Shape, fixture::Grid};

#[test]
fn a_halo_stamp_survives_without_making_its_home_a_visible_tile() {
    let mut a = Grid::drawn(8, 3, 1, 64, false);
    let body = isometer_core::hunk::HunkContent::from_fn([3; 3], |_| 2);
    let content = body.volume_ref();
    a.contents.insert(content, body);
    let stamp = Edit {
        op: Op::Stamp,
        shape: Shape::Content {
            content,
            at: [-1, 46, 8],
            rotation: isometer_core::hunk::CubeRotation::IDENTITY,
            flipped: false,
        },
    };
    let edits = [(2, stamp)];
    let chart = Chart::over(&a, 0, &edits, None, 8, 1).unwrap();
    assert!(chart.volume(2).is_err());
    let v = chart.volume(1).unwrap();
    assert_eq!(v.material([63, 47, 9]), Some(2));
    let direct = Volume::paged(&a, 1, [0; 2], [64; 2], 8, &edits).unwrap();
    assert_eq!(v.material([63, 47, 9]), direct.material([63, 47, 9]));
}

struct Wide(Grid);

impl Atlas for Wide {
    fn seed(&self) -> u64 { 1 }
    fn footprint(&self) -> Footprint { self.0.footprint() }
    fn sites(&self) -> Vec<SiteId> { panic!("chart enumerated the world") }
    fn terrain_seed(&self, id: SiteId) -> Result<u64> { Ok(id) }
    fn elevation(&self, _: SiteId) -> Result<i64> { Ok(12) }
    fn relief(&self, _: SiteId) -> Result<i64> { Ok(1) }
    fn water(&self, _: SiteId) -> Result<i64> { Ok(8) }
    fn border(&self, id: SiteId, k: u8) -> Option<(SiteId, Border)> { self.0.border(id, k) }
    fn materials(&self) -> Result<Materials> { self.0.materials() }
}

#[test]
fn a_billion_cell_axis_reads_only_its_chart_and_shared_corners() {
    let mut a = Grid::drawn(1, 1, 1, 1 << 16, true);
    a.width = 1 << 14;
    a.height = 1 << 14;
    let a = Wide(a);
    let last = (1 << 28) - 1;
    let stores = [(last, crate::store::empty(0)), (1234, crate::store::empty(0))].into_iter().collect();
    let v = Volume::charted_region(&a, last, 8, &stores, 1).unwrap();
    let chart = v.chart.unwrap();
    assert_eq!(chart.tiles.len(), 9);
    assert_eq!(chart.skeleton.len(), 25);
    assert_eq!(chart.stores.as_ref().unwrap().len(), 1);
    assert_eq!(chart.tile([1, 1]).unwrap().site, 0);
    assert!(chart.volume(1234).is_err());
    assert!(chart.volume(0).is_ok());
    assert_eq!(chart.ground_site([i64::MAX, 1]), None);
}

#[test]
fn chart_places_each_connected_plane_site_once_and_reads_the_neighbours_edits() {
    let atlas = Grid::drawn(9, 4, 3, 64, false);
    let edits = [(
        1,
        Edit {
            op: Op::Fill(2),
            shape: Shape::Box {
                min: [4, 42, 4],
                max: [8, 47, 8],
            },
        },
    )];
    let root = Volume::charted(&atlas, 5, 8, &edits).unwrap();
    let chart = root.chart.unwrap();
    assert_eq!(chart.tiles.len(), 12);
    for (&pos, &tile) in &chart.tiles {
        let p = tile.local([0, 0]);
        assert_eq!(p, [0, 0]);
        assert_eq!(tile.site, (pos[1] + 1) as u64 * 4 + (pos[0] + 1) as u64);
    }
    let tile = chart.tile([0, -1]).unwrap();
    let v = chart.volume(tile.site).unwrap();
    let direct = Volume::paged(&atlas, 1, [0; 2], [64; 2], 8, &edits).unwrap();
    for z in 0..64 {
        for x in 0..64 {
            assert_eq!(v.surface(x, z), direct.surface(x, z));
        }
    }
    assert_eq!(v.material([5, 46, 5]), Some(2));
    assert!(chart.tile([-2, 0]).is_none());
}

#[test]
fn rotated_and_reflected_edges_preserve_every_cell_and_round_trip() {
    let a = Grid::drawn(9, 2, 1, 64, false);
    let mut chart = Chart::new(&a, 0, &[], 8).unwrap();
    let root = chart.tile([0, 0]).unwrap();
    for enters in 0..4 {
        for flipped in [false, true] {
            let out = Border {
                side: 1,
                enters,
                flipped,
            };
            chart.skeleton.get_mut(&0).unwrap().borders[1] = Some((1, out));
            chart.skeleton.get_mut(&1).unwrap().borders[enters as usize] = Some((
                0,
                Border {
                    side: enters,
                    enters: 1,
                    flipped,
                },
            ));
            let tile = root.adjacent(&chart, [1, 0]).unwrap();
            assert_eq!(tile.adjacent(&chart, [-1, 0]), Some(root));
            for x in [0, 1, 63] {
                for z in 0..64 {
                    let [nx, _, nz] = across_cell([64 + x, 0, z], out, 64);
                    assert_eq!(tile.local([x, z]), [nx, nz]);
                }
            }
        }
    }
}
