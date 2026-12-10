//! World effects: areas measured in the edition's feet, strikes read
//! through each edition's section statistics, and an action's emission.

use super::tests_catalog::{aim, clock, draw, materials};
use super::*;
use cosmograph::hunks::{Section, SectionKey};

fn ctx<'a>(
    edition: Edition,
    cps: u32,
    materials: &'a BTreeMap<String, (String, u8)>,
) -> Instancing<'a> {
    Instancing {
        edition,
        lattice: Lattice {
            origin: [0, 0, 0],
            cells_per_square: cps,
        },
        clock: clock(),
        materials,
        units_per_cell: 1_000,
    }
}

fn effect(template: Template, at: At) -> Effect {
    Effect {
        option: None,
        at,
        count: 1,
        template,
    }
}

fn shapes_of(e: &Effect, aim: &Aim, ctx: &Instancing) -> Vec<Shape> {
    instantiate::effect(e, 0, aim, ctx)
        .expect("instantiates")
        .into_iter()
        .map(|(w, _)| match w {
            WorldEffect::Emit { shape, .. } => shape,
            other => panic!("not an emitter: {other:?}"),
        })
        .collect()
}

#[test]
fn areas_measure_in_the_editions_feet() {
    let none = BTreeMap::new();
    for seed in 0..6 {
        let cps = 4 * (1 + u32::try_from(draw(seed, 1, 4)).expect("small"));
        let feet = 5 * (1 + u32::try_from(draw(seed, 2, 8)).expect("small"));
        let a = aim(seed);
        for edition in [Edition::Srd5e, Edition::Pf2e] {
            let c = ctx(edition, cps, &none);
            let cells = i64::from(feet) * i64::from(cps) / 5;
            // A sphere stands on the aim's grid corner, its radius in cells.
            let s = shapes_of(
                &effect(
                    Template::Ignite {
                        area: Area::Sphere { radius: feet },
                    },
                    At::Point,
                ),
                &a,
                &c,
            );
            let [[x0, _], [z0, _]] = c.lattice.columns(a.to.square);
            assert_eq!(
                s,
                vec![Shape::Sphere {
                    centre: [x0, 40, z0],
                    radius: cells as u64
                }]
            );
            // A cube from the caster lies off its square, toward the aim.
            let s = shapes_of(
                &effect(
                    Template::Ignite {
                        area: Area::Cube { side: feet },
                    },
                    At::Caster,
                ),
                &a,
                &c,
            );
            let Shape::Box { min, max } = s[0] else {
                panic!("a box")
            };
            assert_eq!(
                [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
                [cells; 3]
            );
            let [[cx0, cx1], [cz0, cz1]] = c.lattice.columns(a.from.square);
            let inside_x = min[0] < cx1 && max[0] > cx0;
            let inside_z = min[2] < cz1 && max[2] > cz0;
            assert!(
                !(inside_x && inside_z),
                "the cube holds the caster's square"
            );
            // Panels lay end to end: ten 10-foot panels are a 100-foot wall.
            let s = shapes_of(
                &effect(
                    Template::Emit {
                        area: Area::Panels {
                            count: 10,
                            side: 10,
                            thickness_in: 6,
                        },
                        channel: "x".into(),
                        rate: 1,
                        lasts_s: None,
                    },
                    At::Point,
                ),
                &Aim {
                    points: Vec::new(),
                    ..a.clone()
                },
                &c,
            );
            let Shape::Wall { points, height, .. } = &s[0] else {
                panic!("a wall")
            };
            let (dx, dz) = (
                (points[1][0] - points[0][0]) as f64,
                (points[1][2] - points[0][2]) as f64,
            );
            let want = f64::from(100 * cps / 5);
            assert!(
                ((dx * dx + dz * dz).sqrt() - want).abs() <= want / 100.0 + 1.0,
                "{dx} {dz} against {want}"
            );
            assert_eq!(*height, u64::from(2 * cps));
        }
    }
}

#[test]
fn cones_stand_as_tall_as_the_editions_spread() {
    let none = BTreeMap::new();
    for seed in 0..6 {
        let cps = 4 * (1 + u32::try_from(draw(seed, 1, 4)).expect("small"));
        let a = aim(seed);
        // A cone's squares, each a box from the caster's floor as tall as the
        // edition's spread makes it: half its length in 5e, its length in PF2e.
        for (edition, tall) in [(Edition::Srd5e, 15), (Edition::Pf2e, 30)] {
            let c = ctx(edition, cps, &none);
            let s = shapes_of(
                &effect(
                    Template::Ignite {
                        area: Area::Cone { length: 30 },
                    },
                    At::Caster,
                ),
                &a,
                &c,
            );
            assert!(!s.is_empty());
            for shape in s {
                let Shape::Box { min, max } = shape else {
                    panic!("a box")
                };
                assert_eq!(
                    (min[1], max[1] - min[1]),
                    (40, i64::from(tall) * i64::from(cps) / 5)
                );
            }
        }
    }
}

fn section(n: usize, material: u8) -> Section {
    Section {
        key: SectionKey::Ground {
            square: [0, 0],
            level: 0,
        },
        cells: (0..n).map(|i| ([i as i64, 0, 0], material)).collect(),
    }
}

#[test]
fn a_strike_reads_through_each_editions_statistics() {
    let five = WorldRecords::bundled("5e-srd").expect("5e").sections;
    let pf2 = WorldRecords::bundled(crate::pf2e::records::PACK)
        .expect("pf2e")
        .sections;
    let scale = Scale {
        cells_per_square: 8,
        feet_per_square: 5,
    };
    let key = |m: u8| {
        if m == 1 {
            "world:rock".to_owned()
        } else {
            "world:force".to_owned()
        }
    };
    let all = |_: &Section| true;
    for seed in 0..8 {
        // Thin under 1 inch (8 cells), whole under 12 (102), else structure.
        let thin = 1 + usize::try_from(draw(seed, 1, 8)).expect("small");
        let whole = 9 + usize::try_from(draw(seed, 2, 90)).expect("small");
        let structure = 103 + usize::try_from(draw(seed, 3, 400)).expect("small");
        let damage = 1 + draw(seed, 4, 40);
        let s = [section(thin, 1), section(whole, 1), section(structure, 1)];
        // 5e: stone's hit points by fragility and size, damage whole.
        let hits = read_strike(&five, &s, damage, "fire", scale, key, all);
        assert_eq!(
            hits.iter()
                .map(|h| (h.hit_points, h.damage))
                .collect::<Vec<_>>(),
            vec![(4, damage), (18, damage), (27, damage)]
        );
        assert!(read_strike(&five, &s, damage, "psychic", scale, key, all).is_empty());
        // PF2e: hardness 4, 7, 14 comes off each hit; a hit under it is none.
        let hits = read_strike(&pf2, &s, damage, "fire", scale, key, all);
        let want: Vec<(u64, u64)> = [(16, 4), (28, 7), (56, 14)]
            .into_iter()
            .filter(|(_, h)| damage > *h)
            .map(|(hp, h)| (hp, damage - h))
            .collect();
        assert_eq!(
            hits.iter()
                .map(|h| (h.hit_points, h.damage))
                .collect::<Vec<_>>(),
            want
        );
        assert!(read_strike(&pf2, &s, damage, "mental", scale, key, all).is_empty());
        // Force takes nothing; a section out of line of effect takes nothing.
        assert!(
            read_strike(
                &five,
                &[section(whole, 2)],
                damage,
                "force",
                scale,
                key,
                all
            )
            .is_empty()
        );
        assert!(read_strike(&five, &s, damage, "fire", scale, key, |_| false).is_empty());
    }
    // A key's last segment reads as its substance; an unknown one as stone.
    assert_eq!(five.substance("world:ice").substance, "glass");
    assert_eq!(five.substance("world:basalt").substance, "stone");
}

#[test]
fn an_action_naming_a_world_record_emits_on_a_hit() {
    use isocosm_core::{Rng, TokenId};
    for (ac, gate, emits) in [
        (1, None, true),
        (60, None, false),
        (1, Some("a_zero"), false),
    ] {
        let mut sys = crate::srd_5e();
        let attack = sys
            .actions
            .iter_mut()
            .find(|a| a.key == "attack")
            .expect("attack");
        let spec = attack.target.as_mut().expect("targeted");
        spec.world_on_hit = Some("spells/fire-bolt".into());
        spec.world_func = gate.map(str::to_owned);
        let mut actor = sys.default_sheet();
        actor.set_text("name", "Caster");
        actor.set_int("str", 16);
        let mut target = sys.default_sheet();
        target.set_int("ac", ac);
        target.set_int("hp_current", 50);
        target.set_int("hp_max", 50);
        let r = sys
            .resolve_action(
                "attack",
                TokenId(1),
                &actor,
                (0, 0),
                TokenId(2),
                &target,
                (1, 0),
                &mut Rng::new(3),
            )
            .expect("resolves");
        assert_eq!(r.hit, ac == 1);
        let dealt = r.damage.as_ref().map_or(0, |d| d.total);
        let want: Vec<Emission> = emits
            .then(|| Emission {
                record: "spells/fire-bolt".into(),
                damage: u64::try_from(dealt).expect("dealt"),
            })
            .into_iter()
            .collect();
        assert_eq!(r.world, want);
        // The record the hit names instantiates on a board.
        if let Some(e) = r.world.first() {
            let world = WorldRecords::bundled("5e-srd").expect("5e");
            let m = materials(&world);
            let out = world
                .emit(e, &aim(1), &ctx(Edition::Srd5e, 8, &m))
                .expect("emits");
            assert!(matches!(out[0], WorldEffect::Strike { damage, .. } if damage == e.damage));
            assert!(matches!(&out[1], WorldEffect::Emit { channel, .. } if channel == FIRE));
        }
    }
}
