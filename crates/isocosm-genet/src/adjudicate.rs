use super::*;

impl App {
    pub(crate) fn adjudicate(
        &mut self,
        ctx: &mut Ctx<'_>,
        (request, actor, target, key): (RequestId, TokenId, TokenId, String),
    ) {
        let Some(system) = self.system.as_mut() else {
            return;
        };
        let runner = &mut *ctx.runner;
        {
            let (
                actor_sheet,
                actor_inv,
                target_sheet,
                target_inv,
                tiles,
                turn_ok,
                under_initiative,
            ) = {
                let s = runner.state();
                let tiles = match (s.map.token(actor), s.map.token(target)) {
                    (Some(a), Some(t)) => Some((a.at, t.at)),
                    _ => None,
                };
                let turn_ok = s.turns.active().map_or(true, |active| active == actor);
                let under_initiative = s.turns.active() == Some(actor);
                (
                    s.map.sheet(actor).cloned(),
                    s.native.table_inventory(s.inventories.get(&actor)),
                    s.map.sheet(target).cloned(),
                    s.native.table_inventory(s.inventories.get(&target)),
                    tiles,
                    turn_ok,
                    under_initiative,
                )
            };

            let outcome: Result<_, String> = (|| {
                let (actor_at, target_at) = tiles.ok_or_else(|| "no such target".to_owned())?;
                if !turn_ok {
                    return Err("not your turn".to_owned());
                }
                let actor_sheet = actor_sheet.ok_or_else(|| "attacker has no sheet".to_owned())?;
                let target_sheet = target_sheet.ok_or_else(|| "target has no sheet".to_owned())?;
                let actor_inv = actor_inv?;
                let target_inv = target_inv?;
                let (actor_conds, target_conds, actor_counters) = {
                    let s = runner.state();
                    (
                        s.map.conditions.get(&actor).cloned().unwrap_or_default(),
                        s.map.conditions.get(&target).cloned().unwrap_or_default(),
                        if under_initiative {
                            s.map.turn_counters.get(&actor).cloned().unwrap_or_default()
                        } else {
                            Default::default()
                        },
                    )
                };
                let actor_eff = sheet_with_turn_counters(
                    &sheet_with_conditions(
                        &system.effective_map_sheet(&runner.state().map, actor, &actor_sheet, actor_inv.as_ref())?,
                        actor_conds.iter(),
                    ),
                    actor_counters.iter(),
                );
                let target_eff = sheet_with_conditions(
                    &system.effective_map_sheet(&runner.state().map, target, &target_sheet, target_inv.as_ref())?,
                    target_conds.iter(),
                );
                system
                    .resolve_action(
                        &key,
                        actor,
                        &actor_eff,
                        actor_at,
                        target,
                        &target_eff,
                        target_at,
                        &mut self.action_rng,
                    )
                    .map_err(|e| match e {
                        ActionError::OutOfRange { range, distance } => {
                            format!("out of reach ({distance} tiles, reach {range})")
                        },
                        ActionError::SelfTarget => "cannot target yourself".to_owned(),
                        ActionError::AlreadyDefeated => "that one is already down".to_owned(),
                        ActionError::NotTargeted(key) => format!("{key} needs no target"),
                        ActionError::UnknownAction(key) => format!("no such action: {key}"),
                        ActionError::CannotAfford(key) => format!("can't afford {key} right now"),
                        ActionError::ScriptFailed(f) => format!("system script failed: {f}"),
                        ActionError::BadDice(expr) => format!("system rolled bad dice: {expr}"),
                    })
            })();

            let label = system
                .actions
                .iter()
                .find(|a| a.key == key)
                .map(|a| a.label.clone())
                .unwrap_or_else(|| key.clone());

            runner.update(|ui| {
                ui.action_intent = None;
                let resolution = match outcome {
                    Ok(r) => r,
                    Err(reason) => {
                        ui.status = reason;
                        return;
                    },
                };

                let mut displaced = Vec::new();
                if let Some((step, tiles)) = resolution.push {
                    if let Some(from) = ui.map.token(target).map(|t| t.at) {
                        let occupied: Vec<TileCoord> = ui.map.tokens.iter().map(|t| t.at).collect();
                        let (w, h) = (ui.map.ground.width(), ui.map.ground.height());
                        let landing = isocosm_core::push_path(from, step, tiles, |at| {
                            at.0 >= 0
                                && at.1 >= 0
                                && (at.0 as u32) < w
                                && (at.1 as u32) < h
                                && !occupied.contains(&at)
                        });
                        if let Some(to) = landing {
                            displaced.push((target, to));
                        }
                    }
                }
                let mut owner_changes = Vec::new();
                let mut recruit_note = "";
                if let Some(recruited) = resolution.recruited {
                    let new_owner = ui.map.token(actor).and_then(|t| t.owner.clone());
                    let current = ui.map.token(recruited).and_then(|t| t.owner.clone());
                    if current == new_owner {
                        recruit_note = " (already at your side)";
                    } else if let Some(owner) = new_owner.clone() {
                        let owned = owner_token_count(ui, &owner);
                        if owned >= ui.party_cap {
                            recruit_note = " but your party is full";
                        } else {
                            owner_changes.push((recruited, Some(owner)));
                            recruit_note = " and it joins you";
                        }
                    } else {
                        owner_changes.push((recruited, None));
                        recruit_note = " and it joins you";
                    }
                }

                let victim = ui
                    .map
                    .token(target)
                    .and_then(|_| ui.map.sheet(target))
                    .and_then(|s| s.text("name").map(str::to_owned))
                    .unwrap_or_else(|| "target".to_owned());
                let down = !resolution.defeated.is_empty();
                ui.status = if resolution.recruited.is_some() {
                    let verb = if owner_changes.is_empty() {
                        "sways"
                    } else {
                        "wins over"
                    };
                    format!(
                        "{} {verb} {victim} ({}){recruit_note}",
                        resolution.attack.by, resolution.attack.total
                    )
                } else if resolution.hit {
                    let dmg = resolution.damage.as_ref().map_or(0, |d| d.total);
                    let felled = if down { " and drops it" } else { "" };
                    format!(
                        "{} hits {victim} ({}) for {dmg}{felled}",
                        resolution.attack.by, resolution.attack.total
                    )
                } else {
                    format!(
                        "{} misses {victim} ({})",
                        resolution.attack.by, resolution.attack.total
                    )
                };

                let event = GameEvent::ActionResolved(ActionResolved {
                    request,
                    actor,
                    target,
                    action_key: key.clone(),
                    label,
                    attack: resolution.attack,
                    hit: resolution.hit,
                    damage: resolution.damage,
                    deltas: resolution.deltas,
                    beats: resolution.beats,
                    defeated: resolution.defeated,
                    displaced,
                    conditions: resolution.conditions,
                    mobility: resolution.mobility,
                    owner_changes,
                    turn_counters: if under_initiative {
                        resolution.turn_counters
                    } else {
                        Vec::new()
                    },
                });
                if ui.net_mode == NetMode::Remote {
                    if let GameEvent::ActionResolved(res) = &event {
                        for (token, owner) in &res.owner_changes {
                            if let Some(t) = ui.map.tokens.iter_mut().find(|t| t.id == *token) {
                                t.owner = owner.clone();
                            }
                        }
                        if !res.owner_changes.is_empty() {
                            ui.recompute_fog();
                            ui.recompute_reach();
                        }
                        for (token, key, delta) in &res.turn_counters {
                            ui.map.bump_turn_counter(*token, key, *delta);
                        }
                    }
                    ui.net_outbox.push(event);
                } else if let GameEvent::ActionResolved(res) = &event {
                    for delta in &res.deltas {
                        ui.map.apply_delta(delta);
                    }
                    for (token, to) in &res.displaced {
                        if let Some(t) = ui.map.tokens.iter_mut().find(|t| t.id == *token) {
                            t.at = *to;
                        }
                    }
                    for token in &res.defeated {
                        ui.map.set_defeated(*token, true);
                    }
                    for (token, name, value) in &res.conditions {
                        ui.map.set_condition(*token, name, *value);
                    }
                    for (token, mobility) in &res.mobility {
                        ui.map.set_mobility(*token, *mobility);
                    }
                    for (token, owner) in &res.owner_changes {
                        if let Some(t) = ui.map.tokens.iter_mut().find(|t| t.id == *token) {
                            t.owner = owner.clone();
                        }
                    }
                    for (token, key, delta) in &res.turn_counters {
                        ui.map.bump_turn_counter(*token, key, *delta);
                    }
                    if !res.conditions.is_empty()
                        || !res.displaced.is_empty()
                        || !res.owner_changes.is_empty()
                    {
                        ui.recompute_fog();
                        ui.recompute_reach();
                    }
                    ui.push_roll(res.attack.clone());
                    if let Some(damage) = &res.damage {
                        ui.push_roll(damage.clone());
                    }
                    let seq = ui.beat_seq.wrapping_add(1);
                    ui.stage_beats(seq, &res.beats);
                }
                ui.sheet_effective = None;
            });
        }
    }
}
