use cosmograph::{
    Founding, bodied,
    bodied::Bodies,
    development::{Soma, develop, soma},
    rules::{Development, Kingdoms, Policy, Recipe, Rules},
};

const PINNED: &str = "a22558b3e3b8ecf898987b9ddd78ffc828db809f159ef163d3bb27c31655b30a";

fn authored(recipe: Recipe) -> Development {
    Development {
        lexicon: recipe.kinds(),
        recipe,
        policy: Policy::default(),
        domain: 0,
        clutch: 1,
        anamorphic: false,
        tracts: vec![],
        systems: Default::default(),
        comfort: 0,
        grammar: None,
    }
}

fn bodies(out: &mut Vec<(String, String)>, label: &str, rules: &Rules, d: &Development) {
    let counts = Soma {
        segments: d.recipe.tagmata.iter().map(|t| t.segments).collect(),
        absent: vec![],
        seed: 0,
    };
    let mut somas = vec![("recipe".to_string(), counts)];
    for seed in 1..=3 {
        somas.push((format!("soma {seed}"), soma(rules, &d.recipe, seed)));
    }
    for (how, s) in somas {
        let body = develop(rules, d, &s).unwrap_or_else(|why| panic!("{label} {how}: {why}"));
        out.push((format!("{label} {how}"), cosmograph::digest(&(&body.doc, &body.parts))));
    }
}

fn digests(weighted: bool) -> Vec<(String, String)> {
    let kingdoms = || weighted.then(Kingdoms::default);
    let mut all = vec![];
    let presets = Bodies {
        roster: true,
        ..Bodies::default()
    };
    let mut rules = Founding {
        seed: 3,
        lineages: 4,
        bodies: Some(presets),
        ..Founding::default()
    }
    .generate()
    .unwrap()
    .rules;
    rules.kingdoms = kingdoms();
    for (k, t) in bodied::default_kinds() {
        rules.kinds.entry(k).or_insert(t);
    }
    for (name, _, recipe) in bodied::roster() {
        bodies(&mut all, &format!("authored {name}"), &rules, &authored(recipe));
    }
    for seed in 1..=5 {
        let g = Founding {
            seed,
            lineages: 4,
            bodies: Some(Bodies::default()),
            ..Founding::default()
        }
        .generate()
        .unwrap();
        let mut world = g.rules.clone();
        world.kingdoms = kingdoms();
        for (key, l) in &g.lineages {
            if let Some(d) = &l.development {
                bodies(&mut all, &format!("world {seed} {key}"), &world, d);
            }
        }
    }
    assert!(all.len() >= 8 * 4 + 5 * 4, "{} bodies", all.len());
    all
}

#[test]
fn developed_bodies_are_pinned() {
    for weighted in [false, true] {
        pinned(&digests(weighted));
    }
}

fn pinned(all: &[(String, String)]) {
    let overall = cosmograph::digest(&all.iter().map(|b| &b.1).collect::<Vec<_>>());
    if overall != PINNED {
        for (label, digest) in all {
            eprintln!("{label}: {digest}");
        }
        eprintln!("overall: {overall}");
    }
    assert_eq!(overall, PINNED, "a developed body changed");
}
