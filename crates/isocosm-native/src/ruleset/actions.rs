use super::*;
use effects::{Cast, WorldCast, Definitions, Target};
use isocosm_campaign::EquipmentSlot;
use cosmograph::schema::EditBy;
use isocosm_system::srd_5e;

pub(super) fn apply(
    state: &mut State,
    map: &mut RuleRecords,
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    action: &Action,
    payload: &[u8],
) -> Result<(String, Vec<RollRecord>), String> {
    use frame::{authorize, dm, edit};
    let mut rolls = Vec::new();
    let note = match action {
        Action::GrantSpell { actor, spell, grant } => {
            let id = edit(session, access, *actor)?;
            let sheet = map.sheets.get_mut(&id).ok_or("no edition sheet")?;
            spells::set_grant(sheet, *spell, grant.as_ref())?;
            format!("GM {} {} for Character {actor}", if grant.is_some() { "granted" } else { "revoked" }, spell.name())
        }
        Action::Inorganic { actor, inorganic } => {
            let id = edit(session, access, *actor)?;
            let sheet = map.sheets.get_mut(&id).ok_or("no edition sheet")?;
            spells::set_inorganic(sheet, *inorganic);
            format!("GM set Character {actor} inorganic: {inorganic}")
        }
        Action::SpellFocus { actor, available } => {
            let id = edit(session, access, *actor)?;
            let sheet = map.sheets.get_mut(&id).ok_or("no edition sheet")?;
            sheet.fields.insert("material_or_focus".into(), FieldValue::Bool(*available));
            format!("GM set Character {actor} material or focus available: {available}")
        }
        Action::CastNative { actor, spell, target, rank } => {
            let id = authorize(session, access, *actor)?;
            let name = super::character_name(session, *actor);
            dnd::require_able(map, id, &name)?;
            dnd::spend_action(state, access, id, &name)?;
            return spells::cast(state, map, session, sections, access, (*actor, *spell, *target, *rank));
        }
        Action::Create(_) | Action::Make { .. } | Action::Creature { .. } | Action::EditSheet { .. }
        | Action::GiveItem { .. } | Action::Teach { .. } | Action::Heal { .. } => {
            return dnd::apply(state, map, session, access, action);
        },
        Action::Adjust {
            actor,
            field,
            delta,
        } => {
            let id = edit(session, access, *actor)?;
            let allowed = srd_5e()
                .fields
                .iter()
                .any(|f| f.key == *field && matches!(f.default, FieldValue::Int(_)))
                || field == "con_save_bonus"
                || (1..=9).any(|r| *field == format!("slot:{r}"));
            if !allowed || ![-1, 1].contains(delta) {
                return Err("invalid sheet adjustment".into());
            }
            if field == "hp_current" && *delta < 0 {
                return Err("use the damage action so concentration is checked".into());
            }
            let sheet = map.sheets.get_mut(&id).ok_or("no edition sheet")?;
            let value = sheet
                .int(field)
                .ok_or("field is not an integer")?
                .checked_add(*delta)
                .ok_or("sheet adjustment overflow")?;
            if value < 0 && (field.starts_with("slot:") || field.starts_with("hp_")) {
                return Err("resource cannot be negative".into());
            }
            sheet.set_int(field, value);
            effects::advance(map, clock(session))?;
            format!("GM adjusted Character {actor} {field} by {delta:+}")
        },
        Action::Learn(actor) => {
            let id = edit(session, access, *actor)?;
            map.sheets
                .get_mut(&id)
                .ok_or("no edition sheet")?
                .fields
                .insert("known:dnd5:magic-weapon".into(), FieldValue::Bool(true));
            format!("GM granted Magic Weapon to Character {actor}")
        },
        Action::Give { actor, template } => {
            let give = Action::GiveItem { actor: *actor, item: template.clone(), count: 1 };
            return dnd::apply(state, map, session, access, &give);
        },
        Action::Equip { actor, item } => {
            let id = authorize(session, access, *actor)?;
            frame::unmarked(
                sections,
                state.inventories.get(&id).ok_or("no inventory")?,
                item,
            )?;
            let name = dnd::equip(state, id, item)?;
            format!("Character {actor} wielded {name}")
        },
        Action::Cast { actor, item, rank } => {
            let id = authorize(session, access, *actor)?;
            let inv = state.inventories.get(&id).ok_or("no inventory")?;
            if inv.equipped.get(&EquipmentSlot::MainHand) != Some(item) {
                return Err("select this caster's wielded weapon".into());
            }
            frame::unmarked(sections, inv, item)?;
            let name = inv.items[item].name.clone();
            let caster = super::character_name(session, *actor);
            dnd::spend_bonus(state, access, id, &caster)?;
            let request = Cast {
                request_id: format!(
                    "table:{}:{}:{}",
                    session.sim.state().tick,
                    access.participant.0,
                    state.entries_made()
                ),
                definition: "dnd5:magic-weapon".into(),
                caster: id,
                target: Target::Item(item.clone()),
                rank: *rank,
                size_change: 0,
                willing: true,
                ruling: None,
                resisted: false,
            };
            let receipt = effects::cast_in_world(
                map,
                &state.inventories,
                &Definitions::from_packs(pack_set(sections)?.resolve()?)?,
                &request,
                &WorldCast {
                    clock: clock(session),
                    in_combat: false,
                    check_range: &|caster, holder, _| {
                        if caster == holder { Ok(()) } else { Err("The weapon must be in your inventory.".into()) }
                    },
                },
                &mut state.rng,
            )?;
            let by = EditBy::Effect { effect: world::use_id(session, state), caster: *actor };
            let world = world::emitted(session, sections, state, *actor, *actor, &receipt.world, by)?;
            format!(
                "Character {actor} cast Magic Weapon on {name} using a level {rank} slot; concentration started{world}"
            )
        },
        Action::Attack { actor, target } | Action::RuleAttack { actor, target } => {
            let ruled = matches!(action, Action::RuleAttack { .. });
            return dnd::strike(state, map, session, sections, access, *actor, *target, "", ruled, Default::default(), payload);
        },
        Action::Strike { actor, target, with } => {
            let ruled = state.cells_per_square.is_none();
            return dnd::strike(state, map, session, sections, access, *actor, *target, with, ruled, Default::default(), payload);
        },
        Action::Roll { .. } | Action::CombatGear { .. } => return Err("this action is resolved by the table".into()),
        Action::Damage { target, amount } => {
            dm(access)?;
            if *amount == 0 {
                return Err("damage needs a positive amount".into());
            }
            let extra = frame::hurt(state, map, session, token(*target)?, *amount, &mut rolls)?;
            format!("GM adjudicated {amount} external damage to Character {target}{extra}")
        },
        Action::Dismiss { actor, effect } => {
            let id = authorize(session, access, *actor)?;
            effects::dismiss(map, *effect, id, clock(session))?;
            format!("Character {actor} ended concentration on effect {effect}")
        },
        Action::Calibrate => {
            dm(access)?;
            let scale: crate::ruleset::Scale = chirograph::wire::decode(payload)
                .map_err(|_| "enter cells per five-foot square")?;
            if scale.cells_per_square == 0 {
                return Err("physical scale must be positive".into());
            }
            state.cells_per_square = Some(scale.cells_per_square);
            format!(
                "GM calibrated {} cells per five-foot square",
                scale.cells_per_square
            )
        },
        Action::UseRulings => {
            dm(access)?;
            state.cells_per_square = None;
            "GM selected explicit reach rulings".into()
        },
        Action::Choose { .. } | Action::Undo(_) | Action::Finish(_) | Action::Discard(_)
        | Action::ScheduleEvent(_) | Action::CancelEvent(_) | Action::ReopenPassage(_) | Action::JoinEncounterAt { .. }
        | Action::StartEncounter | Action::StartEncounterAt { .. } | Action::EndEncounter | Action::EndTurn(_) | Action::RaiseShield(_)
        | Action::Check { .. } | Action::SetDc(_) | Action::Stride { .. } | Action::RuleStride { .. } | Action::OffGuard { .. }
        | Action::Block { .. } | Action::BattleMedicine { .. } | Action::Begin { .. } | Action::Complete(_) => {
            return Err("this action belongs to the Pathfinder 2e edition".into());
        },
        Action::Dnd(_) => return Err("this action is resolved by the table".into()),
        Action::CastSpell { .. } | Action::Ars(_) | Action::AddSumma | Action::BindSumma { .. } | Action::Study { .. } | Action::StudyCopy { .. } => {
            return Err("this action belongs to the Ars Magica edition".into());
        },
        Action::RuleUse { .. } | Action::MapMaterial { .. } => {
            return Err("a world ruling is resolved before the edition".into());
        },
    };
    Ok((note, rolls))
}
