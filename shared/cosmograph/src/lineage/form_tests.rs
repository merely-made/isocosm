// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The form genome over a drawn world, each claim beside a control: what a
//! world admits, what a member expresses, what a part reads, and the one
//! command that changes a lineage's form.

use super::form::*;
use crate::{Command, Execution, Session, schema::*};
use isometer_core::{Role, form::FORM_GRAMMAR_V2};

const SCHEMA: &str = "form:test";

/// A small ecology, three lineages over four sites.
fn founding() -> crate::simulation::Genesis {
    crate::Founding {
        seed: 3,
        sites: 4,
        population: 48,
        cohort_size: 4,
        lineages: 3,
        ecology: true,
        ..Default::default()
    }
    .generate()
    .unwrap()
}

fn gene(key: &str, linkage: &str, scope: Scope, kind: GeneKind) -> GeneDef {
    GeneDef {
        key: key.into(),
        linkage: linkage.into(),
        stream: Stream::Form,
        scope,
        kind,
        sigma: 50,
    }
}

/// Seven genes over five linkage groups: a body girth, a limb's own girth
/// and taper, a lump's lobes, a tagma's bend, a shell's opening, and a hue
/// on the color stream.
fn schema() -> FormSchema {
    let scalar = |min, max| GeneKind::Scalar { min, max };
    let mut hue = gene("color:hue", "g:color", Scope::Body, GeneKind::Turn);
    hue.stream = Stream::Color;
    FormSchema {
        genes: vec![
            gene("form:girth", "g:bulk", Scope::Body, scalar(1024, 4096)),
            gene(
                "form:girth",
                "g:limb",
                Scope::Role(Role::Limb),
                scalar(1024, 4096),
            ),
            gene(
                "form:taper",
                "g:limb",
                Scope::Role(Role::Limb),
                scalar(-3584, 3584),
            ),
            gene(
                "form:lobes",
                "g:bulk",
                Scope::Shape("part-shape:lump".into()),
                GeneKind::Count { min: 0, max: 6 },
            ),
            gene("form:bend", "g:tagma", Scope::Tagma(1), scalar(-4096, 4096)),
            gene(
                "form:open",
                "g:shell",
                Scope::Shape("shell".into()),
                GeneKind::Flag,
            ),
            hue,
        ],
    }
}

fn world(shapes: u32) -> WorldTraits {
    let mut g = founding();
    g.world.forms.schemas.insert(SCHEMA.into(), schema());
    g.world.forms.shapes = shapes;
    g.world
}

/// A sound genome: three levels on the limb group, two on the bulk.
fn genome() -> FormGenome {
    let mut g = schema().template(SCHEMA, [11, 12, 13, 14]);
    g.genes = vec![3000, 2500, 400, 3, 100, 1, 1000];
    g.levels = [("g:limb".to_string(), 3), ("g:bulk".to_string(), 2)].into();
    g.steps = vec![200, 150, 300, 1, 0, 0, 0];
    g
}

#[test]
fn a_world_admits_a_genome_inside_its_schema_ranges_and_budget_and_refuses_each_breach() {
    let w = world(8);
    let good = genome();
    good.check(&w).unwrap();
    assert_eq!(schema().template(SCHEMA, [0; 4]).grammar, FORM_GRAMMAR_V2);
    schema().template(SCHEMA, [0; 4]).check(&w).unwrap();
    let breach = |change: &dyn Fn(&mut FormGenome)| {
        let mut g = genome();
        change(&mut g);
        g.check(&w).unwrap_err()
    };
    breach(&|g| g.schema = "form:absent".into());
    breach(&|g| g.fingerprint ^= 1);
    breach(&|g| g.grammar += 1);
    breach(&|g| g.genes.truncate(6));
    breach(&|g| g.steps.truncate(6));
    // A template outside its range, and one whose outermost member is.
    breach(&|g| g.genes[0] = 5000);
    breach(&|g| g.genes[1] = 4000);
    breach(&|g| g.genes[3] = 6);
    breach(&|g| g.genes[6] = 4096);
    breach(&|g| g.steps[0] = -1);
    // A flag takes no step, a group is one the schema names, and has a level.
    breach(&|g| g.steps[5] = 1);
    breach(&|g| g.levels.extend([("g:absent".to_string(), 2)]));
    breach(&|g| g.levels.extend([("g:limb".to_string(), 0)]));
    // The budget: a limb reads the bulk and limb groups, 2 × 3 shapes.
    assert_eq!(good.shapes(&schema()), 6);
    good.check(&world(6)).unwrap();
    assert_eq!(
        good.check(&world(5)).unwrap_err(),
        "a form genome past the world's budget of shapes"
    );
    // A world with no budget set locks every group.
    genome().check(&world(0)).unwrap_err();
    schema().template(SCHEMA, [0; 4]).check(&world(0)).unwrap();
    // The color stream's levels spend nothing.
    let mut hued = genome();
    hued.levels.insert("g:color".into(), 200);
    assert_eq!(hued.shapes(&schema()), 6);
}

#[test]
fn a_member_expresses_the_template_moved_by_its_groups_level() {
    let (s, g) = (schema(), genome());
    // Never drawn, or a locked group: the template.
    assert_eq!(g.value(&s, 1, None), 2500);
    assert_eq!((0..50).map(|d| g.value(&s, 4, Some(d))).max(), Some(100));
    // Three levels of half step 150 about 2500: 2200, 2500, 2800, and
    // each reached; the taper in the same group moves by the same level.
    let mut seen = std::collections::BTreeSet::new();
    for drawn in 0..200 {
        let (girth, taper) = (g.value(&s, 1, Some(drawn)), g.value(&s, 2, Some(drawn)));
        let level = (girth - 2200) / 300;
        assert_eq!(girth, 2200 + 300 * level, "drawn {drawn}");
        assert_eq!(
            taper,
            -200 + 600 * level,
            "drawn {drawn}: one level a group"
        );
        seen.insert(level);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![0, 1, 2]);
    // Two levels put no member on the template.
    let bulk: std::collections::BTreeSet<i32> = (0..50).map(|d| g.value(&s, 0, Some(d))).collect();
    assert_eq!(bulk.into_iter().collect::<Vec<_>>(), vec![2800, 3200]);
    // A turn wraps.
    let mut turned = genome();
    turned.levels.insert("g:color".into(), 2);
    turned.genes[6] = 10;
    turned.steps[6] = 30;
    let hues: std::collections::BTreeSet<i32> =
        (0..50).map(|d| turned.value(&s, 6, Some(d))).collect();
    assert_eq!(hues.into_iter().collect::<Vec<_>>(), vec![40, 4076]);
}

#[test]
fn a_part_reads_the_form_genes_in_its_scope_widest_first() {
    let (s, g) = (schema(), genome());
    let keys =
        |role, tagma, shape: &str| -> Vec<(String, i32)> { g.scoped(&s, role, tagma, shape, None) };
    // A limb: the body's girth, then its own, which `express` reads last.
    assert_eq!(
        keys(Role::Limb, None, "part-shape:rod"),
        vec![
            ("form:girth".to_string(), 3000),
            ("form:girth".to_string(), 2500),
            ("form:taper".to_string(), 400),
        ]
    );
    // A lump in tagma 1: body, tagma, then shape; no limb gene, no hue.
    assert_eq!(
        keys(Role::Mass, Some(1), "lump"),
        vec![
            ("form:girth".to_string(), 3000),
            ("form:bend".to_string(), 100),
            ("form:lobes".to_string(), 3),
        ]
    );
    // Control: another tagma and an unnamed shape read the body's alone.
    assert_eq!(
        keys(Role::Plate, Some(2), ""),
        vec![("form:girth".to_string(), 3000)]
    );
    assert!(keys(Role::Mass, None, "part-shape:shell").contains(&("form:open".to_string(), 1)));
    // A member's draw moves what it reads.
    let moved = (0..50)
        .any(|d| g.scoped(&s, Role::Limb, None, "rod", Some(d)) != keys(Role::Limb, None, "rod"));
    assert!(moved);
}

fn session() -> (Session, Key) {
    let mut genesis = founding();
    genesis.world.forms.schemas.insert(SCHEMA.into(), schema());
    genesis.world.forms.shapes = 8;
    let session = Session::new(genesis, Execution::Individuals).unwrap();
    let lineage = session
        .sim
        .state()
        .population
        .groups
        .values()
        .find(|c| c.entity.alive && c.entity.kingdom != "kingdom:world")
        .map(|c| c.entity.lineage.clone())
        .unwrap();
    (session, lineage)
}

#[test]
fn a_form_changes_only_by_its_logged_command_and_draws_its_members() {
    let (mut session, lineage) = session();
    let before = session.sim.state().clone();
    // Refused genomes leave the state as it was.
    let mut bad = genome();
    bad.genes[0] = 9000;
    for (line, g) in [(lineage.clone(), bad), ("lineage:absent".into(), genome())] {
        session
            .command(Command::Form {
                lineage: line,
                genome: g,
            })
            .unwrap_err();
    }
    assert!(session.sim.state() == &before);
    let outcome = session
        .command(Command::Form {
            lineage: lineage.clone(),
            genome: genome(),
        })
        .unwrap();
    assert_eq!(outcome, "formed");
    let state = session.sim.state();
    assert_eq!(state.lineages[&lineage].form, Some(genome()));
    let members: Vec<&Entity> = state
        .population
        .groups
        .values()
        .map(|c| c.entity.as_ref())
        .filter(|e| e.alive)
        .collect();
    assert!(members.iter().any(|e| e.lineage == lineage));
    for e in &members {
        // Its members are drawn; a line without a form or a policy is not.
        let line = &state.lineages[&e.lineage];
        if e.lineage == lineage {
            assert!(e.drawn.is_some());
        } else if line.policy.is_none() && line.form.is_none() {
            assert!(e.drawn.is_none());
        }
    }
    // The log replays to the same state.
    let replayed = Session::load(session.save(), Execution::Individuals).unwrap();
    assert!(replayed.sim.state() == session.sim.state());
}

#[test]
fn a_founding_whose_genome_breaks_its_schema_is_refused() {
    let found = |change: &dyn Fn(&mut FormGenome)| {
        let mut genesis = founding();
        genesis.world.forms.schemas.insert(SCHEMA.into(), schema());
        genesis.world.forms.shapes = 8;
        let mut g = genome();
        change(&mut g);
        let key = genesis.lineages.keys().next().unwrap().clone();
        genesis.lineages.get_mut(&key).unwrap().form = Some(g);
        Session::new(genesis, Execution::Individuals).map(|_| ())
    };
    found(&|_| {}).unwrap();
    found(&|g| g.genes[2] = 4000).unwrap_err();
    // A schema declaring one gene twice in a scope is refused too.
    let mut genesis = founding();
    let mut twice = schema();
    twice.genes.push(twice.genes[0].clone());
    genesis.world.forms.schemas.insert(SCHEMA.into(), twice);
    assert!(Session::new(genesis, Execution::Individuals).is_err());
}
