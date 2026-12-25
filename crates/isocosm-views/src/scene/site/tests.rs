use std::collections::BTreeMap;
use std::sync::OnceLock;

use isocosm_core::{MapDocument, TileKindId, TurnList};
use isometer::BrickSource;
use isonetry::{GameSnapshot, HostSession};

use super::*;
use crate::scene::board::BoardPick;
use crate::scene::harness::Board;
use crate::scene::{BoardBricks, BoardWorld, Overlays};
use crate::state::UiState;

const CELLS: usize = (BRICK * BRICK * BRICK) as usize;

fn mill_ford() -> UiState {
    static FOUNDED: OnceLock<GameSnapshot> = OnceLock::new();
    let founded = FOUNDED.get_or_init(|| {
        let mut host = HostSession::new(GameSnapshot { map: MapDocument::new("origin", 4, 4), turns: TurnList::new(),
            roll_log: vec![], journal: vec![], inventories: BTreeMap::new(), generations: vec![], maps: BTreeMap::new(),
            active_map: None, world: Default::default(), native: None, native_table: None, clocks: BTreeMap::new(),
            party_cap: 4, last_beats: vec![], beat_seq: 0, applied_actions: Default::default() });
        let pack = cosmograph::quickstart::PACKS[0].1;
        host.commit_native_quickstart(pack, 7, cosmograph::Execution::Individuals).unwrap();
        host.state().clone()
    });
    let mut ui = UiState::new(MapDocument::new("origin", 4, 4));
    ui.apply_snapshot(founded.clone());
    ui
}

fn columns(ui: &UiState) -> SiteColumns {
    SiteColumns::of(&ui.site_cells().expect("the ford has ground"), &ui.map, &Overlays::of(ui))
}

fn drawn(columns: &SiteColumns) -> BTreeMap<[i16; 3], Vec<u8>> {
    let bricks = BoardBricks::of_site(columns, None);
    let [low, high] = bricks.bounds().unwrap();
    let mut out = BTreeMap::new();
    for z in low[2]..=high[2] {
        for x in low[0]..=high[0] {
            for y in bricks.layers([x, z]) {
                let mut cells = vec![0; CELLS];
                bricks.fill([x, y, z], &mut cells);
                out.insert([x, y, z], cells);
            }
        }
    }
    out
}

fn cell(bricks: &BTreeMap<[i16; 3], Vec<u8>>, at: [i32; 3]) -> Option<u8> {
    let held = bricks.get(&at.map(|v| v.div_euclid(BRICK) as i16))?;
    let [x, y, z] = at.map(|v| v.rem_euclid(BRICK));
    Some(held[((y * BRICK + z) * BRICK + x) as usize])
}

#[test]
fn the_board_shows_the_sites_own_cells_with_no_visible_face_left_out() {
    let mut ui = mill_ford();
    ui.map.tokens.clear();
    let cells = ui.site_cells().unwrap();
    assert_eq!((cells.tile(), cells.step(), cells.size()), (15, 6, [32, 32]));
    let bricks = drawn(&columns(&ui));
    let ground = cells.board.volume().ground();
    let [x0, z0] = cells.corner();
    let solid = |at: [i32; 3]| ground.material(at).unwrap_or(AIR) != AIR;
    let mut faces = 0;
    for z in z0..z0 + 480 {
        for x in x0..x0 + 480 {
            for y in cells.bottom()..cells.ceiling() {
                let at = [x, y, z];
                if let Some(slot) = cell(&bricks, at) { assert_eq!(slot != 0, solid(at), "{at:?}"); }
                let inside = |x: i32, z: i32| x < x0 + 480 && z < z0 + 480;
                let open = !solid([x, y + 1, z]) || inside(x + 1, z) && !solid([x + 1, y, z])
                    || inside(x, z + 1) && !solid([x, y, z + 1]);
                if solid(at) && open {
                    faces += 1;
                    assert!(cell(&bricks, at).is_some(), "{at:?} faces the viewer and is not held");
                }
            }
        }
    }
    assert!(faces > 230_000, "{faces} faces");
    assert!(bricks.len() < 16_383, "{} bricks past the default terrain memory", bricks.len());
}

#[test]
fn people_stand_on_the_ground_that_is_drawn() {
    let ui = mill_ford();
    let cells = ui.site_cells().unwrap();
    let world = BoardWorld::of_site(&cells);
    let bricks = drawn(&columns(&ui));
    assert_eq!(ui.map.tokens.len(), 6);
    for token in &ui.map.tokens {
        let [x, _, z] = world.stand(token.at, 0).map(|v| v.floor() as i32);
        let feet = cells.feet(&ui.map, token.at).unwrap();
        assert_ne!(cell(&bricks, [x, feet - 1, z]), Some(0), "{token:?} has ground under them");
        assert_eq!(cell(&bricks, [x, feet, z]).unwrap_or(0), 0, "{token:?} stands clear");
        assert_eq!(world.tile_of_voxel([x, feet, z]), token.at);
    }
}

#[test]
fn a_gms_paint_shows_over_the_site_and_changes_only_its_own_bricks() {
    let mut ui = mill_ford();
    ui.map.tokens.clear();
    let before = columns(&ui);
    let cells = before.cells().clone();
    let at = (20, 20);
    let level = *ui.map.elevation.get(20, 20).unwrap() + 3;
    let rubble = ui.map.intern_tile_kind("rubble");
    ui.map.elevation.set(20, 20, level);
    ui.map.ground.set(20, 20, rubble);
    let first = columns(&ui);
    assert!(first.changed(&before).is_none(), "a new kind moves the palette");
    let bricks = drawn(&first);
    let [x, y, z] = [cells.corner()[0] + 307, cells.base() + i32::from(level) * 6 - 1, cells.corner()[1] + 307];
    assert_eq!(cell(&bricks, [x, y, z]), Some(first.palette().painted(rubble.0)));
    assert_eq!(cell(&bricks, [x, y + 1, z]).unwrap_or(0), 0);
    assert_eq!(cells.feet(&ui.map, at), None, "the painted height decides where they stand");

    ui.map.elevation.set(21, 20, level);
    let second = columns(&ui);
    let change = second.changed(&first).unwrap();
    assert_eq!(change.tiles, 1);
    let (was, now) = (drawn(&first), drawn(&second));
    for (key, cells) in &now {
        assert!(was.get(key).is_none_or(|held| held == cells) || change.bricks.contains(key), "{key:?} moved unsaid");
    }

    ui.map.ground.set(5, 28, TileKindId(0));
    let holed = drawn(&columns(&ui));
    assert_eq!(cell(&holed, [cells.corner()[0] + 5 * 15 + 7, cells.base(), cells.corner()[1] + 28 * 15 + 7]).unwrap_or(0), 0);
}

#[test]
fn leaves_open_over_a_person_and_a_removed_tree_goes() {
    let mut ui = mill_ford();
    ui.map.tokens.truncate(1);
    let cells = ui.site_cells().unwrap();
    let ([x, z], tile) = (cells.corner(), cells.tile());
    let leaf = cells.board.materials.iter().position(|key| covers(key)).unwrap() as u8;
    let laid = ui.map.clone();
    let up = [1.224_744_9_f32, 1.0, 1.224_744_9];
    let sight = |(col, row): TileCoord| {
        let from = [x + col * tile + 7, cells.feet(&laid, (col, row)).unwrap() + 10, z + row * tile + 7];
        (0..80).map(move |step| [0, 1, 2].map(|k| from[k] + (up[k] * step as f32).round() as i32)).collect::<Vec<_>>()
    };
    let ground = cells.board.volume().ground();
    let covered: Vec<TileCoord> = (0..32).flat_map(|row| (0..32).map(move |col| (col, row)))
        .filter(|at| sight(*at).iter().any(|cell| ground.material(*cell) == Some(leaf))).collect();
    assert!(covered.len() >= 8, "{} squares stand behind leaves", covered.len());
    let clear = |ui: &UiState, at: TileCoord| {
        let bricks = drawn(&columns(ui));
        sight(at).iter().filter(|at| ground.material(**at) == Some(leaf)).all(|at| cell(&bricks, *at).unwrap_or(0) == 0)
    };
    for at in covered.into_iter().step_by(5) {
        ui.map.tokens[0].at = (16, 16);
        assert!(!clear(&ui, at), "{at:?} is covered while nobody is there");
        ui.map.tokens[0].at = at;
        assert!(clear(&ui, at), "{at:?} opens for the person on it");
    }
    ui.map.tokens[0].at = (16, 16);
    ui.map.props.set(1, 1, TileKindId(0));
    let bricks = drawn(&columns(&ui));
    let left = (0..tile * tile).map(|i| (x + tile + i % tile, z + tile + i / tile))
        .flat_map(|(x, z)| (cells.top(x, z) + 1..cells.ceiling()).map(move |y| [x, y, z]))
        .filter(|at| cell(&bricks, *at).unwrap_or(0) != 0).count();
    assert_eq!(left, 0, "the GM's removal takes the trunk and its leaves");
}

#[test]
fn a_click_names_the_square_drawn_there_and_the_ground_under_a_tree() {
    let Some(mut board) = Board::with(mill_ford()) else { return };
    board.draw();
    let cells = board.ui.site_cells().unwrap();
    assert_eq!(board.source().world().unwrap().tile(), 15);
    let (mut squares, mut through) = (0, 0);
    for row in 8..24 {
        for col in 8..24 {
            let level = (cells.feet(&board.ui.map, (col, row)).unwrap() - cells.base()) as f32 / cells.step() as f32;
            let (x, y) = board.ui.geo.tile_to_screen((col, row), 0);
            let (x, y) = (x + board.ui.camera.0, y + board.ui.camera.1 - level * board.ui.geo.elev_step);
            let (w, h) = board.pane();
            if !(4.0..w - 4.0).contains(&x) || !(4.0..h - 4.0).contains(&y) { continue; }
            if let Some(BoardPick::Tile { at, .. }) = board.pick(x, y) {
                squares += usize::from(at == (col, row));
            }
        }
    }
    assert!(squares > 120, "{squares} squares answer to a click on them");
    let token = board.ui.map.tokens[0].clone();
    let world = board.source().world().unwrap();
    assert!(board.source().placeholders() == 0);
    let [_, feet, _] = world.stand(token.at, 0);
    assert!(feet > 0.0);
    let ground = board.ground().site().unwrap();
    for at in [(1, 1), (4, 2), (2, 6)] {
        let ([x, z], tile) = (cells.corner(), cells.tile());
        let from = [x + at.0 * tile + 7, cells.ceiling() - 1, z + at.1 * tile + 7];
        let along = [0.0, -1.0, 0.0];
        let hit = ground.ground_under(from.map(|v| v as f32 + 0.5), along, from).unwrap();
        assert_eq!(world.tile_of_voxel(hit), at);
        assert_eq!(hit[1], cells.top(from[0], from[2]));
        through += 1;
    }
    assert_eq!(through, 3);
}

#[test]
fn flat_tiles_stay_a_choice() {
    let mut ui = mill_ford();
    assert!(ui.site_ground().is_some() && ui.site_cells().is_some());
    ui.flat_ground = true;
    assert!(ui.site_ground().is_some() && ui.site_cells().is_none());
    let Some(mut board) = Board::with(ui) else { return };
    board.draw();
    assert_eq!(board.source().world().unwrap().tile(), 5);
    board.ui.flat_ground = false;
    board.draw();
    assert_eq!(board.source().world().unwrap().tile(), 15);
    assert!(board.ground().site().is_some());
}
