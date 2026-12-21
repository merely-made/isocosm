use super::*;
use crate::{
    Command, Execution, Founding, Session,
    arrival::Arrival,
    schema::{EditBy, Method},
};
use isometer_space::{Atlas, Edit, Op, Shape, hunks::MatterTo, store, volume::Volume};

const EDGE: i64 = WORLD_SPAN / 2;

fn region(width: u32, shape: &str) -> Grid {
    Grid {
        shape: format!("shape:{shape}"),
        width,
        height: width,
        side: SITE_SIDE,
        elevation: [0, 0],
        relief: [0, 0],
        sea: Sea::Height { sea_height: 0 },
    }
}

fn live(grid: &Grid) -> Session {
    let now = std::time::Instant::now();
    let founding = Founding {
        seed: 1413,
        sites: grid.width * grid.height,
        map: Some(Layout::Grid(grid.clone())),
        ..Founding::default()
    };
    let genesis = founding.generate().unwrap();
    let world = Session::new(genesis, Execution::Grouped).unwrap();
    let held = world.sim.state().sites.len();
    let entities = world.sim.state().population.count();
    assert!(held <= 264);
    assert_eq!(entities, founding.population + held as u64);
    eprintln!(
        "{} sites: {held} held, {entities} entities, {} bytes, founded and saved in {:?}",
        founding.sites,
        serde_json::to_vec(&world.save()).unwrap().len(),
        now.elapsed()
    );
    world
}

fn material(session: &Session, at: CellAddress) -> u8 {
    let atlas = session.sim.atlas().unwrap();
    let base = store::Baseline::of(&atlas, at.site).unwrap();
    session.sim.state().stores.get(&at.site).map_or_else(
        || base.material(at.cell),
        |stored| store::material(stored, &base, at.cell),
    )
}

fn edit(at: CellAddress, op: Op) -> Command {
    Command::Edit {
        site: at.site,
        edit: Edit {
            op,
            shape: Shape::Box {
                min: at.cell,
                max: at.cell.map(|v| v + 1),
            },
        },
        by: EditBy::Dev,
        to: MatterTo::Carver,
    }
}

#[test]
fn signed_corners_and_distinct_topologies_have_exact_inverses() {
    let mut grid = region(GRID_SIDE, "plane");
    for x in [-EDGE, -1, 0, EDGE - 1] {
        for z in [-EDGE, -1, 0, EDGE - 1] {
            for y in [-EDGE, EDGE - 1] {
                let p = [x, y, z];
                assert_eq!(grid.position(grid.locate(p).unwrap()).unwrap(), p);
            }
        }
    }
    for value in [i64::MIN, -EDGE - 1, EDGE, i64::MAX] {
        for axis in 0..3 {
            let mut p = [0; 3];
            p[axis] = value;
            assert!(grid.locate(p).is_err());
        }
    }
    let end = grid.locate([EDGE - 1, 0, EDGE - 1]).unwrap();
    assert_eq!(grid.step(end, 1).unwrap(), None);
    grid.shape = "shape:ring".into();
    assert_eq!(
        grid.step(end, 1).unwrap(),
        Some(grid.locate([-EDGE, 0, EDGE - 1]).unwrap())
    );
    assert_eq!(grid.step(end, 2).unwrap(), None);
    grid.shape = "shape:torus".into();
    assert_eq!(
        grid.step(end, 2).unwrap(),
        Some(grid.locate([EDGE - 1, 0, -EDGE]).unwrap())
    );
    let origin = grid.locate([-1, 0, 0]).unwrap();
    assert_eq!(
        grid.step(origin, 1).unwrap(),
        Some(grid.locate([0; 3]).unwrap())
    );
}

#[test]
fn opening_a_chart_reads_a_halo_and_cannot_write_a_site_or_disclose_a_passage() {
    for width in [32, 256, 2048, GRID_SIDE] {
        let mut grid = region(width, "torus");
        grid.elevation = [-80, 91];
        grid.relief = [0, 5];
        let session = live(&grid);
        let before = session.sim.witness();
        let atlas = session.sim.atlas().unwrap();
        let end = u64::from(width).pow(2) - 1;
        let mut reads = vec![];
        for id in [0, end, end, 0] {
            let held = session.sim.site(id).unwrap();
            let volume =
                Volume::charted_region(&atlas, id, 8, &session.sim.state().stores, 1).unwrap();
            let chart = volume.chart.unwrap();
            assert!(chart.sites().len() <= 25);
            assert!(chart.tile([2, 0]).is_none());
            for dir in 0..4 {
                let (to, border) = atlas.border(id, dir).unwrap();
                assert_eq!(atlas.border(to, border.enters).unwrap().0, id);
                assert_eq!(chart.lattice(to).unwrap(), atlas.lattice(to).unwrap());
            }
            reads.push((held.into_owned(), atlas.lattice(id).unwrap()));
        }
        assert_eq!(reads[0], reads[3]);
        assert_eq!(reads[1], reads[2]);
        assert_eq!(before, session.sim.witness());
        assert!(session.sim.site(end + 1).is_err());
    }
}

#[test]
fn wet_footprints_and_edits_survive_remote_arrival_replay_undo_and_branching() {
    let mut grid = region(GRID_SIDE, "torus");
    let mut session = live(&grid);
    assert_eq!(
        SeaArea::founding(session.sim.genesis(), 1).unwrap().wet,
        [0; 2]
    );
    grid.sea = Sea::Height { sea_height: 1 };
    let flooded = live(&grid);
    let area = SeaArea::founding(flooded.sim.genesis(), 1).unwrap();
    assert_eq!(area.total, 1u128 << 60);
    assert_eq!(area.wet, [area.total; 2]);
    let below = grid.locate([-EDGE + 1, -EDGE, -EDGE + 1]).unwrap();
    let above = grid.locate([EDGE - 2, EDGE - 1, EDGE - 2]).unwrap();
    let atlas = session.sim.atlas().unwrap();
    let air = atlas.materials().unwrap().air;
    let rock = atlas.materials().unwrap().rock;
    assert_eq!(material(&session, below), rock);
    assert_eq!(material(&session, above), air);
    let before = session.sim.witness();
    let mut bad = below;
    bad.cell[1] -= 1;
    assert!(session.command(edit(bad, Op::Carve)).is_err());
    assert!(session.command(edit(above, Op::Fill(255))).is_err());
    assert_eq!(session.sim.witness(), before);
    session.command(edit(below, Op::Carve)).unwrap();
    session.command(edit(above, Op::Fill(rock))).unwrap();
    assert_eq!(material(&session, below), air);
    assert_eq!(material(&session, above), rock);
    let site = grid.locate([-EDGE, 0, EDGE - 1]).unwrap().site;
    let actor = session.sim.state().population.next_id;
    session
        .command(Command::Arrive(Arrival {
            site,
            lineage: "lineage:0".into(),
            method: Method::Reactive,
            accounts: Default::default(),
            traits: Default::default(),
            skills: Default::default(),
            disposition: [0; 5],
            character: None,
        }))
        .unwrap();
    session.advance(1).unwrap();
    let bytes = serde_json::to_vec(&session.save()).unwrap();
    let expected = session.sim.witness();
    drop(session);
    let reopened = Session::load_json(&bytes, Execution::Grouped).unwrap();
    assert_eq!(reopened.sim.witness(), expected);
    assert_eq!(
        reopened.sim.state().population.get(actor).unwrap().place,
        site
    );
    assert_eq!(material(&reopened, below), air);
    assert_eq!(material(&reopened, above), rock);
    assert_eq!(
        reopened
            .fork_at(1, "branch:remote".into())
            .unwrap()
            .sim
            .witness(),
        expected
    );
    let undo = reopened.prefix(0, 0).unwrap();
    assert_eq!(undo.sim.witness(), before);
}

#[test]
fn a_folded_edge_transports_the_actual_cell_and_its_orientation() {
    let mut grid = region(3 * 512, "sphere");
    grid.height = 2 * 512;
    let session = live(&grid);
    let atlas = session.sim.atlas().unwrap();
    for site in [0, 511, 512, 1535, u64::from(grid.width) * 512] {
        for (side, x, z) in [(0, 44, 0), (1, 65535, 88), (2, 123, 65535), (3, 0, 78)] {
            let start = CellAddress {
                site,
                cell: [x, -117, z],
            };
            let end = grid.step(start, side).unwrap().unwrap();
            let (next, border) = atlas.border(site, side).unwrap();
            assert_eq!(next, end.site);
            assert_eq!(grid.step(end, border.enters).unwrap(), Some(start));
        }
    }
}

#[test]
fn an_actor_uses_the_same_crossing_rule_again_after_landing_in_new_ground() {
    let grid = region(GRID_SIDE, "torus");
    let mut g = Founding {
        seed: 1413,
        sites: grid.width * grid.height,
        population: 8,
        cohort_size: 1,
        lineages: 1,
        map: Some(Layout::Grid(grid.clone())),
        ..Default::default()
    }
    .generate()
    .unwrap();
    let from = grid.locate([EDGE - 1, 0, -EDGE]).unwrap().site;
    g.found_site(from).unwrap();
    let actor = u64::from(grid.width).pow(2);
    let body = g.population.lift(actor).unwrap();
    body.place = from;
    body.method = Method::Deliberative;
    let cross = crate::generate::process(
        "move:east",
        crate::rules::Causation::Choice,
        vec![crate::rules::Effect::Cross { side: 1 }],
    );
    g.rules.processes.insert(cross.id.clone(), cross);
    let turns = g.sites[&from]
        .routes
        .iter()
        .find(|r| r.to == 0)
        .unwrap()
        .travel;
    g.rules.processes.get_mut("world:weather").unwrap().period = Some(turns);
    let mut tight = g.clone();
    tight
        .rules
        .processes
        .retain(|id, _| id == "world:weather" || id == "move:east");
    tight.rules.limits.events_per_advance = 1;
    let mut refused = Session::new(tight, Execution::Grouped).unwrap();
    refused
        .command(Command::Act {
            actor,
            target: None,
            process: "move:east".into(),
            cause: None,
        })
        .unwrap();
    let before = refused.sim.witness();
    assert!(
        refused
            .advance(turns)
            .unwrap_err()
            .contains("operation budget")
    );
    assert_eq!(before, refused.sim.witness());
    assert!(!refused.sim.state().sites.contains_key(&0));
    assert!(refused.sim.state().population.get(0).is_none());
    let mut session = Session::new(g, Execution::Grouped).unwrap();
    for to in [0, 1] {
        assert!(!session.sim.state().sites.contains_key(&to));
        let result = session
            .command(Command::Act {
                actor,
                target: None,
                process: "move:east".into(),
                cause: None,
            })
            .unwrap();
        let e = session.sim.state().population.get(actor).unwrap();
        let journey = e.journey.unwrap_or_else(|| panic!("no journey: {result}"));
        assert_eq!(journey.to, to);
        assert_eq!(journey.border.unwrap().side, 1);
        assert!(!session.sim.state().sites.contains_key(&to));
        session.advance(journey.arrives - journey.departed).unwrap();
        assert_eq!(
            session
                .sim
                .state()
                .population
                .get(actor)
                .unwrap()
                .resident_site(),
            Some(to)
        );
        assert_eq!(session.sim.state().population.get(to).unwrap().place, to);
        if to == 0 {
            assert_eq!(
                session.sim.state().sites[&to].conditions["world:weather"],
                1
            );
        }
        let saved = serde_json::to_vec(&session.save()).unwrap();
        session = Session::load_json(&saved, Execution::Grouped).unwrap();
    }
}

#[test]
fn ecology_declares_passages_by_direction_instead_of_expanding_the_world_graph() {
    let grid = region(GRID_SIDE, "torus");
    let start = std::time::Instant::now();
    let g = Founding {
        seed: 1413,
        sites: grid.width * grid.height,
        map: Some(Layout::Grid(grid)),
        ecology: true,
        population: 48,
        cohort_size: 4,
        lineages: 3,
        played: Some(crate::directing::Played {
            lineage: 1,
            region_sites: 2,
        }),
        ..Default::default()
    }
    .generate()
    .unwrap();
    let moves: Vec<_> = g
        .rules
        .processes
        .values()
        .filter(|p| p.effects.iter().any(crate::rules::Effect::travels))
        .collect();
    assert_eq!(moves.len(), 4);
    let mut world = Session::new(g, Execution::Grouped).unwrap();
    eprintln!(
        "played map: {} sites and {} processes founded in {:?}",
        world.sim.state().sites.len(),
        world.sim.genesis().rules.processes.len(),
        start.elapsed()
    );
    let actor = world
        .sim
        .state()
        .population
        .groups
        .iter()
        .find(|(_, group)| group.entity.method == Method::Deliberative)
        .unwrap()
        .0
        .to_owned();
    let participant = world.sim.join().unwrap();
    world.sim.take(participant, actor).unwrap();
    let source = world.sim.state().population.get(actor).unwrap().place;
    let to = world.sim.state().sites[&source].routes[0].to;
    assert!(world.sim.genesis().contains_site(to));
    world.sim.advance(3).unwrap();
    assert!(world.sim.state().sites.len() < 512);
}

#[test]
fn held_habitats_get_sunlight_and_one_reserved_actor_even_outside_the_seed_window() {
    let grid = region(GRID_SIDE, "plane");
    let mut g = Founding {
        seed: 1413,
        sites: grid.width * grid.height,
        population: 8,
        cohort_size: 1,
        lineages: 1,
        ecology: true,
        map: Some(Layout::Grid(grid)),
        ..Default::default()
    }
    .generate()
    .unwrap();
    let reserved = u64::from(g.founding.as_ref().unwrap().sites);
    let home = g.population.get(reserved).unwrap().place;
    assert_eq!(g.population.next_id, reserved + 8);
    assert!(g.sites.len() > 256);
    assert_eq!(g.population.count(), 8 + g.sites.len() as u64);
    let mut orphan = g.clone();
    orphan.population.groups.remove(&home);
    assert!(
        orphan
            .validate()
            .unwrap_err()
            .contains("reserved ground actor")
    );
    g.rules.sun = Some(crate::light::SunRules {
        tidal_lock: true,
        ..Default::default()
    });
    for site in g.sites.values_mut() {
        site.accounts.insert("sim:energy".into(), 0);
    }
    let mut world = Session::new(g, Execution::Grouped).unwrap();
    world.advance(1).unwrap();
    for (&id, site) in &world.sim.state().sites {
        assert!(site.accounts["sim:energy"] > 0, "unlit held site {id}");
        let body = world.sim.state().population.get(id).unwrap();
        assert_eq!(body.place, id);
        assert_eq!(body.method, Method::Inert);
    }
    let before = world.sim.witness();
    let first = world.sim.state().population.next_id;
    let remote = (0..64)
        .find(|id| {
            !world.sim.state().sites.contains_key(id)
                && world.sim.site(*id).unwrap().accounts["world:soil"] != 0
        })
        .unwrap();
    let stock = world.sim.site(remote).unwrap().accounts.clone();
    let mass = crate::spread::ledger_mass(
        &stock,
        &world.sim.genesis().rules,
        &world.sim.state().spreads,
    );
    assert_eq!(before, world.sim.witness());
    let established = world.sim.matter();
    for n in [1, 2] {
        world
            .command(Command::PlaceMatter {
                site: remote,
                account: "world:soil".into(),
                amount: 1,
            })
            .unwrap();
        assert_eq!(world.sim.state().population.next_id, first);
        assert_eq!(
            world.sim.state().sites[&remote].accounts["world:soil"],
            stock["world:soil"] + n
        );
        assert_eq!(world.sim.matter(), established + mass + u128::from(n));
        assert_eq!(world.sim.matter(), world.sim.conserved);
        assert_eq!(world.sim.issued(), u128::from(n));
    }
    world.advance(2).unwrap();
    assert_eq!(
        world.sim.state().sites[&remote].conditions["world:weather"],
        1
    );
    let saved = serde_json::to_vec(&world.save()).unwrap();
    let restored = Session::load_json(&saved, Execution::Grouped).unwrap();
    assert_eq!(restored.sim.witness(), world.sim.witness());
    assert_eq!(restored.sim.matter(), restored.sim.conserved);
}

#[test]
fn a_scattered_birth_establishes_ground_and_child_together_or_neither() {
    let grid = region(GRID_SIDE, "torus");
    let parent = u64::from(grid.width).pow(2);
    let mut g = Founding {
        seed: 1413,
        sites: grid.width * grid.height,
        population: 5,
        cohort_size: 1,
        lineages: 5,
        ecology: true,
        ecology_rates: crate::ecology::Rates::WorldTime,
        map: Some(Layout::Grid(grid)),
        ..Default::default()
    }
    .generate()
    .unwrap();
    let from = g.population.get(parent).unwrap().place;
    let child = g.population.next_id;
    assert!(
        g.sites[&from]
            .routes
            .iter()
            .all(|route| !g.sites.contains_key(&route.to))
    );
    assert_eq!(g.sites[&from].conditions["world:water"], 100);
    let crate::rules::Effect::Birth { scatter, .. } =
        &mut g.rules.processes.get_mut("sim:birth").unwrap().effects[0]
    else {
        unreachable!()
    };
    *scatter = Some("world:water".into());
    let mut tight = g.clone();
    tight.rules.limits.entities = tight.population.count() + 1;
    let mut refused = Session::new(tight, Execution::Grouped).unwrap();
    let before = refused.sim.witness();
    let receipt = refused.sim.execute(parent, None, "sim:birth", None);
    assert_eq!(
        receipt.outcome,
        crate::simulation::Outcome::Blocked("population limit".into())
    );
    assert_eq!(before, refused.sim.witness());
    let mut world = Session::new(g, Execution::Grouped).unwrap();
    let status = world
        .command(Command::Act {
            actor: parent,
            target: None,
            process: "sim:birth".into(),
            cause: None,
        })
        .unwrap();
    let state = world.sim.state();
    let site = state
        .population
        .get(child)
        .unwrap_or_else(|| panic!("{status}"))
        .place;
    assert_ne!(site, from);
    assert_eq!(state.population.get(site).unwrap().place, site);
    assert_eq!(state.sites.len(), world.sim.genesis().sites.len() + 1);
    let reached = state.reach.arrivals.values().next().unwrap();
    assert!(reached.contains_key(&site));
    assert!(reached.keys().any(|id| !state.sites.contains_key(id)));
    assert_eq!(state.sites[&site].conditions["world:water"], 100);
    assert_eq!(state.sites[&site].accounts["world:detritus"], 0);
    assert_eq!(world.sim.matter(), world.sim.conserved);
    let saved = serde_json::to_vec(&world.save()).unwrap();
    let restored = Session::load_json(&saved, Execution::Grouped).unwrap();
    assert_eq!(restored.sim.witness(), world.sim.witness());
}
