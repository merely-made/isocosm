use cosmograph::Session;
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle, Seat};
use isocosm_native::founding::{Blank, BlankTable, Land, PackSet};
use isocosm_native::native::{
    EditInput, GameBindings, NewCharacter, TableEdit, create_character, standing, submit_edit,
};
use isometer_space::{Edit, Op, Shape, table::TableAct};
use std::time::Instant;

fn blank(edition: &str, land: Land) -> BlankTable {
    let blank = Blank {
        living: false,
        name: "Harrow Vale".into(),
        seed: 7,
        edition: PackSet::bundled(edition).unwrap(),
        regions: [2, 2],
        land,
    };
    let clock = Instant::now();
    let table = blank.found().unwrap();
    eprintln!("{edition} {land:?} founded in {:?}", clock.elapsed());
    table
}

fn access(session: &Session, host: u64) -> OrdinaryAccess {
    OrdinaryAccess {
        participant: ParticipantHandle(host),
        seat: Seat::Dm,
        subject: session.sim.plays(host).map(EntityHandle),
    }
}

#[test]
fn a_blank_campaign_founds_for_every_bundled_edition_and_holds_a_character() {
    for (index, edition) in ["5e-srd", "pf2e-srd", "ars5"].into_iter().enumerate() {
        let land = Land::ALL[index];
        let BlankTable {
            mut session,
            mut sections,
            host,
        } = blank(edition, land);
        assert_eq!(isocosm_native::ruleset::edition(&sections).unwrap(), edition);
        let expected: [(&str,u64); 3] = [
            ("ae31ef12347370a07f1cbb8b926b525e9a2fc49aa9487847af5b2192a9d79f5f", 11647118984077109107),
            ("41330681d8bd14f5ac5a20ac3ca3d82108d552f0ddafe9c37db3ce9b9cb062cb", 6097485858500152860),
            ("43a77419705f64b23e9f3d4a8aaed39ac3ef1faa83fbc8e594ecb62fbab0a471", 14763798503825825722),
        ];
        let opening = session.save();
        assert_eq!((opening.genesis_digest.as_str(), opening.state_hash), expected[index]);
        let site = 0;
        let at = standing(&session, site, [40, 40]).unwrap();
        let clock = Instant::now();
        let who = access(&session, host);
        let new = NewCharacter {
            name: "Ada Fen".into(),
            tags: Default::default(),
            site,
            at,
            player: None,
            appearance: None,
        };
        let (key, entity, game) =
            create_character(&mut session, sections.remove("vtt").unwrap(), who, &new).unwrap();
        eprintln!("character placed in {:?}", clock.elapsed());
        assert_eq!(key, "ada-fen");
        let bindings = GameBindings::decode(&game).unwrap();
        assert_eq!(bindings.positions()[&key].entity, entity);
        assert_eq!(bindings.positions()[&key].current(&session).unwrap(), at);

        let grass = session
            .sim
            .genesis()
            .world
            .materials
            .iter()
            .position(|m| m.key == "build:brick")
            .unwrap() as u8;
        let wall = TableEdit::Act(TableAct::Brush {
            edit: Edit {
                op: Op::Fill(grass),
                shape: Shape::Box {
                    min: [50, at[1], 50],
                    max: [55, at[1] + 4, 51],
                },
            },
            content: None,
            to: Default::default(),
        });
        let clock = Instant::now();
        let who = access(&session, host);
        let (outcome, game) = submit_edit(
            &mut session,
            game,
            who,
            &EditInput::new(site, wall, None),
            false,
        )
        .unwrap();
        eprintln!("wall built in {:?}: {outcome}", clock.elapsed());
        assert_eq!(
            standing(&session, site, [52, 50]).unwrap()[1],
            at[1] + 4,
            "the wall stands on the ground"
        );
        let bindings = GameBindings::decode(&game).unwrap();
        assert_eq!(
            bindings.positions()[&key].current(&session).unwrap(),
            at,
            "building elsewhere leaves a character where it stood"
        );
        sections.insert("vtt".into(), game);
    }
}

#[test]
fn a_carried_world_founds_as_a_campaign_with_its_people_standing_on_its_ground() {
    use isocosm_native::founding::Quickstart;
    let (name, pack) = Quickstart::carried().into_iter().next().unwrap();
    let edition = PackSet::bundled("5e-srd").unwrap();
    let clock = Instant::now();
    let BlankTable { session, sections, host } =
        Quickstart { name: name.clone(), seed: 7, edition, pack }.found().unwrap();
    eprintln!("{name} founded in {:?}", clock.elapsed());
    assert_eq!(isocosm_native::ruleset::edition(&sections).unwrap(), "5e-srd");
    let opening = session.save();
    assert_eq!(opening.genesis_digest, "d07696fc76f78299880f8d8c713ace258ec0e6cb608b3234058dfd751422ca34");
    assert_eq!(opening.state_hash, 9843814219014233768);
    let state = isocosm_native::ruleset::State::read(&sections).unwrap().unwrap();
    assert!(state.cells_per_square.unwrap() > 5, "a founded world keeps its own finer cells");
    let bindings = GameBindings::decode(&sections["vtt"]).unwrap();
    assert!(bindings.positions().len() >= 2, "the founders are on the map");
    for (key, held) in bindings.positions() {
        assert!(held.spatial.is_some(), "{key} sees from where they stand");
        held.current(&session).unwrap();
    }
    assert!(session.sim.state().population.get(host).is_some());
    let built = session.sim.genesis().world.materials.iter().any(|held| held.key == "build:stone-block");
    assert!(built, "the building blocks are there to build with");
}

#[test]
fn a_living_campaign_uses_the_starter_on_the_table_grid() {
    for (n, land) in [2, 4, 8].into_iter().zip(Land::ALL) {
        let blank = Blank {
            living: true,
            name: "Living vale".into(),
            seed: 3,
            edition: PackSet::bundled("5e-srd").unwrap(),
            regions: [n, n],
            land,
        };
        let start = Instant::now();
        let BlankTable { mut session, host, .. } = blank.found().unwrap();
        let sim = &mut session.sim;
        let founding = sim.genesis().founding.as_ref().unwrap();
        assert!(founding.ecology && founding.real_time && founding.played.is_none());
        assert!(sim.genesis().rules.daily.is_some());
        assert!(founding.movement.is_none());
        assert!(sim.genesis().rules.directing_ref().movement.is_none());
        assert_eq!(sim.daily_refusal(), None);
        assert_eq!(sim.state().sites.len(), (n * n) as usize);
        assert_eq!(sim.settled_places().len(), (n * n - 1) as usize, "{:?}", sim.daily_unread());
        assert!(sim.window_for(host, "vtt").is_some());
        eprintln!("living {n}x{n}: {:?}, {} poses", start.elapsed(), sim.state().spatial_poses.len());
    }
}
