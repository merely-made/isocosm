// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Instantaneous spells at the native table. A candidate's edition history,
//! accepted native commands and sheet changes are separate assertions.

#![cfg(feature = "endpoint")]

use cosmograph::{
    Command, Execution, Session, hunks::SectionGrid, rules::AccountKind, schema::EditBy,
};
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, Seat};
use isocosm_core::Rng;
use isocosm_native::native::{SeatAction, SeatInput, submit_game_access};
use isocosm_native::ruleset::{
    self, Action, State,
    spells::{self, Grant, Spell, SpellTarget},
    token,
};
use isometer_space::{Edit, Op, Shape, hunks::MatterTo};
use std::collections::BTreeMap;

#[path = "support/table.rs"]
mod table;

#[derive(Clone)]
struct Game {
    session: Session,
    sections: BTreeMap<String, Vec<u8>>,
    dm: OrdinaryAccess,
    player: OrdinaryAccess,
    caster: u64,
    other: u64,
    site: u64,
    at: [i64; 3],
}

impl Game {
    fn new(scale: u32) -> Self {
        let t = table::configured_table(4, true, |g| {
            use cosmograph::schema::{
                Material,
                fields::{BURNING, Burn, Channel, Class, Grain, HEAT, Meaning},
            };
            g.rules.accounts.insert(
                "test:rock".into(),
                AccountKind::Matter {
                    lineage: "world:ground".into(),
                    reserve: false,
                    provision: false,
                },
            );
            for material in &mut g.world.materials {
                if material.key == "world:soil" || material.key == "world:rock" {
                    material.density = Some(1_000);
                    material.account = Some(
                        if material.key == "world:soil" {
                            "world:soil"
                        } else {
                            "test:rock"
                        }
                        .into(),
                    );
                }
            }
            for (key, condition) in [("fire", HEAT), ("field:burning", BURNING)] {
                g.rules.conditions.insert(condition.into());
                g.world.fields.channels.push(Channel {
                    key: key.into(),
                    grain: Grain::Cells,
                    class: Class::Stored,
                    meaning: Meaning::Condition {
                        condition: condition.into(),
                    },
                });
            }
            g.rules.accounts.insert(
                "test:wood".into(),
                AccountKind::Matter {
                    lineage: "world:ground".into(),
                    reserve: false,
                    provision: false,
                },
            );
            g.world.materials.push(Material {
                key: "world:wood".into(),
                lineage: "world:ground".into(),
                density: Some(1000),
                account: Some("test:wood".into()),
                flow: None,
                burn: Some(Burn {
                    ignition: 60,
                    rate: 20,
                    heat: 90,
                    ash: Some("world:rock".into()),
                    smoke: None,
                }),
            });
        });
        let mut session = t.world.read(Session::clone).unwrap();
        let [other, caster] = t.bodies;
        let dm = OrdinaryAccess {
            participant: t.dm,
            seat: Seat::Dm,
            subject: Some(EntityHandle(other)),
        };
        let player = OrdinaryAccess {
            participant: t.player,
            seat: Seat::Player,
            subject: Some(EntityHandle(caster)),
        };
        let seats = serde_json::to_vec(&SeatInput::new(0, SeatAction::Configure)).unwrap();
        let game = submit_game_access(&mut session, Vec::new(), &seats, dm)
            .unwrap()
            .1;
        let mut sections = BTreeMap::from([(isocosm_native::MODE.to_owned(), game)]);
        let payload =
            chirograph::wire::encode(&serde_json::json!({"cells_per_square":scale})).unwrap();
        ruleset::apply(
            &mut session,
            &mut sections,
            dm,
            &Action::Calibrate,
            &payload,
        )
        .unwrap();
        let pose = &session.sim.state().spatial_poses[&caster];
        let site = pose.site;
        let mut at = pose.pose.at;
        let grid = SectionGrid {
            origin: [0; 3],
            cells_per_square: 1,
        };
        while session
            .sim
            .sections_in(
                site,
                grid,
                &Shape::Box {
                    min: [at[0], at[1] - 1, at[2]],
                    max: [at[0] + 1, at[1], at[2] + 1],
                },
            )
            .unwrap()
            .is_empty()
        {
            at[1] -= 1;
        }
        let mut game = Self {
            session,
            sections,
            dm,
            player,
            caster,
            other,
            site,
            at,
        };
        game.gm(Action::Create(caster));
        game
    }

    fn act(&mut self, seat: OrdinaryAccess, action: Action) -> Result<(), String> {
        ruleset::apply(&mut self.session, &mut self.sections, seat, &action, &[])
    }
    fn gm(&mut self, action: Action) {
        self.act(self.dm, action).unwrap();
    }
    fn grant(&mut self, spell: Spell, attack: Option<i64>, dc: Option<i64>) {
        self.gm(Action::GrantSpell {
            actor: self.caster,
            spell,
            grant: Some(Grant {
                ability: "wis".into(),
                attack_override: attack,
                dc_override: dc,
            }),
        });
    }
    fn state(&self) -> State {
        State::read(&self.sections).unwrap().unwrap()
    }
    fn cast(&self, spell: Spell, target: SpellTarget, rank: u8) -> Action {
        Action::CastNative {
            actor: self.caster,
            spell,
            target,
            rank,
        }
    }
    fn refuse(&mut self, seat: OrdinaryAccess, action: Action, message: &str) {
        let before = (self.session.save(), self.sections.clone());
        let err = self.act(seat, action).unwrap_err();
        assert!(err.contains(message), "{err}");
        assert_eq!((self.session.save(), self.sections.clone()), before);
    }
    fn setup_shatter(&mut self, rank: u8, dc: i64) {
        self.grant(Spell::Shatter, None, Some(dc));
        self.gm(Action::Adjust {
            actor: self.caster,
            field: format!("slot:{rank}"),
            delta: 1,
        });
        self.gm(Action::SpellFocus {
            actor: self.caster,
            available: true,
        });
    }
    fn wall(&mut self, away: i64) -> [i64; 3] {
        self.wall_of(away, "world:rock")
    }
    fn wall_of(&mut self, away: i64, material: &str) -> [i64; 3] {
        let [x, y, z] = self.at;
        let p = [x + away * if x < 32 { 1 } else { -1 }, y, z];
        let voxel = self
            .session
            .sim
            .genesis()
            .world
            .materials
            .iter()
            .position(|m| m.key == material)
            .unwrap() as u8;
        self.session
            .command(Command::Edit {
                site: self.site,
                edit: Edit {
                    op: Op::Fill(voxel),
                    shape: Shape::Box {
                        min: p,
                        max: p.map(|c| c + 1),
                    },
                },
                by: EditBy::Dev,
                to: MatterTo::Carver,
            })
            .unwrap();
        p
    }
    fn set_first_d20(&mut self, n: u32) {
        let mut state = self.state();
        state.rng = (1..)
            .map(Rng::new)
            .find(|rng| rng.clone().die(20) == n)
            .unwrap();
        self.sections
            .insert(ruleset::SECTION.into(), serde_json::to_vec(&state).unwrap());
    }
}

#[test]
fn only_gm_edits_and_grants_follow_the_sheet_until_overridden() {
    let mut g = Game::new(1);
    let id = token(g.caster).unwrap();
    let read = |g: &Game| {
        let state = g.state();
        let sheet = &state.sheets[&id];
        spells::stats(sheet, &spells::grant(sheet, Spell::FireBolt).unwrap()).unwrap()
    };
    let change = Action::GrantSpell {
        actor: g.caster,
        spell: Spell::FireBolt,
        grant: Some(Grant {
            ability: "wis".into(),
            attack_override: None,
            dc_override: None,
        }),
    };
    for a in [
        change.clone(),
        Action::SpellFocus {
            actor: g.caster,
            available: true,
        },
        Action::Inorganic {
            actor: g.caster,
            inorganic: true,
        },
    ] {
        g.refuse(g.player, a, "DM");
    }
    g.gm(change);
    let (attack, dc) = read(&g);
    for _ in 0..2 {
        g.gm(Action::Adjust {
            actor: g.caster,
            field: "wis".into(),
            delta: 1,
        });
    }
    assert_eq!(read(&g), (attack + 1, dc + 1));
    g.grant(Spell::FireBolt, Some(-3), None);
    g.gm(Action::Adjust {
        actor: g.caster,
        field: "prof".into(),
        delta: 1,
    });
    assert_eq!(read(&g), (-3, dc + 2));
    g.gm(Action::GrantSpell {
        actor: g.caster,
        spell: Spell::FireBolt,
        grant: None,
    });
    assert!(spells::grant(&g.state().sheets[&id], Spell::FireBolt).is_none());
    g.refuse(
        g.player,
        g.cast(Spell::FireBolt, SpellTarget::Creature(g.other), 0),
        "not been granted",
    );
    assert!(serde_json::from_str::<Grant>(r#"{"ability":"wis","bonus":2}"#).is_err());
}

#[test]
fn bolt_creature_uses_ac_critical_and_level_without_an_object_effect() {
    let mut g = Game::new(3);
    let action = g.cast(Spell::FireBolt, SpellTarget::Creature(g.other), 0);
    g.grant(Spell::FireBolt, Some(100), None);
    g.refuse(g.dm, action.clone(), "does not control");
    g.refuse(g.player, action.clone(), "armor class");
    g.gm(Action::Create(g.other));
    for _ in 1..5 {
        g.gm(Action::Adjust {
            actor: g.caster,
            field: "level".into(),
            delta: 1,
        });
    }
    let hp = |g: &Game| {
        g.state().sheets[&token(g.other).unwrap()]
            .int("hp_current")
            .unwrap()
    };
    let before = g.session.save();
    let was = hp(&g);
    g.set_first_d20(1);
    g.act(g.player, action.clone()).unwrap();
    assert_eq!(hp(&g), was);
    assert_eq!(g.state().log.last().unwrap().rolls.len(), 1);
    g.grant(Spell::FireBolt, Some(-100), None);
    g.set_first_d20(20);
    g.act(g.player, action).unwrap();
    let state = g.state();
    let entry = state.log.last().unwrap();
    assert_eq!(entry.rolls[1].expr, "4d10");
    assert_eq!(hp(&g), (was - i64::from(entry.rolls[1].total)).max(0));
    assert_eq!(before, g.session.save());
}

#[test]
fn bolt_objects_require_visible_settled_material_in_range_and_only_hit_that_section() {
    let mut g = Game::new(1);
    g.grant(Spell::FireBolt, Some(100), None);
    let actor = g.caster;
    let bolt = |at| Action::CastNative {
        actor,
        spell: Spell::FireBolt,
        target: SpellTarget::Object(at),
        rank: 0,
    };
    let [x, y, z] = g.at;
    g.refuse(g.player, bolt([x, y + 1, z]), "settled object");
    g.refuse(g.player, bolt([x, y + 25, z]), "beyond");
    g.refuse(g.player, bolt([-1, y, z]), "outside");
    let back = g.wall(5);
    let front = g.wall(4);
    g.refuse(g.player, bolt(back), "blocks");
    g.set_first_d20(1);
    let before = g.session.entries.len();
    g.act(g.player, bolt(front)).unwrap();
    assert_eq!(g.session.entries.len(), before);
    g.set_first_d20(12);
    let before_hp = g.state().sheets[&token(g.caster).unwrap()].clone();
    g.act(g.player, bolt(front)).unwrap();
    let hit = g.session.entries[before..]
        .iter()
        .find_map(|e| match &e.command {
            Command::Strike { hits, .. } => Some(hits),
            _ => None,
        })
        .unwrap();
    assert_eq!(hit.len(), 1);
    assert_eq!(
        hit[0].key,
        SectionGrid {
            origin: [0; 3],
            cells_per_square: 1
        }
        .ground(front)
        .unwrap()
    );
    assert_eq!(g.state().sheets[&token(g.caster).unwrap()], before_hp);
    assert!(
        !g.session.entries[before..]
            .iter()
            .any(|e| matches!(e.command, Command::Effect { .. })),
        "inert stone"
    );
}

#[test]
fn gm_aim_and_drawings_are_checked_before_pack_arithmetic() {
    use ruleset::world::UseAim;
    let mut g = Game::new(1);
    let actor = g.caster;
    let cast = |aim| Action::RuleUse {
        actor,
        record: "spells/fire-bolt".into(),
        aim,
        damage: Some("1d10".into()),
    };
    let mut aim = UseAim {
        to: g.at,
        ..Default::default()
    };
    aim.to[1] = i64::MAX;
    g.refuse(g.dm, cast(aim.clone()), "section range");
    aim.to = g.at;
    aim.points.push([-1, 0, 0]);
    g.refuse(g.dm, cast(aim.clone()), "outside");
    aim.points.clear();
    aim.drawn = Some(Shape::Sphere {
        centre: g.at,
        radius: u64::MAX,
    });
    g.refuse(g.dm, cast(aim.clone()), "invalid drawn");
    aim.drawn = None;
    g.gm(Action::UseRulings);
    g.refuse(g.dm, cast(aim), "calibrate the table");
}

#[test]
fn oversized_calibration_cannot_walk_an_unbounded_vertical_ray() {
    let mut g = Game::new(u32::MAX);
    g.grant(Spell::FireBolt, Some(100), None);
    g.setup_shatter(2, 1);
    let [x, _, z] = g.at;
    let high = [x, i64::from(u32::MAX), z];
    g.refuse(
        g.player,
        g.cast(Spell::FireBolt, SpellTarget::Object(high), 0),
        "spans a whole site",
    );
    g.refuse(
        g.player,
        g.cast(Spell::Shatter, SpellTarget::Point(high), 2),
        "spans a whole site",
    );
}

#[test]
fn flammable_object_hit_emits_the_bundled_fire_effect_at_the_selected_cell() {
    let mut g = Game::new(1);
    g.grant(Spell::FireBolt, Some(100), None);
    g.set_first_d20(10);
    let at = g.wall_of(4, "world:wood");
    let before = g.session.entries.len();
    g.act(
        g.player,
        g.cast(Spell::FireBolt, SpellTarget::Object(at), 0),
    )
    .unwrap();
    let fire = g.session.entries[before..]
        .iter()
        .find_map(|entry| match &entry.command {
            Command::Effect {
                effect: cosmograph::hunks::WorldEffect::Emit { channel, shape, .. },
                ..
            } => Some((channel, shape)),
            _ => None,
        })
        .unwrap();
    assert_eq!(fire.0, "fire");
    assert_eq!(
        fire.1,
        &Shape::Box {
            min: at,
            max: at.map(|n| n + 1)
        }
    );
}

#[test]
fn shatter_requires_focus_and_one_slot_keeps_grant_and_shares_damage_with_the_world() {
    let mut g = Game::new(1);
    let action = g.cast(Spell::Shatter, SpellTarget::Point(g.at), 3);
    g.setup_shatter(3, 100);
    g.gm(Action::SpellFocus {
        actor: g.caster,
        available: false,
    });
    g.refuse(g.player, action.clone(), "material_or_focus");
    g.gm(Action::SpellFocus {
        actor: g.caster,
        available: true,
    });
    g.refuse(
        g.player,
        g.cast(Spell::Shatter, SpellTarget::Point(g.at), 2),
        "no slot",
    );
    g.refuse(
        g.player,
        g.cast(Spell::Shatter, SpellTarget::Creature(g.other), 3),
        "invalid target",
    );
    let [x, y, z] = g.at;
    g.refuse(
        g.player,
        g.cast(Spell::Shatter, SpellTarget::Point([x, y + 13, z]), 3),
        "beyond",
    );
    let before = g.session.entries.len();
    let mut replay = g.clone();
    g.act(g.player, action.clone()).unwrap();
    replay.act(replay.player, action).unwrap();
    let state = g.state();
    let entry = state.log.last().unwrap();
    assert_eq!(entry.rolls.len(), 2);
    assert_eq!(entry.rolls[0].expr, "4d8");
    assert_eq!(entry.rolls[1].dice.len(), 1);
    let damage = entry.rolls[0].total;
    let sheet = &state.sheets[&token(g.caster).unwrap()];
    assert_eq!(
        sheet.int("hp_current"),
        Some(i64::from((10 - damage).max(0)))
    );
    assert_eq!(sheet.int("slot:3"), Some(0));
    assert!(spells::grant(sheet, Spell::Shatter).is_some());
    let strike = g.session.entries[before..]
        .iter()
        .find_map(|e| match &e.command {
            Command::Strike { hits, .. } => Some(hits),
            _ => None,
        })
        .unwrap();
    assert!(!strike.is_empty() && strike.iter().all(|hit| hit.damage == damage as u64));
    assert_eq!(replay.sections, g.sections);
    assert_eq!(replay.session.save(), g.session.save());
    let loaded = Session::load(g.session.save(), Execution::Grouped).unwrap();
    assert_eq!(loaded.sim.state_hash(), g.session.sim.state_hash());
}

#[test]
fn shatter_includes_the_other_resident_only_when_it_has_an_edition_sheet() {
    let mut g = Game::new(3);
    g.setup_shatter(2, 100);
    let [x, _, z] = g.session.sim.state().spatial_poses[&g.other].pose.at;
    let action = g.cast(Spell::Shatter, SpellTarget::Point([x, g.at[1], z]), 2);
    let mut without = g.clone();
    without.act(without.player, action.clone()).unwrap();
    g.gm(Action::Create(g.other));
    g.act(g.player, action).unwrap();
    let state = g.state();
    let before = without.state();
    let after = &state.log.last().unwrap().rolls;
    let excluded = &before.log.last().unwrap().rolls;
    let by = format!("{} Shatter Constitution save", g.other);
    assert_eq!(after[0], excluded[0], "same damage roll for the area");
    assert!(excluded.iter().all(|r| r.by != by));
    assert_eq!(after.len(), excluded.len() + 1);
    assert_eq!(after.iter().find(|r| r.by == by).unwrap().dice.len(), 1);
    assert_eq!(
        state.sheets[&token(g.other).unwrap()].int("hp_current"),
        Some(i64::from((10 - after[0].total).max(0)))
    );
}

#[test]
fn shatter_halves_on_a_successful_inorganic_save_and_keeps_the_lower_die() {
    let mut g = Game::new(1);
    g.setup_shatter(2, 1);
    g.gm(Action::Inorganic {
        actor: g.caster,
        inorganic: true,
    });
    g.act(
        g.player,
        g.cast(Spell::Shatter, SpellTarget::Point(g.at), 2),
    )
    .unwrap();
    let state = g.state();
    let rolls = &state.log.last().unwrap().rolls;
    assert_eq!(rolls[0].expr, "3d8");
    assert_eq!(rolls[1].dice.len(), 2);
    assert_eq!(
        rolls[1].total,
        i32::from(*rolls[1].dice.iter().min().unwrap())
    );
    let hp = state.sheets[&token(g.caster).unwrap()].int("hp_current");
    assert_eq!(hp, Some(i64::from((10 - rolls[0].total / 2).max(0))));
}
