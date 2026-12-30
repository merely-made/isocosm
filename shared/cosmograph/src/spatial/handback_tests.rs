use super::*;
use crate::{Command, Execution, Founding, Session, attention::{Region, WindowAttention}, bodied::Bodies,
    directing::Played, map::{Grid, Layout, Sea}, schema::Method};
use foraging::Travel;

fn world(walks: bool) -> (Session, Id, Id) {
    let mut g = Founding {
        seed: 8, population: 256, sites: 6, ecology: true, bodies: Some(Bodies::default()),
        map: Some(Layout::Grid(Grid { width: 3, height: 2, sea: Sea::Height { sea_height: 0 }, ..Grid::drawn(8) })),
        played: Some(Played { lineage: 1, region_sites: 2 }), ..Default::default()
    }.generate().unwrap();
    embodiment::declare(&mut g).unwrap();
    g.rules.speed = Some(crate::speed::Speed::froude(g.world.base_unit_micrometres));
    g.rules.foreground_walks = walks;
    let t = g.rules.spatial_templates.clone().unwrap();
    let mut s = Session::new(g, Execution::Individuals).unwrap();
    let p: u64 = s.command(Command::Join).unwrap().strip_prefix("participant:").unwrap().parse().unwrap();
    let critter = s.sim.state().spatial_poses.keys().copied()
        .find(|id| s.sim.state().population.get(*id).is_some_and(|e| e.alive && e.method == Method::Deliberative))
        .expect("a posed deliberative founder");
    s.command(Command::Take { participant: p, critter }).unwrap();
    let at = s.sim.state().spatial_poses[&critter].clone();
    let w = embodiment::site_window(&t, at.pose.at);
    let frame = Region::Frame { site: at.site, min: w.min, max: w.max };
    s.attach_window(p, "mesocosm".into(), WindowAttention { examined: Some(frame), ..Default::default() }).unwrap();
    let other = s.sim.state().spatial_poses.iter().find(|(id, r)| **id != critter && r.site == at.site)
        .map(|(id, _)| *id).expect("another body at the site");
    (s, critter, other)
}

fn depart(s: &mut Session, critter: Id, other: Id) {
    let at = s.sim.state().spatial_poses[&other].pose.at;
    let arrives = s.sim.state().tick + 1;
    s.sim.state.spatial_poses.get_mut(&critter).unwrap().travel = Some(Travel { target: other, at, arrives });
}

fn minute(s: &mut Session, handbacks: &[Handback]) {
    let (mut births, mut steps, mut terrain) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        match s.try_advance_round_spatial(1, &terrain, &steps, &[], &births, handbacks).unwrap() {
            SpatialAdvance::Advanced(_) => return,
            SpatialAdvance::Birth(p) => births.push(BirthResolution { request: p.request, geometry: Err("test".into()) }),
            SpatialAdvance::Step(p) => steps.push(Resolution { request: p.request, geometry: Err("test".into()) }),
            SpatialAdvance::Terrain(p) => terrain.push(TerrainResolution { request: p.request, geometry: Err("test".into()) }),
        }
    }
}

fn moved(s: &Session, critter: Id) -> Handback {
    let sim = &s.sim;
    let t = sim.genesis().rules.spatial_templates.clone().unwrap();
    let held = sim.state().spatial_poses[&critter].clone();
    let placed: BTreeMap<Id, _> = sim.state().spatial_poses.iter()
        .filter(|(id, r)| **id != critter && r.site == held.site).map(|(id, r)| (*id, r.pose.clone())).collect();
    let pose = embodiment::place_within(sim, &t, critter, held.site, &t.window, &placed).unwrap();
    let e = sim.state().population.get(critter).unwrap();
    Handback {
        actor: critter, site: held.site, body_revision: e.body_revision, terrain_revision: sim.terrain_revision(),
        geometry: ArrivalGeometry { window: embodiment::site_window(&t, pose.at),
            eye: std::array::from_fn(|k| pose.at[k] + t.eye[k]), pose, places: t.places },
        contacts: Vec::new(),
        exertion: None,
    }
}

fn pose_of(s: &Session, id: Id) -> Pose { s.sim.state().spatial_poses[&id].pose.clone() }

#[test]
fn an_accepted_handback_ends_the_journey_a_refused_one_keeps_it() {
    for walks in [true, false] {
        let (base, critter, other) = world(walks);
        let mut control = base.clone();
        depart(&mut control, critter, other);
        let start = pose_of(&control, critter);
        minute(&mut control, &[]);
        assert!(control.sim.state().spatial_poses[&critter].travel.is_none(), "walks {walks}: the journey came due");
        assert_ne!(pose_of(&control, critter), start, "walks {walks}: the control body was landed by its journey");

        let mut accepted = base.clone();
        depart(&mut accepted, critter, other);
        let h = moved(&accepted, critter);
        minute(&mut accepted, std::slice::from_ref(&h));
        assert!(accepted.sim.spatial_handbacks()[0].patch.is_ok(), "{:?}", accepted.sim.spatial_handbacks());
        assert!(accepted.sim.state().spatial_poses[&critter].travel.is_none());
        assert_eq!(pose_of(&accepted, critter), h.geometry.pose, "walks {walks}: not moved again when due");
        minute(&mut accepted, &[]);
        assert_eq!(pose_of(&accepted, critter), h.geometry.pose, "walks {walks}: still there a tick later");

        let mut refused = base.clone();
        depart(&mut refused, critter, other);
        let mut bad = moved(&refused, critter);
        bad.body_revision += 1;
        let before = refused.sim.state().spatial_poses[&critter].travel.clone();
        minute(&mut refused, std::slice::from_ref(&bad));
        assert!(refused.sim.spatial_handbacks()[0].patch.is_err());
        assert_eq!(pose_of(&refused, critter), pose_of(&control, critter), "walks {walks}: the journey ran as without it");
        assert!(before.is_some());
    }
}

#[test]
fn the_world_rule_is_absent_from_a_world_without_it() {
    let rules = |walks| {
        let mut g = Founding { seed: 8, population: 16, sites: 2, ..Default::default() }.generate().unwrap();
        g.rules.foreground_walks = walks;
        serde_json::to_string(&g.rules).unwrap()
    };
    let (off, on) = (rules(false), rules(true));
    assert!(!off.contains("foreground_walks"), "an absent rule writes no field");
    assert!(on.contains("\"foreground_walks\":true"));
    assert_eq!(on.replace(",\"foreground_walks\":true", ""), off, "the rule adds only its field");
}

fn requests(s: &mut Session) -> (usize, usize) {
    let (mut births, mut steps, mut terrain) = (Vec::new(), Vec::new(), Vec::new());
    let seen = s.sim.in_view();
    let (mut near, mut far) = (0, 0);
    loop {
        match s.try_advance_round_spatial(1, &terrain, &steps, &[], &births, &[]).unwrap() {
            SpatialAdvance::Advanced(_) => return (near, far),
            SpatialAdvance::Birth(p) => births.push(BirthResolution { request: p.request, geometry: Err("test".into()) }),
            SpatialAdvance::Terrain(p) => terrain.push(TerrainResolution { request: p.request, geometry: Err("test".into()) }),
            SpatialAdvance::Step(p) => {
                if seen.contains(&p.request.actor) { near += 1 } else { far += 1 }
                steps.push(Resolution { request: p.request, geometry: Err("test".into()) });
            },
        }
    }
}

#[test]
fn under_the_rule_the_tick_asks_for_no_walk_of_a_body_in_view() {
    let (mut off, mut on) = ((0, 0), (0, 0));
    for (walks, total) in [(false, &mut off), (true, &mut on)] {
        let (mut s, _, _) = world(walks);
        assert!(!s.sim.in_view().is_empty(), "walks {walks}: a body is in view");
        for _ in 0..40 {
            let (near, far) = requests(&mut s);
            total.0 += near;
            total.1 += far;
        }
    }
    assert!(off.0 > 0, "the world without the rule asks for walks of bodies in view: {off:?}");
    assert_eq!(on.0, 0, "the world with the rule asks for none: {on:?}");
}

#[test]
fn handback_exertion_settles_stalled_attempts_within_single_tick_rate_and_refuses_stale() {
    let (mut s, critter, _) = world(true);
    let matter_before = s.sim.matter();
    let held = s.sim.state().spatial_poses[&critter].clone();
    let t = s.sim.genesis().rules.spatial_templates.clone().unwrap();
    let e = s.sim.state().population.get(critter).unwrap();
    let effector = e.living().next().unwrap().0;
    let (_, _, _, per_tick_cap) =
        crate::exertion::upkeep_plan(&s.sim.genesis().rules, e).unwrap();

    let stalled = Handback {
        actor: critter,
        site: held.site,
        body_revision: e.body_revision,
        terrain_revision: s.sim.terrain_revision(),
        geometry: ArrivalGeometry {
            window: embodiment::site_window(&t, held.pose.at),
            eye: std::array::from_fn(|k| held.pose.at[k] + t.eye[k]),
            pose: held.pose.clone(),
            places: t.places,
        },
        contacts: Vec::new(),
        exertion: Some(HandbackExertion {
            attempted_milli: 750,
            slip_work: 900,
            effectors: vec![effector],
        }),
    };

    let mut stale = stalled.clone();
    stale.body_revision += 1;
    let mut s_stale = s.clone();
    minute(&mut s_stale, std::slice::from_ref(&stale));
    assert!(s_stale.sim.spatial_handbacks()[0].patch.is_err());
    assert!(s_stale.sim.spatial_handbacks()[0].exertion.is_none());
    assert!(s_stale.sim.state().population.get(critter).unwrap().spent.is_none());

    let mut bad_slip = stalled.clone();
    bad_slip.exertion.as_mut().unwrap().slip_work = 1025;
    let mut s_bad = s.clone();
    minute(&mut s_bad, std::slice::from_ref(&bad_slip));
    assert!(
        s_bad.sim.spatial_handbacks()[0]
            .patch
            .as_ref()
            .unwrap_err()
            .contains("slip work")
    );
    assert!(s_bad.sim.spatial_handbacks()[0].exertion.is_none());

    minute(&mut s, std::slice::from_ref(&stalled));
    let report = &s.sim.spatial_handbacks()[0];
    assert!(report.patch.is_ok(), "{report:?}");
    let settled = report.exertion.expect("exertion settled");
    assert_eq!(settled.attempted_milli, 750);
    assert_eq!(settled.slip_work, 900);
    assert!(settled.spent_mg > 0 && settled.spent_mg <= per_tick_cap);
    assert_eq!(s.sim.matter(), matter_before);
    assert_eq!(pose_of(&s, critter), held.pose);
    assert!(s.sim.state().population.get(critter).unwrap().spent.is_some());
}
