use isocosm_core::FieldValue;

use crate::{ActionDef, DerivedDef, FieldDef, System, TargetSpec};

pub fn pf2e_srd() -> System {
    let ability = |key: &str, label: &str| FieldDef {
        key: key.to_owned(),
        label: label.to_owned(),
        default: FieldValue::Int(10),
    };
    let fields = vec![
        FieldDef {
            key: "name".to_owned(),
            label: "Name".to_owned(),
            default: FieldValue::Text("Adventurer".to_owned()),
        },
        ability("str", "STR"),
        ability("dex", "DEX"),
        ability("con", "CON"),
        ability("int", "INT"),
        ability("wis", "WIS"),
        ability("cha", "CHA"),
        FieldDef {
            key: "level".to_owned(),
            label: "Level".to_owned(),
            default: FieldValue::Int(1),
        },
        FieldDef {
            key: "rank_attack".to_owned(),
            label: "Attack rank".to_owned(),
            default: FieldValue::Int(2),
        },
        FieldDef {
            key: "rank_intimidation".to_owned(),
            label: "Intimidation rank".to_owned(),
            default: FieldValue::Int(2),
        },
        FieldDef {
            key: "ac".to_owned(),
            label: "AC".to_owned(),
            default: FieldValue::Int(16),
        },
        FieldDef {
            key: "hp_current".to_owned(),
            label: "HP".to_owned(),
            default: FieldValue::Int(20),
        },
        FieldDef {
            key: "hp_max".to_owned(),
            label: "HP max".to_owned(),
            default: FieldValue::Int(20),
        },
        FieldDef {
            key: "speed".to_owned(),
            label: "Speed".to_owned(),
            default: FieldValue::Int(5),
        },
        FieldDef {
            key: "sight".to_owned(),
            label: "Sight".to_owned(),
            default: FieldValue::Int(6),
        },
        FieldDef {
            key: "will".to_owned(),
            label: "Will DC".to_owned(),
            default: FieldValue::Int(14),
        },
        FieldDef {
            key: "actions_per_turn".to_owned(),
            label: "Actions/turn".to_owned(),
            default: FieldValue::Int(3),
        },
    ];
    let m = |ab: &str| DerivedDef {
        key: format!("{ab}_mod"),
        label: format!("{} mod", ab.to_uppercase()),
        func: format!("m_{ab}"),
    };
    let derived = vec![
        m("str"),
        m("dex"),
        m("con"),
        m("int"),
        m("wis"),
        m("cha"),
        DerivedDef {
            key: "attack_bonus".to_owned(),
            label: "Attack".to_owned(),
            func: "p_strike".to_owned(),
        },
    ];
    let actions = vec![ActionDef {
        key: "strike".to_owned(),
        label: "Strike".to_owned(),
        base: "1d20".to_owned(),
        func: "p_strike".to_owned(),
        target: Some(TargetSpec {
            range: 1,
            hit_func: "p_strike_degree".to_owned(),
            damage: "1d8".to_owned(),
            damage_func: "p_strike_dmg".to_owned(),
            damage_mult_func: Some("p_crit_mult".to_owned()),
            damage_dice_mult_func: None,
            damage_field: "hp_current".to_owned(),
            actor_beat: "strike".to_owned(),
            hit_beat: "recoil".to_owned(),
            miss_beat: "dodge".to_owned(),
            fall_beat: "fall".to_owned(),
            stagger_func: None,
            stagger_beat: "staggered".to_owned(),
            push_func: None,
            push_beat: "shoved".to_owned(),
            condition_on_hit: None,
            condition_value_func: None,
            recruit_on_hit: false,
            afford_func: Some("p_afford_strike".to_owned()),
            turn_effect: vec![
                ("actions_spent".to_owned(), 1),
                ("strikes".to_owned(), 1),
            ],
            world_on_hit: None,
            world_func: None,
        }),
    },
    ActionDef {
        key: "demoralize".to_owned(),
        label: "Demoralize".to_owned(),
        base: "1d20".to_owned(),
        func: "p_intimidate".to_owned(),
        target: Some(TargetSpec {
            range: 6,
            hit_func: "p_demoralize_degree".to_owned(),
            damage: "0".to_owned(),
            damage_func: "p_zero".to_owned(),
            damage_mult_func: None,
            damage_dice_mult_func: None,
            damage_field: "hp_current".to_owned(),
            actor_beat: "demoralize".to_owned(),
            hit_beat: "cower".to_owned(),
            miss_beat: "steady".to_owned(),
            fall_beat: "fall".to_owned(),
            stagger_func: None,
            stagger_beat: "staggered".to_owned(),
            push_func: None,
            push_beat: "shoved".to_owned(),
            condition_on_hit: Some("frightened".to_owned()),
            condition_value_func: Some("p_frighten_value".to_owned()),
            recruit_on_hit: false,
            afford_func: Some("p_afford_strike".to_owned()),
            turn_effect: vec![("actions_spent".to_owned(), 1)],
            world_on_hit: None,
            world_func: None,
        }),
    }];

    let script = r#"
        function ab_mod(s)
            local x = s - 10
            local r = ((x % 2) + 2) % 2
            return (x - r) // 2
        end
        function m_str(c) return ab_mod(c.str) end
        function m_dex(c) return ab_mod(c.dex) end
        function m_con(c) return ab_mod(c.con) end
        function m_int(c) return ab_mod(c.int) end
        function m_wis(c) return ab_mod(c.wis) end
        function m_cha(c) return ab_mod(c.cha) end

        -- PF2e proficiency: level + rank bonus, so a trained level-5 fighter is
        -- +7 before ability. Untrained (rank 0) adds nothing, not even level.
        function prof(level, rank)
            if rank <= 0 then return 0 end
            return level + rank
        end
        -- The Strike bonus, with the multiple-attack penalty folded in. Each
        -- Strike this turn (counted by the substrate as `turn_strikes`) is -5 on
        -- the next, capped at -10 -- so the first is unpenalized, the second -5,
        -- the third and beyond -10. The counter is the substrate's; the penalty
        -- rule is entirely here.
        function p_strike(c)
            local map = c.turn_strikes or 0
            if map > 2 then map = 2 end
            -- Frightened is a status penalty to everything the creature does, so
            -- a frightened striker swings at -N. This is the *read* side of the
            -- magnitude Demoralize writes; nothing here knows Demoralize exists,
            -- only that `c.frightened` is a number the substrate handed over.
            return ab_mod(c.str) + prof(c.level, c.rank_attack) + (c.attack_bonus or 0) - 5 * map - (c.frightened or 0)
        end
        function p_strike_dmg(c) return ab_mod(c.str) + (c.damage_bonus or 0) + (c.melee_damage_status_bonus or 0) end
        -- Intimidation: the same level + rank shape as the attack, on its own
        -- proficiency, plus Charisma rather than Strength.
        function p_intimidate(c)
            return ab_mod(c.cha) + prof(c.level, c.rank_intimidation)
        end
        function p_zero(c) return 0 end

        -- Can you afford a Strike? Only if you have an action left this turn.
        -- `actions_per_turn` is the sheet's (3 by default); `turn_actions_spent`
        -- is the substrate's running count. Neither is baked into any Rust.
        function p_afford_strike(c)
            if (c.turn_actions_spent or 0) < c.actions_per_turn then
                return 1
            else
                return 0
            end
        end

        -- The four-rung ladder, and the reason hit_func had to stop being a
        -- boolean. Beat the DC by 10: critical success. Miss it by 10: critical
        -- failure. Then the natural die shifts the result one rung either way,
        -- which is why the ABI passes it alongside the total: a 20 promotes a
        -- success to a critical, a 1 demotes a failure to a fumble. One ladder,
        -- shared by every PF2e check -- a Strike beats AC, a Demoralize beats
        -- Will, and only the DC differs.
        function degree_vs(dc, roll, die)
            local d
            if roll >= dc + 10 then d = 2
            elseif roll >= dc then d = 1
            elseif roll <= dc - 10 then d = -1
            else d = 0 end
            if die == 20 then d = d + 1
            elseif die == 1 then d = d - 1 end
            if d > 2 then d = 2 end
            if d < -1 then d = -1 end
            return d
        end
        function p_strike_degree(c, t, roll, die)
            -- Clumsy and frightened are status penalties, so only the greater
            -- applies to this Dexterity-based defence.
            local status = t.frightened or 0
            if (t.clumsy or 0) > status then status = t.clumsy end
            return degree_vs((t.ac or 16) - status, roll, die)
        end
        function p_demoralize_degree(c, t, roll, die)
            return degree_vs(t.will or 14, roll, die)
        end

        -- A critical Strike doubles dice and modifiers together.
        function p_crit_mult(c, t, degree)
            if degree >= 2 then return 200 else return 100 end
        end

        -- The fear a Demoralize instills, straight off the degree ladder: a
        -- critical success frightens by 2, a plain success by 1, and anything
        -- less does nothing. This is the whole point of graded conditions --
        -- the magnitude is a return value, not a name, and not a Rust constant.
        function p_frighten_value(c, t, degree)
            if degree >= 2 then return 2
            elseif degree >= 1 then return 1
            else return 0 end
        end

        function s_speed(c)
            local v = c.speed
            if c.prone then
                local r = ((v % 2) + 2) % 2
                v = (v - r) // 2
            end
            if c.immobilized then v = 0 end
            return v
        end
        function s_sight(c)
            local v = c.sight
            if c.blinded then v = 0 end
            return v
        end
        function s_defeated(c)
            if c.hp_current <= 0 then return 1 else return 0 end
        end

        -- Overmap navigation: a Wisdom (Survival) check against a DC that rises
        -- with the route's difficulty (its weight). Beat it and the party travels
        -- smoothly (100% of the base time); miss it and it loses the way, which
        -- costs half again as long (150%). The `t` slot is nil (travel has no
        -- target); wisdom finds the path. What "lost" then does to the party --
        -- exhaustion, a wandering encounter -- is later rungs; here it is time.
        function p_navigate(c, t, roll, weight)
            local dc = 12 + weight
            -- The navigator's exploration stance colours the check: Scouting
            -- ahead helps you find the way (+3), Searching every thicket slows
            -- and distracts you (-2). The stance is the substrate's `c.stance`
            -- string; what each one does is entirely here.
            local bonus = ab_mod(c.wis)
            if c.stance == "scout" then bonus = bonus + 3
            elseif c.stance == "search" then bonus = bonus - 2 end
            if roll + bonus >= dc then return 100 else return 150 end
        end

        -- The toll of a long march: travel of 20+ ticks leaves the party
        -- frightened-2's sibling, exhausted 2; 10+ exhausted 1; a short hop
        -- tires no one. A lost trip is longer, so it tires more, without this
        -- rule knowing the party got lost -- it reads only the time.
        function p_march_toll(c, t, ticks)
            if ticks >= 20 then return 2
            elseif ticks >= 10 then return 1
            else return 0 end
        end

        -- The perils of a long road, as a chance: a d20 plus the trip's length
        -- against 25, so a 15-tick road runs into something about half the time
        -- and a short hop almost never does. On a peril the party is dropped onto
        -- the map to fight rather than arriving in peace.
        function p_road_peril(c, t, roll, ticks)
            if roll + ticks >= 25 then return 1 else return 0 end
        end

        -- Reading a map is an Intelligence check (DC 15): a lettered scholar
        -- makes sense of it, a dull-witted brawler holds it upside down and
        -- learns nothing. This is why who can read the map is a party question.
        function p_read_map(c, t, roll)
            if roll + ab_mod(c.int) >= 15 then return 1 else return 0 end
        end

        -- Foraging on the road: only if the navigator took the Forage stance, and
        -- then a Wisdom (Survival) check against DC 12 gathers two days of food.
        -- A poor forager searches and finds nothing. Slow travel (which lets you
        -- forage) is a system pace choice; this is what the foraging itself yields.
        function p_forage(c, t, roll)
            if c.stance ~= "forage" then return 0 end
            if roll + ab_mod(c.wis) >= 12 then return 2 else return 0 end
        end
    "#;
    System::load("pf2e-srd", "Pathfinder 2e (skeleton)", fields, derived, actions, script)
        .expect("builtin pf2e skeleton loads")
        .with_defeat("s_defeated")
        .with_mobility("s_speed", "s_sight")
        .with_nav("p_navigate")
        .with_toll("p_march_toll")
        .with_encounters("p_road_peril")
        .with_map_reading("p_read_map")
        .with_foraging("p_forage")
}
