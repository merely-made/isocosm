use super::*;
use isometer_space::{Shape, places::{Kind, Places, Rules}};

fn ford(session: &Session) -> Id {
    session.sim.authored_site("the-ford").expect("the settled site").0
}

#[test]
fn mill_ford_founds_people_with_bodies_on_shaped_ground() {
    let session = session("mill-ford", 7, Execution::Individuals).unwrap();
    let site = ford(&session);
    for founder in &pack("mill-ford").unwrap().founders {
        let (_, person) = session.sim.authored_entity(&founder.key).unwrap();
        assert!(person.alive && person.resident_site() == Some(site), "{}", founder.key);
        let body = person.body.as_ref().expect("a founder's body");
        let around = body.aabb();
        let (low, high) = (around.min[1], around.max[1]);
        assert_eq!(high - low, 18, "eighteen cells stand 1.83 m at this base unit");
    }
    let volume = session.sim.volume(site, [0, 0], [480, 480], 16).unwrap();
    let materials = &session.sim.genesis().world.materials;
    let top = |x: i64, z: i64| {
        let y = (volume.datum..volume.ceiling()).rev()
            .find(|y| volume.material([x, *y, z]) != Some(volume.materials.air)).unwrap();
        (y, materials[usize::from(volume.material([x, y, z]).unwrap())].key.as_str())
    };
    assert_eq!(top(232, 97), (44, "world:water"), "the river");
    assert_eq!(top(255, 240), (44, "world:rock"), "the crossing");
    assert_eq!(top(97, 240), (48, "world:rock"), "the road");
    assert_eq!(top(127, 157).1, "world:terracotta", "tiled mill roof");
    assert!(top(157, 157).0 > top(127, 157).0, "ridge above eaves");
    assert_eq!(top(89, 321).1, "world:reed", "thatched barn");
    let at = |x, y, z| materials[usize::from(volume.material([x, y, z]).unwrap())].key.as_str();
    assert_eq!(at(127, 78, 157), "world:timber", "a mill house wall");
    assert_eq!(at(157, 48, 157), "world:timber", "its floor");
    assert_eq!(at(157, 49, 157), "world:air", "standing room");
    assert_eq!(at(157, 63, 188), "world:air", "clear entrance");
    assert_eq!(at(127, 63, 138), "world:air", "cut window");
    assert_eq!(at(127, 55, 138), "world:timber", "sill");
    for x in 120..195 {
        assert_eq!(top(x, 157).1, "world:terracotta", "continuous roof at {x}");
    }
    assert_eq!(top(22, 22).1, "world:leaf", "a tree");
    let places = Places::derive(&volume, Rules::default()).unwrap();
    let floor = places.place_at([157, 49, 157]).unwrap();
    assert_ne!(places.places[&floor].kind, Kind::Water);
    assert!(session.sim.authored_site("mill-house").is_some());
}

#[test]
fn a_grounded_pack_replays_and_survives_a_day() {
    let mut session = session("mill-ford", 7, Execution::Individuals).unwrap();
    let planted: Vec<_> = session.entries.iter().filter(|entry| {
        matches!(entry.command, crate::Command::PlantTreeV1 { .. })
    }).collect();
    let count: usize = pack("mill-ford").unwrap().trees.iter().map(|stand| stand.at.len()).sum();
    assert_eq!(planted.len(), count);
    assert!(planted.iter().all(|entry| entry.outcome == "planted"));
    assert!(serde_json::to_vec(&planted).unwrap().len() < count * 512, "store recipes, not undo patches");
    assert!(session.table_receipt(&planted[0].id).is_err());
    session.advance(1_440).unwrap();
    let saved = session.save();
    let loaded = Session::load(saved.clone(), Execution::Grouped).unwrap();
    assert_eq!(loaded.save().state_hash, saved.state_hash);
    let site = ford(&loaded);
    for founder in &pack("mill-ford").unwrap().founders {
        let (_, person) = loaded.sim.authored_entity(&founder.key).unwrap();
        assert!(person.alive && person.resident_site() == Some(site), "{}", founder.key);
    }
}

#[test]
fn a_pack_that_shapes_undeclared_ground_is_refused() {
    let mut pack = pack("mill-ford").unwrap();
    pack.ground = None;
    assert!(pack.genesis(7).unwrap_err().contains("does not declare"));
    let mut pack = super::pack("mill-ford").unwrap();
    pack.sites[1].ground = None;
    assert!(pack.genesis(7).unwrap_err().contains("declares no ground"));
}

#[test]
fn a_pack_without_ground_founds_as_before() {
    let mut pack = pack("mill-ford").unwrap();
    pack.ground = None;
    pack.lineage.body = None;
    pack.edits.clear();
    pack.trees.clear();
    for site in &mut pack.sites { site.ground = None; }
    for dwelling in &mut pack.dwellings { dwelling.plot = None; }
    let (genesis, sites) = pack.genesis(7).unwrap();
    assert!(genesis.world.footprint.is_none() && genesis.rules.skeleton.is_none());
    let mut session = Session::new(genesis, Execution::Individuals).unwrap();
    pack.found(&mut |c| session.command(c), &sites).unwrap();
    assert!(session.sim.authored_entity("ada").unwrap().1.body.is_none());
}

#[test]
fn ground_shapes_read_from_a_pack() {
    let pack = pack("mill-ford").unwrap();
    assert!(pack.edits.iter().all(|e| matches!(e.shape, Shape::Wall { .. })));
    assert_eq!(pack.dwellings.iter().filter(|d| d.plot.is_some()).count(), 4);
}

#[test]
fn a_loaded_world_follows_a_longer_save_and_refuses_another_past() {
    let mut world = session("mill-ford", 7, Execution::Grouped).unwrap();
    let held = crate::Session::load(world.save(), Execution::Grouped).unwrap();
    let entity = world.sim.authored_entity("ada").unwrap().0;
    world.advance(600).unwrap();
    world.command(Command::Kill { entity }).unwrap();
    world.advance(1_440).unwrap();
    let saved = world.save();
    let followed = held.clone().load_after(&saved).unwrap();
    assert_eq!(followed.save(), crate::Session::load(saved.clone(), Execution::Grouped).unwrap().save());
    let mut other = saved.clone();
    other.state_hash = held.save().state_hash;
    assert!(held.clone().load_after(&other).is_err());
    let mut other = saved.clone();
    other.entries[0].outcome.push('!');
    assert!(held.clone().load_after(&other).is_err());
    assert!(followed.load_after(&held.save()).is_err());
}
