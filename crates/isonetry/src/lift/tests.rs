use super::*;
use crate::native_table::table_digest;
use crate::{ClientSession, GameEvent, GameSnapshot, HostSession, NetMessage, PeerId};
use cosmograph::{Command, Execution, schema::EditBy};
use isocosm_core::{Layer, SessionEvent, TurnList};
use isometer_space::{Edit, Op, Shape, hunks::MatterTo};

fn founded() -> HostSession {
    let mut host = HostSession::new(GameSnapshot { map: MapDocument::new("origin", 4, 4), turns: TurnList::new(),
        roll_log: vec![], journal: vec![], inventories: BTreeMap::new(), generations: vec![], maps: BTreeMap::new(),
        active_map: None, world: Default::default(), native: None, native_table: None, clocks: BTreeMap::new(),
        party_cap: 4, last_beats: vec![], beat_seq: 0, applied_actions: BTreeSet::new() });
    host.commit_native_quickstart(cosmograph::quickstart::PACKS[0].1, 7, Execution::Individuals).unwrap();
    host
}

fn name(map: &MapDocument, grid: &TileGrid<TileKindId>, at: (u32, u32)) -> String {
    map.tile_kinds[usize::from(grid.get(at.0, at.1).unwrap().0)].clone()
}

fn agrees(host: &HostSession) {
    let state = host.state();
    let campaign = state.native.as_ref().unwrap().load(Execution::Grouped).unwrap();
    state.native_table.as_ref().unwrap().validate(state, campaign.table_session()).unwrap();
}

fn advance(host: &mut HostSession, commands: &[Command], ticks: u64) {
    let world = host.state().native.clone().unwrap();
    let next = world.load(Execution::Grouped).unwrap().with_commands(commands, ticks).unwrap();
    host.try_local_event(GameEvent::NativePublished(crate::NativePublication::update(&world, &next).unwrap())).unwrap();
}

#[test]
fn founding_mill_ford_opens_its_ground_with_its_people_on_it() {
    let host = founded();
    let state = host.state();
    assert_eq!(state.active_map.as_deref(), Some("the-ford"));
    assert_eq!(state.maps.keys().map(String::as_str).collect::<Vec<_>>(), ["alder-wood", "north-meadows", "the-ford"]);
    let map = &state.map;
    assert_eq!((map.name.as_str(), map.ground.width(), map.ground.height()), ("the ford", 32, 32));
    assert_eq!(name(map, &map.ground, (15, 6)), "water");
    assert_eq!(name(map, &map.ground, (17, 16)), "stone");
    assert_eq!(name(map, &map.ground, (8, 10)), "timber");
    assert_eq!(name(map, &map.props, (1, 1)), "tree");
    assert!(map.elevation.get(8, 10) > map.elevation.get(10, 10), "walls rise over the floor they hold");
    let mut names: Vec<_> = map.tokens.iter().map(|t| map.sheet(t.id).unwrap().text("name").unwrap().to_owned()).collect();
    names.sort();
    assert_eq!(names.len(), 6);
    assert!(names[0].contains("Ada"), "{names:?}");
    assert_eq!(state.turns.entries().len(), 6);
    agrees(&host);
    let bytes = postcard::to_allocvec(&host.on_connect(PeerId(1)).pop().unwrap().1).unwrap();
    let mut client = ClientSession::new();
    client.on_message(postcard::from_bytes::<NetMessage>(&bytes).unwrap());
    assert_eq!(client.state(), Some(state));
}

#[test]
fn a_person_walks_the_ground_and_water_refuses_them() {
    let mut host = founded();
    let token = host.state().map.tokens[0].clone();
    let session = host.state().native.as_ref().unwrap().load(Execution::Grouped).unwrap();
    let board = SiteBoard::read(session.table_session(), host.state().native_table.as_ref().unwrap()
        .active(host.state()).unwrap().lifted.as_ref().unwrap().site, None).unwrap().unwrap();
    let free = board.tiles().find(|(tile, square)| square.stand.is_some()
        && !host.state().map.tokens.iter().any(|t| t.at == (tile[0] as i32, tile[1] as i32))).unwrap().0;
    let to = (free[0] as i32, free[1] as i32);
    host.try_local_event(GameEvent::Map(SessionEvent::TokenMoved { id: token.id, to })).unwrap();
    assert_eq!(host.state().map.token(token.id).unwrap().at, to);
    agrees(&host);
    let before = table_digest(host.state().native_table.as_ref());
    let refused = host.try_local_event(GameEvent::Map(SessionEvent::TokenMoved { id: token.id, to: (15, 6) })).unwrap_err();
    assert!(refused.contains("nobody can stand"), "{refused}");
    assert_eq!(table_digest(host.state().native_table.as_ref()), before);
}

#[test]
fn the_board_follows_time_and_changed_ground_and_keeps_what_the_gm_painted() {
    let mut host = founded();
    let site = host.state().native_table.as_ref().unwrap().active(host.state()).unwrap().lifted.as_ref().unwrap().site;
    let mut painted = host.state().map.clone();
    let rubble = painted.intern_tile_kind("water");
    host.try_local_event(GameEvent::Map(SessionEvent::TilePlaced { layer: Layer::Ground, at: (2, 20), kind: rubble })).unwrap();
    let pit = Command::Edit { site, by: EditBy::Dev, to: MatterTo::Carver, edit: Edit { op: Op::Fill(3),
        shape: Shape::Box { min: [45, 30, 330], max: [60, 90, 345] } } };
    advance(&mut host, &[pit], 1_440);
    let map = &host.state().map;
    assert_eq!(name(map, &map.ground, (3, 22)), "stone", "new rock shows");
    assert!(map.elevation.get(3, 22) > map.elevation.get(5, 22));
    assert_eq!(name(map, &map.ground, (2, 20)), "water", "the GM's paint stays");
    assert_eq!(map.tokens.len(), 6);
    agrees(&host);
}

#[test]
fn a_dead_person_lies_where_they_fell() {
    let mut host = founded();
    let session = host.state().native.as_ref().unwrap().load(Execution::Grouped).unwrap();
    let entity = session.table_session().sim.authored_entity("ada").unwrap().0;
    let at = host.state().map.token(TokenId(entity as u32)).unwrap().at;
    advance(&mut host, &[Command::Kill { entity }], 0);
    let token = TokenId(entity as u32);
    assert!(host.state().map.is_defeated(token));
    assert_eq!(host.state().map.token(token).unwrap().at, at);
    assert_eq!(host.state().map.tokens.len(), 6);
    agrees(&host);
}
