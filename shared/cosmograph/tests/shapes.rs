use cosmograph::{
    Execution, Founding, Session, Simulation,
    geometry::{Body, Sketch},
    history::SAVE_VERSION,
    rules::*,
    schema::*,
    simulation::{Genesis, Outcome},
};
use std::collections::{BTreeMap, BTreeSet};

const PRE_CAUSATION: &str = include_str!("data/pre-causation-world.json");

#[test]
fn a_world_saved_before_the_rename_still_loads() {
    for mode in [Execution::Individuals, Execution::Grouped] {
        let session = Session::load_json(PRE_CAUSATION.as_bytes(), mode).unwrap();
        let rules = &session.sim.genesis().rules;
        let causation = |id: &str| rules.processes[id].causation;
        assert_eq!(causation("sim:remember"), Causation::Choice);
        assert_eq!(causation("ecology:death-0"), Causation::Transition);
        let saved = session.save();
        assert_eq!(saved.version, SAVE_VERSION);
        let json = serde_json::to_string(&saved).unwrap();
        assert!(json.contains(r#""shape":"Transition""#));
        assert!(!json.contains("causation"));
    }
}

fn every_function() -> BTreeMap<Key, Function> {
    let mut all = BTreeMap::new();
    for mask in 1u32..256 {
        let shapes: BTreeSet<Key> = (0..8)
            .filter(|i| mask >> i & 1 == 1)
            .map(|i| SHAPES[i].to_string())
            .collect();
        for (seeding, name) in [(Seeding::Grown, "grown"), (Seeding::Acquired, "acquired")] {
            let f = Function {
                shapes: shapes.clone(),
                seeding,
            };
            all.insert(format!("function:{mask}-{name}"), f);
        }
    }
    all
}

fn adopted() -> Genesis {
    let mut g = Founding {
        seed: 338,
        sites: 1,
        population: 1,
        lineages: 1,
        cohort_size: 1,
        ..Default::default()
    }
    .generate()
    .unwrap();
    g.rules.shapes = default_shapes();
    g.rules.functions = default_functions();
    g
}

fn part(shape: &str, functions: &[&str]) -> Sketch {
    Sketch {
        shape: shape.into(),
        part: Part {
            functions: functions.iter().map(|f| f.to_string()).collect(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn put(e: &mut Entity, id: u32, s: Sketch) {
    let mut all: BTreeMap<u32, Sketch> = e
        .parts
        .iter()
        .map(|(k, p)| {
            let f = e.frame(*k);
            let sketch = Sketch {
                parent: f.parent.map(|p| p.0),
                half_extent: f.half_extent,
                offset: f.offset,
                situs: f.situs,
                shape: f.shape,
                severed: !e.lives(*k),
                part: (**p).clone(),
            };
            (k.0, sketch)
        })
        .collect();
    all.insert(id, s);
    e.embody(Body::sketch(all));
}

fn process(id: &str, requires: Vec<Query>, effects: Vec<Effect>) -> Process {
    Process {
        id: id.into(),
        causation: Causation::Choice,
        requires,
        commitments: vec![],
        effects,
        risk: None,
        target: None,
        period: None,
        priority: 0,
        need_account: None,
        need_below: 0,
        glyphs: BTreeSet::new(),
        invariants: BTreeSet::new(),
        note: false,
        port_feeding: None,
        goal_directives: Vec::new(), turn: None,
    }
}

fn expresses(function: &str) -> Query {
    Query::Expresses {
        function: function.into(),
    }
}

#[test]
fn the_defaults_are_the_eight_shapes_and_the_fifteen_functions() {
    let rules = adopted().rules;
    assert_eq!(rules.shapes.len(), 8);
    let names: BTreeSet<&str> = SHAPES
        .iter()
        .map(|s| s.strip_prefix("part-shape:").unwrap())
        .collect();
    let ruled = [
        "lump", "rod", "sheet", "point", "tube", "branch", "shell", "joint",
    ];
    assert_eq!(names, BTreeSet::from(ruled));
    let shapes = |f: &str| rules.functions[f].shapes.clone();
    let seeding = |f: &str| rules.functions[f].seeding;
    let fits = |names: &[&str]| -> BTreeSet<Key> {
        names.iter().map(|n| format!("part-shape:{n}")).collect()
    };
    for (function, names) in [
        ("contract", &["rod"][..]),
        ("intake", &["lump", "tube"]),
        ("sense", &["point"]),
        ("fix", &["sheet"]),
        ("secrete", &["sheet"]),
        ("support", &["rod", "shell", "joint", "branch"]),
        ("conduct", &["tube", "branch"]),
        ("gate", &["joint", "tube"]),
        ("store", &["lump"]),
        ("circulate", &["tube", "lump"]),
        ("respire", &["sheet", "branch"]),
        ("excrete", &["tube"]),
        ("reproduce", &["lump"]),
        ("grip", &["rod", "branch", "joint"]),
        ("adhesion", &["sheet", "point"]),
    ] {
        assert_eq!(
            shapes(&format!("function:{function}")),
            fits(names),
            "{function}"
        );
    }
    assert_eq!(rules.functions.len(), 15);
    let acquired: Vec<&Key> = rules
        .functions
        .iter()
        .filter(|(f, _)| seeding(f) == Seeding::Acquired)
        .map(|(f, _)| f)
        .collect();
    assert_eq!(acquired, vec!["function:secrete"]);
    let names = |set: BTreeSet<Key>| -> Vec<String> { set.into_iter().collect() };
    assert_eq!(
        names(rules.grown("part-shape:sheet")),
        ["function:adhesion", "function:fix", "function:respire"]
    );
    assert!(rules.fits("part-shape:sheet", "function:secrete"));
    assert!(!rules.fits("part-shape:rod", "function:secrete"));
    assert_eq!(rules.grown("part-shape:tube").len(), 5);
    let generated = Founding::default().generate().unwrap();
    let json = serde_json::to_string(&generated.rules).unwrap();
    assert!(!json.contains(r#""shapes""#) && !json.contains(r#""functions""#));
    let unshaped = serde_json::to_string(&generated.population.groups[&6].entity.parts).unwrap();
    assert!(!unshaped.contains("shape") && !unshaped.contains("functions"));
}

#[test]
fn every_one_of_the_510_functions_is_admitted() {
    let mut g = adopted();
    let all = every_function();
    assert_eq!(all.len(), 510);
    let distinct: BTreeSet<(Vec<&Key>, Seeding)> = all
        .values()
        .map(|f| (f.shapes.iter().collect(), f.seeding))
        .collect();
    assert_eq!(distinct.len(), 510);
    g.rules.functions = all.clone();
    for f in all.keys() {
        let p = process(&format!("test:{f}"), vec![expresses(f)], vec![]);
        g.rules.processes.insert(p.id.clone(), p);
    }
    let body = g.population.lift(1).unwrap();
    let sketched = SHAPES.iter().enumerate().map(|(i, shape)| {
        let admitted = all.iter().filter(|(_, f)| f.shapes.contains(*shape));
        let admitted: Vec<&str> = admitted.map(|(k, _)| k.as_str()).collect();
        assert_eq!(admitted.len(), 256);
        (i as u32, part(shape, &admitted))
    });
    body.embody(Body::sketch(sketched));
    g.validate().unwrap();
    let mut sim = Simulation::new(g, Execution::Individuals).unwrap();
    for (mask, name) in (1u32..256).flat_map(|m| [(m, "grown"), (m, "acquired")]) {
        let f = format!("function:{mask}-{name}");
        let r = sim.execute(1, None, &format!("test:{f}"), None);
        assert_eq!(r.outcome, Outcome::Accepted, "{f}");
        let lowest = mask.trailing_zeros();
        let fact = format!("{:?} = part {lowest} at revision 1", expresses(&f));
        assert_eq!(r.facts_read, vec![fact], "{f}");
    }
}

#[test]
fn a_catalogue_and_its_parts_round_trip_through_bytes() {
    let mut g = adopted();
    g.rules.functions.extend(every_function());
    let body = g.population.lift(1).unwrap();
    put(
        body,
        1,
        part("part-shape:sheet", &["function:fix", "function:4-acquired"]),
    );
    put(
        body,
        2,
        part("part-shape:rod", &["function:contract", "function:3-grown"]),
    );
    g.validate().unwrap();
    let bytes = serde_json::to_vec(&g).unwrap();
    let back: Genesis = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(back, g);
    assert_eq!(serde_json::to_vec(&back).unwrap(), bytes);
    assert_eq!(back.rules.revision(), g.rules.revision());
}

#[test]
fn a_function_is_its_set_of_shapes_and_its_seeding() {
    let read = |json: &str| -> Function { serde_json::from_str(json).unwrap() };
    let revision = |f: Function| {
        let mut rules = adopted().rules;
        rules.functions.insert("function:x".into(), f);
        rules.revision()
    };
    let a = read(r#"{"shapes":["part-shape:sheet","part-shape:lump"],"seeding":"Grown"}"#);
    let b = read(
        r#"{"shapes":["part-shape:lump","part-shape:sheet","part-shape:lump"],"seeding":"Grown"}"#,
    );
    let c = read(r#"{"shapes":["part-shape:lump","part-shape:sheet"],"seeding":"Acquired"}"#);
    assert_eq!(a, b);
    assert_eq!(revision(a.clone()), revision(b));
    assert_ne!(revision(a), revision(c));
    let json = r#"{"parent":null,"traits":[],"severed":false,"shape":"part-shape:sheet",
        "functions":["function:secrete","function:fix","function:secrete"]}"#;
    let p: Part = serde_json::from_str(json).unwrap();
    assert_eq!(
        p,
        part("part-shape:sheet", &["function:fix", "function:secrete"]).part
    );
}

#[test]
fn bad_shapes_functions_and_bindings_are_refused() {
    let usable = |p: &mut Process| p.requires.push(expresses("function:fix"));
    type Change = Box<dyn Fn(&mut Genesis)>;
    let cases: Vec<(&str, Change)> = vec![
        (
            "fits no shape",
            Box::new(|g: &mut Genesis| {
                let f = Function {
                    shapes: BTreeSet::new(),
                    seeding: Seeding::Grown,
                };
                g.rules.functions.insert("function:none".into(), f);
            }),
        ),
        (
            "names an unknown shape",
            Box::new(|g: &mut Genesis| {
                let shapes = BTreeSet::from(["part-shape:wing".into()]);
                let f = Function {
                    shapes,
                    seeding: Seeding::Grown,
                };
                g.rules.functions.insert("function:fly".into(), f);
            }),
        ),
        (
            "invalid namespaced key",
            Box::new(|g: &mut Genesis| {
                g.rules.shapes.insert("lump".into());
            }),
        ),
        (
            "invalid namespaced key",
            Box::new(|g: &mut Genesis| {
                let f = g.rules.functions["function:fix"].clone();
                g.rules.functions.insert("fix".into(), f);
            }),
        ),
        (
            "unknown part shape",
            Box::new(|g: &mut Genesis| {
                put(
                    g.population.lift(1).unwrap(),
                    1,
                    part("part-shape:wing", &[]),
                );
            }),
        ),
        (
            "unknown function",
            Box::new(|g: &mut Genesis| {
                let p = part("part-shape:rod", &["function:fly"]);
                put(g.population.lift(1).unwrap(), 1, p);
            }),
        ),
        (
            "unknown function",
            Box::new(|g: &mut Genesis| {
                let p = process("test:fly", vec![expresses("function:fly")], vec![]);
                g.rules.processes.insert(p.id.clone(), p);
            }),
        ),
        (
            "binds more than one part",
            Box::new(|g: &mut Genesis| {
                let two = vec![expresses("function:fix"), expresses("function:intake")];
                let p = process("test:two", two, vec![]);
                g.rules.processes.insert(p.id.clone(), p);
            }),
        ),
        (
            "uses a part it does not bind",
            Box::new(|g: &mut Genesis| {
                let read = Query::Trait {
                    who: Binding::Part,
                    key: "ability:cycle-0".into(),
                };
                let p = process("test:unbound", vec![read], vec![]);
                g.rules.processes.insert(p.id.clone(), p);
            }),
        ),
        (
            "keeps only matter",
            Box::new(move |g: &mut Genesis| {
                let read = Query::Account {
                    who: Binding::Part,
                    key: "sim:energy".into(),
                    at_least: 1,
                };
                let mut p = process("test:ledger", vec![read], vec![]);
                usable(&mut p);
                g.rules.processes.insert(p.id.clone(), p);
            }),
        ),
        (
            "written through its body",
            Box::new(move |g: &mut Genesis| {
                let into = Effect::Transfer {
                    from: Binding::Actor,
                    to: Binding::Part,
                    account: "world:soil".into(),
                    amount: 1.into(),
                };
                let mut p = process("test:into", vec![], vec![into]);
                usable(&mut p);
                g.rules.processes.insert(p.id.clone(), p);
            }),
        ),
        (
            "a need reads only its member",
            Box::new(|g: &mut Genesis| {
                let read = Query::Trait {
                    who: Binding::Part,
                    key: "ability:cycle-0".into(),
                };
                with_mind(g, read);
            }),
        ),
    ];
    for (why, change) in cases {
        let mut g = adopted();
        change(&mut g);
        let refusal = g.validate().unwrap_err();
        assert!(refusal.contains(why), "{why}: {refusal}");
    }
    let mut g = adopted();
    with_mind(&mut g, expresses("function:sense"));
    g.validate().unwrap();
}

fn with_mind(g: &mut Genesis, query: Query) {
    g.rules
        .accounts
        .insert("test:strain".into(), AccountKind::Strain);
    g.rules.mind = Some(Mind {
        strain: "test:strain".into(),
        needs: vec![Need {
            traits: BTreeSet::new(),
            query,
            weight: 1,
        }],
        bearing: 10,
        bearing_traits: BTreeMap::new(),
        rise: 0,
        rise_traits: BTreeMap::new(),
        stake: 0,
        rate: None,
    });
}

#[test]
fn any_part_may_express_any_function() {
    for p in [
        part("part-shape:rod", &["function:fix"]),
        part("", &["function:contract"]),
    ] {
        let mut g = adopted();
        put(g.population.lift(1).unwrap(), 1, p);
        g.validate().unwrap();
    }
}
