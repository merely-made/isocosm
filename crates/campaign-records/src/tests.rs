use mere_records::changes::judged_over;
use serde_json::json;

use super::*;

const SESSION: &str = "0123456789abcdef0123456789abcdef";

fn digest(name: &str) -> String {
    name.bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        + &"0".repeat(64)[name.len() * 2..]
}

fn at(sequence: u64, name: &str) -> Point {
    Point {
        sequence,
        digest: digest(name),
    }
}

fn played(at_ms: u64) -> Played {
    Played {
        device: "desk".into(),
        at_ms,
    }
}

fn body(name: &str) -> Body {
    Body {
        reference: json!({ "name": name }),
        sha256: digest(name),
        bytes: 9,
    }
}

fn start(sequence: u64, name: &str) -> Start {
    Start {
        at: at(sequence, name),
        played: played(sequence),
        body: body(name),
    }
}

fn part(after: Point, to: Point) -> Part {
    let (played, body) = (played(to.sequence), Some(body("part")));
    Part {
        after,
        to,
        between: Vec::new(),
        played,
        body,
    }
}

fn campaign(name: &str, set_ms: u64) -> Campaign {
    Campaign {
        name: name.into(),
        away: false,
        set_ms,
    }
}

fn shared(starts: &[Start], parts: &[Part]) -> Records {
    let mut records = Records::default();
    put_campaign(&mut records, SESSION, &campaign("Vale", 1)).unwrap();
    for start in starts {
        put_start(&mut records, SESSION, start).unwrap();
    }
    for part in parts {
        put_part(&mut records, SESSION, part).unwrap();
    }
    validate(&records).unwrap();
    records
}

fn chain(starts: &[Start], parts: &[Part]) -> Chain {
    Chain::of(&shared(starts, parts), SESSION).unwrap()
}

fn ends(chain: &Chain) -> Vec<Point> {
    chain
        .ends()
        .into_iter()
        .filter(|end| !end.aside)
        .map(|end| end.point)
        .collect()
}

fn steps(route: &Route<'_>) -> (Option<u64>, Vec<u64>) {
    let parts = route.parts.iter().map(|part| part.to.sequence).collect();
    (route.start.map(|start| start.at.sequence), parts)
}

#[test]
fn a_campaign_is_followed_from_its_start_to_its_end() {
    let (first, second) = (part(at(0, "a"), at(3, "b")), part(at(3, "b"), at(7, "c")));
    let chain = chain(&[start(0, "a")], &[second, first]);
    assert_eq!(ends(&chain), [at(7, "c")]);
    let end = at(7, "c");
    assert_eq!(
        steps(&chain.route(None, &end).unwrap()),
        (Some(0), vec![3, 7])
    );
    assert_eq!(
        steps(&chain.route(Some(&at(3, "b")), &end).unwrap()),
        (None, vec![7])
    );
    assert_eq!(
        steps(&chain.route(Some(&end), &end).unwrap()),
        (None, vec![])
    );
    assert_eq!(chain.standing(&end, &end), Standing::Same);
    assert_eq!(chain.standing(&at(3, "b"), &end), Standing::Behind);
    assert_eq!(chain.standing(&at(9, "z"), &end), Standing::Elsewhere);
    assert_eq!(
        steps(&chain.route(Some(&at(9, "z")), &end).unwrap()),
        (Some(0), vec![3, 7])
    );
}

#[test]
fn play_on_two_devices_apart_leaves_two_ends_until_one_is_chosen() {
    let trunk = part(at(0, "a"), at(3, "b"));
    let (desk, laptop) = (part(at(3, "b"), at(5, "d")), part(at(3, "b"), at(6, "e")));
    let mut records = shared(&[start(0, "a")], &[trunk, desk, laptop]);
    let now = |records: &Records| ends(&Chain::of(records, SESSION).unwrap());
    assert_eq!(now(&records), [at(6, "e"), at(5, "d")]);
    let before = records.clone();
    put_aside(
        &mut records,
        SESSION,
        &Aside {
            end: at(6, "e"),
            set_ms: 1,
        },
    )
    .unwrap();
    assert_eq!(now(&records), [at(5, "d")]);

    let mut other = before.clone();
    put_aside(
        &mut other,
        SESSION,
        &Aside {
            end: at(5, "d"),
            set_ms: 2,
        },
    )
    .unwrap();
    let merged = Campaigns.merge(&[before], &records, &other).unwrap();
    assert_eq!(
        now(&merged),
        [at(6, "e"), at(5, "d")],
        "nothing is lost to two choices"
    );
}

#[test]
fn an_end_set_aside_is_offered_again_once_it_is_played_on() {
    let trunk = part(at(0, "a"), at(3, "b"));
    let (desk, laptop) = (part(at(3, "b"), at(5, "d")), part(at(3, "b"), at(6, "e")));
    let mut records = shared(&[start(0, "a")], &[trunk, desk, laptop]);
    put_aside(
        &mut records,
        SESSION,
        &Aside {
            end: at(6, "e"),
            set_ms: 1,
        },
    )
    .unwrap();
    put_part(&mut records, SESSION, &part(at(6, "e"), at(8, "f"))).unwrap();
    let chain = Chain::of(&records, SESSION).unwrap();
    assert_eq!(ends(&chain), [at(8, "f"), at(5, "d")]);
}

#[test]
fn a_joined_part_serves_a_device_that_stands_inside_it() {
    let mut joined = part(at(0, "a"), at(7, "c"));
    joined.between = vec![at(3, "b"), at(5, "d")];
    let after = part(at(7, "c"), at(9, "f"));
    let apart = part(at(3, "b"), at(4, "e"));
    let chain = chain(&[start(0, "a")], &[joined, after, apart]);
    assert_eq!(ends(&chain), [at(9, "f"), at(4, "e")]);
    let end = at(9, "f");
    assert_eq!(chain.standing(&at(5, "d"), &end), Standing::Behind);
    assert_eq!(
        steps(&chain.route(Some(&at(5, "d")), &end).unwrap()),
        (None, vec![7, 9])
    );
    let branch = at(4, "e");
    assert_eq!(
        steps(&chain.route(None, &branch).unwrap()),
        (Some(0), vec![7, 4])
    );
}

#[test]
fn a_later_start_stands_in_for_parts_whose_bodies_went() {
    let mut old = part(at(0, "a"), at(3, "b"));
    old.body = None;
    let new = part(at(3, "b"), at(7, "c"));
    let chain = chain(&[start(3, "b")], &[old, new]);
    let end = at(7, "c");
    assert_eq!(ends(&chain), [at(7, "c")]);
    assert_eq!(steps(&chain.route(None, &end).unwrap()), (Some(3), vec![7]));
    assert_eq!(chain.standing(&at(0, "a"), &end), Standing::Behind);
    assert_eq!(
        steps(&chain.route(Some(&at(0, "a")), &end).unwrap()),
        (Some(3), vec![7])
    );
    assert_eq!(
        chain.route(None, &at(3, "b")).map(|route| steps(&route)),
        Some((Some(3), vec![]))
    );
}

#[test]
fn a_point_the_records_cannot_rebuild_has_no_route() {
    let mut old = part(at(0, "a"), at(3, "b"));
    old.body = None;
    let chain = chain(&[start(0, "a")], &[old, part(at(3, "b"), at(7, "c"))]);
    assert_eq!(chain.route(None, &at(7, "c")), None);
    assert_eq!(
        steps(&chain.route(Some(&at(3, "b")), &at(7, "c")).unwrap()),
        (None, vec![7])
    );
}

#[test]
fn records_that_arrive_in_any_order_agree() {
    let one = part(at(0, "a"), at(3, "b"));
    let two = part(at(3, "b"), at(7, "c"));
    let mut joined = part(at(0, "a"), at(7, "c"));
    joined.between = vec![at(3, "b")];
    let base = shared(&[start(0, "a")], &[one.clone(), two.clone()]);
    let mut ours = shared(&[start(0, "a")], &[joined]);
    put_campaign(&mut ours, SESSION, &campaign("Harrow Vale", 9)).unwrap();
    let mut theirs = base.clone();
    let mut bare = two;
    bare.body = None;
    put_part(&mut theirs, SESSION, &bare).unwrap();
    put_part(&mut theirs, SESSION, &part(at(7, "c"), at(8, "d"))).unwrap();
    put_campaign(&mut theirs, SESSION, &campaign("Vale of Harrow", 5)).unwrap();
    let merged = Campaigns.merge(&[base.clone()], &ours, &theirs).unwrap();
    assert_eq!(merged, Campaigns.merge(&[base], &theirs, &ours).unwrap());
    assert_eq!(campaigns(&merged).unwrap()[0].1.name, "Harrow Vale");
    let chain = Chain::of(&merged, SESSION).unwrap();
    assert_eq!(
        steps(&chain.route(None, &at(8, "d")).unwrap()),
        (Some(0), vec![7, 8])
    );
    assert_eq!(chain.points().first(), Some(&&at(8, "d")));
}

#[test]
fn an_open_campaign_names_its_device_until_it_closes() {
    let mut records = shared(&[start(0, "a")], &[]);
    let open = Open {
        name: "Desk".into(),
        at: at(0, "a"),
        since_ms: 4,
    };
    let device = digest("desk");
    put_open(&mut records, SESSION, &device, Some(&open)).unwrap();
    validate(&records).unwrap();
    assert_eq!(
        open_on(&records, SESSION).unwrap(),
        [(device.clone(), open)]
    );
    put_open(&mut records, SESSION, &device, None).unwrap();
    assert!(open_on(&records, SESSION).unwrap().is_empty());
}

#[test]
fn records_that_do_not_hold_together_are_refused() {
    let good = shared(&[start(0, "a")], &[part(at(0, "a"), at(3, "b"))]);
    let mut back = part(at(5, "a"), at(3, "b"));
    let mut crowded = part(at(0, "a"), at(3, "b"));
    crowded.between = vec![at(3, "c")];
    let mut unnamed = start(0, "a");
    unnamed.body.reference = json!(null);
    let refused = |change: &dyn Fn(&mut Records)| {
        let mut records = good.clone();
        change(&mut records);
        validate(&records).unwrap_err()
    };
    let put = |records: &mut Records, part: &Part| put_part(records, SESSION, part).unwrap();
    assert!(refused(&|records| put(records, &back)).contains("move forward"));
    assert!(refused(&|records| put(records, &crowded)).contains("move forward"));
    assert!(refused(&|records| put_start(records, SESSION, &unnamed).unwrap()).contains("body"));
    assert!(
        refused(&|records| {
            records.0.remove(&format!("campaign/{SESSION}"));
        })
        .contains("not listed")
    );
    assert!(
        refused(&|records| {
            records.0.insert("map/1".into(), json!({}));
        })
        .contains("names no campaign")
    );
    assert!(
        refused(&|records| {
            let moved = records
                .0
                .remove(&format!("part/{SESSION}/{}", digest("b")))
                .unwrap();
            records
                .0
                .insert(format!("part/{SESSION}/{}", digest("c")), moved);
        })
        .contains("does not match")
    );
    back.after = at(0, "short");
    back.after.digest.pop();
    assert!(refused(&|records| put(records, &back)).contains("malformed"));
}

#[test]
fn the_records_survive_a_graph() {
    let records = shared(&[start(0, "a")], &[part(at(0, "a"), at(3, "b"))]);
    let mut graph = mere_test_surface::Surface::default();
    VOCABULARY.write(&mut graph, &records).unwrap();
    assert_eq!(read(&graph).unwrap(), records);
}

#[test]
fn a_save_is_judged_by_what_it_changes() {
    let (one, two) = (part(at(1, "a"), at(2, "b")), part(at(2, "b"), at(3, "c")));
    let mut held = shared(&[start(1, "a")], &[one, two]);
    let mut other = Records::default();
    let session = SESSION.replace('0', "9");
    put_campaign(&mut other, &session, &campaign("Hill", 1)).unwrap();
    put_start(&mut other, &session, &start(1, "a")).unwrap();
    put_campaign(&mut other, SESSION, &campaign("Dale", 2)).unwrap();
    other.0.insert("map/1".into(), json!(1));
    let moved = held.of(START).next().unwrap().1.clone();
    other
        .0
        .insert(format!("{START}/{SESSION}/{}", digest("z")), moved);
    let mut hill = other.clone();
    hill.0.retain(|key, _| key.contains(&session));
    let pool = [held.clone(), other, hill];
    let accepted = judged_over(&VOCABULARY, &Campaigns, &held, &pool, 1_000);
    assert!(accepted > 100 && accepted < 900, "{accepted}");
    held.0.retain(|key, _| !key.starts_with(CAMPAIGN));
    assert!(validate(&held).is_err());
}
