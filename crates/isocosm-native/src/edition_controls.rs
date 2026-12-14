// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Human inputs select only the unbound part of an advertised edition action.
use super::{Act, Built, VttEndpoint};
use crate::ruleset::{
    self, Action, State,
    spells::{self, Spell, SpellTarget},
    world::UseAim,
};
use chirograph::IntentEffect::DomainTruth;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use isocosm_core::SheetData;
use isocosm_system::lattice::Edition;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::Arc};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Use {
    actor: u64,
    aim: UseAim,
    #[serde(default)]
    damage: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mapping {
    key: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Aim {
    to: [i64; 3],
}

#[derive(Clone, Debug)]
pub(crate) enum Edit {
    Map(String),
    Rule {
        record: String,
        options: BTreeSet<String>,
    },
    Grant {
        actor: u64,
        spell: Spell,
    },
    Cast {
        actor: u64,
        spell: Spell,
        rank: u8,
        allowed: Arc<BTreeSet<[i64; 3]>>,
    },
}

impl Edit {
    pub(super) fn resolve(self, payload: &[u8]) -> Result<Action, String> {
        fn read<T: serde::de::DeserializeOwned>(payload: &[u8]) -> Result<T, String> {
            chirograph::wire::decode(payload).map_err(|e| e.to_string())
        }
        Ok(match self {
            Self::Map(name) => Action::MapMaterial {
                name,
                key: read::<Mapping>(payload)?.key,
            },
            Self::Rule { record, options } => {
                let Use { actor, aim, damage } = read(payload)?;
                if !match &aim.option {
                    Some(s) => options.contains(s),
                    None => options.is_empty(),
                } {
                    return Err("choose one of this record's listed options".into());
                }
                Action::RuleUse {
                    actor,
                    record,
                    aim,
                    damage,
                }
            },
            Self::Grant { actor, spell } => Action::GrantSpell {
                actor,
                spell,
                grant: Some(read(payload)?),
            },
            Self::Cast {
                actor,
                spell,
                rank,
                allowed,
            } => {
                let Aim { to } = read(payload)?;
                if !allowed.contains(&to) {
                    return Err("choose a disclosed, settled target on this board".into());
                }
                let target = match spell {
                    Spell::FireBolt => SpellTarget::Object(to),
                    Spell::Shatter => SpellTarget::Point(to),
                };
                Action::CastNative {
                    actor,
                    spell,
                    target,
                    rank,
                }
            },
        })
    }
}

pub(super) fn catalog(endpoint: &VttEndpoint, built: &mut Built) -> Result<(), String> {
    endpoint
        .world
        .read_sections(|session, sections| catalog_at(built, session, sections))?
}

fn catalog_at(
    built: &mut Built,
    session: &cosmograph::Session,
    sections: &std::collections::BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let set = ruleset::pack_set(sections)?;
    if Edition::from_pack(&set.edition).is_none() {
        return Ok(());
    }
    let (pack, _) = ruleset::world::records(&set)?;
    let state = State::read(sections)?;
    let mut materials = BTreeSet::new();
    let mut values = vec![
        value("Use", r#"{"actor":1,"aim":{"to":[0,1,0]},"damage":"3d8"}"#),
        value(
            "Aim",
            "Use native x, height, z on the actor's site. Add option, points or drawn inside aim as needed. Damage is a dice expression for a rolled strike only. This ruling edits the world, not creature HP or slots.",
        ),
    ];
    let mut actions = Vec::new();
    let mut acts = Vec::new();
    let mut intents = BTreeSet::new();
    for id in pack.records.keys() {
        materials.extend(pack.materials(id));
        let options = pack.options(id);
        let modes: Vec<_> = if options.is_empty() {
            vec![None]
        } else {
            options.iter().map(|s| Some(s.as_str())).collect()
        };
        let labels = modes
            .into_iter()
            .map(|mode| match (mode, pack.rolls(id, mode)) {
                (None, true) => "damage".into(),
                (Some(mode), true) => format!("{mode} + damage"),
                (mode, false) => mode.unwrap_or("").into(),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let label = if labels.is_empty() {
            id.clone()
        } else {
            format!("{id} · {labels}")
        };
        let intent = format!(
            "vtt.world-use-{}",
            id.replace(['/', ' '], "-").to_ascii_lowercase()
        );
        if !intents.insert(intent.clone()) {
            return Err("duplicate world use intent".into());
        }
        actions.push(action(
            &intent,
            &label,
            "Rule this use on the acting body's site.",
            r#"{"type":"object","required":["actor","aim"]}"#,
            DomainTruth,
        ));
        acts.push(Act::Edition(Edit::Rule {
            record: id.clone(),
            options,
        }));
    }
    values.push(value("Records", actions.len()));
    built.push(
        Item {
            id: "world-uses".into(),
            card: card("Rule a world effect", values, &["GM"]),
            actions,
        },
        acts,
    );
    if !materials.is_empty() {
        let keys = session
            .sim
            .genesis()
            .world
            .materials
            .iter()
            .map(|m| m.key.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let mut values = vec![
            value("Available material keys", keys),
            value(
                "Mapping",
                r#"{"key":"world:rock"} or {"key":null} to restore automatic matching"#,
            ),
        ];
        let mut actions = Vec::new();
        let mut acts = Vec::new();
        for name in materials {
            values.push(value(
                &name,
                state
                    .as_ref()
                    .and_then(|s| s.materials.get(&name))
                    .map_or("automatic", String::as_str),
            ));
            actions.push(action(
                &format!("vtt.world-map-{name}"),
                &format!("Map {name}"),
                "Choose a world key or restore automatic matching.",
                r#"{"type":"object","required":["key"]}"#,
                DomainTruth,
            ));
            acts.push(Act::Edition(Edit::Map(name)));
        }
        built.push(
            Item {
                id: "world-materials".into(),
                card: card("World materials", values, &["GM"]),
                actions,
            },
            acts,
        );
    }
    Ok(())
}

pub(super) fn sheet(built: &mut Built, actor: u64, title: &str, sheet: &SheetData, edit: bool) {
    let inorganic = spells::inorganic(sheet);
    let mut values = vec![value(
        "Body",
        if inorganic {
            "inorganic · disadvantage against Shatter"
        } else {
            "ordinary save"
        },
    )];
    let mut actions = Vec::new();
    let mut acts = Vec::new();
    for key in ["level", "prof", "str", "dex", "con", "int", "wis", "cha"] {
        let Some(n) = sheet.int(key) else { continue };
        values.push(value(key, n));
        if edit && !matches!(key, "str" | "con") {
            for delta in [-1, 1] {
                if delta < 0 && n <= 1 {
                    continue;
                }
                actions.push(action(
                    &format!("vtt.sheet-{key}-{delta}"),
                    &format!("{key} {delta:+}"),
                    "Recalculate spells using this sheet.",
                    NULL,
                    DomainTruth,
                ));
                acts.push(Act::Ruleset(Action::Adjust {
                    actor,
                    field: key.into(),
                    delta,
                }));
            }
        }
    }
    let focus =
        sheet.fields.get("material_or_focus") == Some(&isocosm_core::FieldValue::Bool(true));
    values.push(value(
        "Shatter component or focus",
        if focus { "available" } else { "missing" },
    ));
    if edit {
        actions.push(action(
            "vtt.spell-focus",
            if focus {
                "Remove component or focus"
            } else {
                "Supply component or focus"
            },
            "Leave spell grants unchanged.",
            NULL,
            DomainTruth,
        ));
        acts.push(Act::Ruleset(Action::SpellFocus {
            actor,
            available: !focus,
        }));
        actions.push(action(
            "vtt.body-composition",
            if inorganic {
                "Set ordinary saves"
            } else {
                "Mark inorganic"
            },
            "Applies to Shatter saves.",
            NULL,
            DomainTruth,
        ));
        acts.push(Act::Ruleset(Action::Inorganic {
            actor,
            inorganic: !inorganic,
        }));
        values.push(value("Grant or change",r#"{"ability":"int"} · optional attack_override and dc_override. Omit overrides to use current proficiency and ability."#));
    }
    for (spell, key, label) in [
        (Spell::FireBolt, "fire-bolt", "Fire Bolt"),
        (Spell::Shatter, "shatter", "Shatter"),
    ] {
        let grant = spells::grant(sheet, spell);
        let reading = grant.as_ref().map_or_else(
            || "not granted".to_string(),
            |g| {
                spells::stats(sheet, g).map_or_else(
                    |e| e,
                    |(hit, dc)| {
                        format!(
                            "{} · attack {hit:+}{} · DC {dc}{}",
                            g.ability,
                            if g.attack_override.is_some() {
                                " (override)"
                            } else {
                                ""
                            },
                            if g.dc_override.is_some() {
                                " (override)"
                            } else {
                                ""
                            }
                        )
                    },
                )
            },
        );
        values.push(value(label, reading));
        if edit {
            actions.push(action(
                &format!("vtt.grant-{key}"),
                &format!("Set {label}"),
                "Grant or replace this spell's casting ability and exceptions.",
                r#"{"type":"object","required":["ability"]}"#,
                DomainTruth,
            ));
            acts.push(Act::Edition(Edit::Grant { actor, spell }));
            if grant.is_some() {
                actions.push(action(
                    &format!("vtt.revoke-{key}"),
                    &format!("Remove {label}"),
                    "Withdraw the grant.",
                    NULL,
                    DomainTruth,
                ));
                acts.push(Act::Ruleset(Action::GrantSpell {
                    actor,
                    spell,
                    grant: None,
                }));
            }
        }
    }
    built.push(
        Item {
            id: format!("casting:{actor}"),
            card: card(&format!("{title}: spellcasting"), values, &["5e"]),
            actions,
        },
        acts,
    );
}

/// Bind creature targets by identity. A point may be a landing or object;
/// Fire Bolt can only aim at a disclosed occupied cell or a named creature.
#[allow(clippy::too_many_arguments)]
pub(super) fn casts(
    board: &isocosm_core::encounter_board::EncounterBoard,
    layer: Option<&isocosm_core::encounter_board::HunkLayer>,
    state: &State,
    session: &cosmograph::Session,
    access: cosmograph_overlay::OrdinaryAccess,
    actions: &mut Vec<chirograph::AdvertisedAction>,
    acts: &mut Vec<Act>,
    values: &mut Vec<chirograph::CardValueV1>,
) -> Result<(), String> {
    use isometer_space::Atlas;
    let map = state.current_map(session)?;
    let measured = session.sim.atlas().is_ok_and(|atlas| {
        u64::from(board.cells_per_square) < atlas.footprint().side
    });
    if !measured {
        values.push(value("Object and burst scale", "The physical square spans this site. Ask the GM to set cells per five-foot square in Native operation authoring."));
    }
    let mut objects = BTreeSet::new();
    if let Some(layer) = layer {
        objects.extend(layer.hunks.iter().map(|cell| cell.at));
        objects.extend(layer.terrain.iter().map(|cell| cell.at));
    }
    let mut points = objects.clone();
    points.extend(board.cells.iter().map(|cell| cell.at));
    let (points, objects) = (Arc::new(points), Arc::new(objects));
    let fields = r#"{"type":"object","required":["to"]}"#;
    for caster in &board.tokens {
        let actor = caster.body;
        if !ruleset::controls(session, access, actor) {
            continue;
        }
        let Some(sheet) = ruleset::token(actor).ok().and_then(|t| map.sheet(t)) else {
            continue;
        };
        if sheet.int("hp_current").unwrap_or(0) <= 0 {
            continue;
        }
        let knows =
            |spell| spells::grant(sheet, spell).is_some_and(|g| spells::stats(sheet, &g).is_ok());
        if knows(Spell::FireBolt) {
            for target in &board.tokens {
                if !ruleset::token(target.body)
                    .ok()
                    .is_some_and(|t| map.sheet(t).is_some())
                {
                    continue;
                }
                actions.push(action(
                    &format!("vtt.fire-bolt-body-{actor}-{}", target.body),
                    &format!("{}: Fire Bolt → {}", caster.name, target.name),
                    "One creature, not its surroundings.",
                    NULL,
                    DomainTruth,
                ));
                acts.push(Act::Ruleset(Action::CastNative {
                    actor,
                    spell: Spell::FireBolt,
                    target: SpellTarget::Creature(target.body),
                    rank: 0,
                }));
            }
            if measured && !objects.is_empty() {
                actions.push(action(
                    &format!("vtt.fire-bolt-object-{actor}"),
                    &format!("{}: Fire Bolt → object", caster.name),
                    "Choose a solid cell. A creature in the same square is not targeted.",
                    fields,
                    DomainTruth,
                ));
                acts.push(Act::Edition(Edit::Cast {
                    actor,
                    spell: Spell::FireBolt,
                    rank: 0,
                    allowed: objects.clone(),
                }));
            }
        }
        if measured && knows(Spell::Shatter) {
            if sheet.fields.get("material_or_focus") != Some(&isocosm_core::FieldValue::Bool(true))
            {
                values.push(value(
                    &caster.name,
                    "Shatter needs a material component or focus.",
                ));
                continue;
            }
            for rank in 2..=9 {
                if sheet.int(&format!("slot:{rank}")).unwrap_or(0) <= 0 {
                    continue;
                }
                actions.push(action(
                    &format!("vtt.shatter-{actor}-{rank}"),
                    &format!("{}: Shatter · level {rank}", caster.name),
                    "Choose a point. The 10-foot burst includes allies and the caster.",
                    fields,
                    DomainTruth,
                ));
                acts.push(Act::Edition(Edit::Cast {
                    actor,
                    spell: Spell::Shatter,
                    rank,
                    allowed: points.clone(),
                }));
            }
        }
    }
    if acts
        .iter()
        .any(|a| matches!(a, Act::Edition(Edit::Cast { .. })))
    {
        values.push(value(
            "Target",
            r#"Pick a settled location or enter {"to":[x,y,z]} using native cells (y is height)."#,
        ));
    }
    if let Some(last) = state.log.last()
        && let Action::CastNative { actor, spell, .. } = last.action
        && board.tokens.iter().any(|t| t.body == actor)
    {
        if access.seat == cosmograph_overlay::Seat::Dm {
            values.push(value("Last cast", &last.note));
        } else if access.subject.is_some_and(|id| id.0 == actor) {
            // An area save or a target's concentration check can name a hidden occupant.
            values.push(value("Last cast", format!("{} resolved", spell.name())));
        }
    }
    Ok(())
}
