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
