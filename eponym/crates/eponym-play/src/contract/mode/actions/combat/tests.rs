use super::*;
use cosmograph::{
    Execution,
    geometry::{Body, Sketch},
    probe::BodyFounding,
    schema::Part,
};

fn target() -> Session {
    let mut genesis = BodyFounding {
        sites: [1, 1],
        producers: [0, 0],
        grazers: [1, 1],
        cohort: 1,
        ..Default::default()
    }
    .generate()
    .unwrap()
    .genesis;
    genesis.rules.processes.clear();
    genesis.rules.competitions.clear();
    let parts = (0..3).map(|i| {
        (
            i,
            Sketch {
                parent: (i != 0).then_some(0),
                half_extent: [2; 3],
                offset: [i as i32 * 6, 0, 0],
                situs: Some([0, i as u8, 0]),
                part: Part {
                    functions: ["function:contract".to_string()].into(),
                    cells: [("function:contract".to_string(), 8)].into(),
                    matter: [("tissue:1".to_string(), 100)].into(),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
    });
    genesis
        .population
        .lift(1)
        .unwrap()
        .embody(Body::sketch(parts));
    Session::new(genesis, Execution::Individuals).unwrap()
}

fn hit(part: u32, harm: u16) -> ResolvedStrike {
    ResolvedStrike {
        source: PartId(0),
        outcome: StrikeOutcome::Hit {
            part: PartId(part),
            quality: 1,
            harm,
        },
    }
}

#[test]
fn a_sever_does_not_erase_the_other_hit_or_charge_a_part_twice() {
    let mut s = target();
    let volley = [
        hit(2, 25),
        ResolvedStrike {
            source: PartId(1),
            outcome: StrikeOutcome::Miss,
        },
        hit(2, 2),
        hit(1, 1),
    ];
    let before = s.save();
    assert!(injury(&mut s, 1, Injury::Volley(&volley, 24), &[vec![]]).is_err());
    assert_eq!(s.save(), before);
    injury(&mut s, 1, Injury::Volley(&volley, 24), &[vec![], vec![]]).unwrap();
    let mut paid = Vec::new();
    for entry in &s.entries {
        let Command::Owned { command, .. } = &entry.command else {
            panic!()
        };
        let Command::Wound {
            part: Some(part),
            cells,
            ..
        } = command.as_ref()
        else {
            panic!()
        };
        paid.push((*part, *cells));
    }
    assert_eq!(
        paid.iter().map(|(part, _)| *part).collect::<Vec<_>>(),
        [PartId(2), PartId(1)]
    );
    let body = s.sim.state().population.get(1).unwrap();
    assert!(body.lives(PartId(0)));
    assert!(body.lives(PartId(1)));
    assert!(!body.lives(PartId(2)));
    assert!(!body.parts[&PartId(1)].lost.is_empty());
    assert!(body.parts[&PartId(0)].lost.is_empty());
    let after = s.save();
    assert!(injury(&mut s, 1, Injury::Volley(&[hit(2, 1)], 24), &[vec![]]).is_err());
    assert_eq!(s.save(), after);
    let loaded = Session::load(after, Execution::Individuals).unwrap();
    assert_eq!(loaded.sim.state(), s.sim.state());
}

#[test]
fn an_oversized_hit_can_only_spend_the_cells_of_its_part() {
    let session = target();
    let body = session.sim.state().population.get(1).unwrap();
    let cells = cosmograph::anatomy::living_cells(body.extent(PartId(1)), &body.parts[&PartId(1)]);
    assert_eq!(
        wounds(body, Injury::Volley(&[hit(1, 100)], 101)).unwrap(),
        [(Some(PartId(1)), cells)]
    );
    assert_eq!(
        wounds(body, Injury::Fall(100)).unwrap(),
        [(None, 3 * cells)]
    );
}
