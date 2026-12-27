use super::*;
use cosmograph::{Command, Execution, schema::EditBy};
use isometer_space::{Edit, Op, Shape, hunks::MatterTo};

fn founded() -> (Session, GameBindings, Id) {
    let mut session = cosmograph::quickstart::session("mill-ford", 7, Execution::Grouped).unwrap();
    let game = found(&mut session).unwrap();
    let site = session.sim.authored_site("the-ford").unwrap().0;
    (session, GameBindings::decode(&game).unwrap(), site)
}

#[test]
fn founders_stand_apart_on_dry_squares_of_their_settlement() {
    let (session, game, site) = founded();
    let board = SiteBoard::read(&session, site, None).unwrap().unwrap();
    assert_eq!((board.columns, board.rows, board.grid.cells_per_square), (32, 32, 15));
    assert_eq!(game.positions().len(), 6);
    let mut taken = BTreeSet::new();
    for position in game.positions().values() {
        let at = position.current(&session).unwrap();
        let tile = board.tile(at).unwrap();
        assert_eq!(board.square(tile).unwrap().stand, Some(at));
        assert!(taken.iter().all(|t: &[u32; 2]| t[0].abs_diff(tile[0]).max(t[1].abs_diff(tile[1])) >= 2));
        taken.insert(tile);
    }
}

#[test]
fn a_board_reads_water_walls_doors_and_trees() {
    let (session, _, site) = founded();
    let board = SiteBoard::read(&session, site, None).unwrap().unwrap();
    let at = |x: i64, z: i64| board.square(board.tile([x, 0, z]).unwrap()).unwrap();
    assert!(at(232, 97).surface == "world:water" && at(232, 97).stand.is_none());
    assert!(at(127, 157).surface == "world:timber" && at(127, 157).stand.is_none());
    assert_eq!(at(157, 157).stand, Some([157, 49, 157]));
    assert_eq!(at(22, 22).cover.as_deref(), Some("world:leaf"));
    assert!(board.squares.iter().any(|s| s.cover.as_deref() == Some("world:willow")));
    assert!(board.squares.iter().filter(|s| s.cover.is_some()).all(|s| s.stand.is_none()));
    assert!(at(22, 22).stand.is_none() && at(22, 22).surface == "world:soil");
    assert!(at(255, 240).stand.is_some(), "the crossing joins both banks");
}

#[test]
fn people_stand_again_after_a_day_and_after_the_ground_changes() {
    let (mut session, game, site) = founded();
    let (key, position) = game.positions().iter().next().map(|(k, p)| (k.clone(), p.clone())).unwrap();
    let [x, y, z] = position.placement.at;
    session.command(Command::Edit { site, by: EditBy::Dev, to: MatterTo::Carver, edit: Edit { op: Op::Carve,
        shape: Shape::Box { min: [x - 7, y - 3, z - 7], max: [x + 8, y, z + 8] } } }).unwrap();
    session.advance(1_440).unwrap();
    let entries = session.entries.len();
    let next = GameBindings::decode(&restand(&mut session, game.encode().unwrap(), None).unwrap()).unwrap();
    next.validate(&session).unwrap();
    for held in next.positions().values() { held.current(&session).unwrap(); }
    assert_eq!(next.positions()[&key].placement.at, [x, y - 3, z]);
    let again = next.encode().unwrap();
    let settled = session.entries.len();
    assert!(settled > entries);
    assert_eq!(restand(&mut session, again.clone(), None).unwrap(), again);
    assert_eq!(session.entries.len(), settled);
}

#[test]
fn a_world_of_small_sites_has_no_board() {
    let session = Session::new(cosmograph::quickstart::pack("mill-ford").unwrap().genesis(7).unwrap().0, Execution::Grouped).unwrap();
    assert!(SiteBoard::read(&session, 0, Some(200)).unwrap().is_none());
}
