use super::*;

impl System {
    pub fn derived(&mut self, sheet: &SheetData) -> BTreeMap<String, i64> {
        let defs: Vec<(String, String)> = self
            .derived
            .iter()
            .map(|d| (d.key.clone(), d.func.clone()))
            .collect();
        let mut out = BTreeMap::new();
        for (key, func) in defs {
            if let Some(v) = self.call_int(&func, sheet) {
                out.insert(key, v);
            }
        }
        out
    }

    pub fn action_expr(&mut self, action_key: &str, sheet: &SheetData) -> Option<String> {
        let (base, func) = self
            .actions
            .iter()
            .find(|a| a.key == action_key)
            .map(|a| (a.base.clone(), a.func.clone()))?;
        let bonus = self.call_int(&func, sheet)?;
        Some(format!("{base}{bonus:+}"))
    }

    pub fn is_targeted(&self, action_key: &str) -> bool {
        self.actions
            .iter()
            .any(|a| a.key == action_key && a.target.is_some())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn resolve_action(
        &mut self,
        action_key: &str,
        actor: TokenId,
        actor_sheet: &SheetData,
        actor_at: TileCoord,
        target: TokenId,
        target_sheet: &SheetData,
        target_at: TileCoord,
        rng: &mut Rng,
    ) -> Result<Resolution, ActionError> {
        let distance = isocosm_core::distance(actor_at, target_at);
        if actor == target {
            return Err(ActionError::SelfTarget);
        }
        if self.is_defeated(target_sheet) {
            return Err(ActionError::AlreadyDefeated);
        }
        let Some(def) = self.actions.iter().find(|a| a.key == action_key) else {
            return Err(ActionError::UnknownAction(action_key.to_owned()));
        };
        let Some(spec) = def.target.as_ref() else {
            return Err(ActionError::NotTargeted(action_key.to_owned()));
        };
        let range = if actor_sheet.text("effect_weapon_action") == Some(action_key) {
            actor_sheet.int("effect_reach_tiles").and_then(|r| u32::try_from(r).ok()).unwrap_or(spec.range)
        } else { spec.range };
        if distance > range {
            return Err(ActionError::OutOfRange {
                range,
                distance,
            });
        }
        let (base, func) = (def.base.clone(), def.func.clone());
        let spec = TargetSpec {
            range: spec.range,
            hit_func: spec.hit_func.clone(),
            damage: spec.damage.clone(),
            damage_func: spec.damage_func.clone(),
            damage_mult_func: spec.damage_mult_func.clone(),
            damage_dice_mult_func: spec.damage_dice_mult_func.clone(),
            damage_field: spec.damage_field.clone(),
            actor_beat: spec.actor_beat.clone(),
            hit_beat: spec.hit_beat.clone(),
            miss_beat: spec.miss_beat.clone(),
            fall_beat: spec.fall_beat.clone(),
            stagger_func: spec.stagger_func.clone(),
            stagger_beat: spec.stagger_beat.clone(),
            push_func: spec.push_func.clone(),
            push_beat: spec.push_beat.clone(),
            condition_on_hit: spec.condition_on_hit.clone(),
            condition_value_func: spec.condition_value_func.clone(),
            recruit_on_hit: spec.recruit_on_hit,
            afford_func: spec.afford_func.clone(),
            turn_effect: spec.turn_effect.clone(),
            world_on_hit: spec.world_on_hit.clone(),
            world_func: spec.world_func.clone(),
        };
        let by = actor_sheet.text("name").unwrap_or("?").to_owned();

        if let Some(afford) = spec.afford_func.clone() {
            let ok = self
                .call_int(&afford, actor_sheet)
                .ok_or_else(|| ActionError::ScriptFailed(afford.clone()))?
                != 0;
            if !ok {
                return Err(ActionError::CannotAfford(action_key.to_owned()));
            }
        }

        let bonus = self
            .call_int(&func, actor_sheet)
            .ok_or_else(|| ActionError::ScriptFailed(func.clone()))?;
        let (raw, dice) = roll(&base, rng).ok_or_else(|| ActionError::BadDice(base.clone()))?;
        let total = raw + bonus as i32;
        let attack = RollRecord {
            by: by.clone(),
            expr: format!("{base}{bonus:+}"),
            dice,
            total,
        };

        let natural = (attack.dice.len() == 1).then(|| attack.dice[0] as i64);
        let degree = self
            .call_int_ctx2(
                &spec.hit_func,
                actor_sheet,
                Some(target_sheet),
                Some(total as i64),
                natural,
            )
            .ok_or_else(|| ActionError::ScriptFailed(spec.hit_func.clone()))?;
        let hit = degree >= 1;

        let mut damage = None;
        let mut deltas = Vec::new();
        if hit {
            let dmg_bonus = self
                .call_int_ctx(&spec.damage_func, actor_sheet, Some(target_sheet), None)
                .ok_or_else(|| ActionError::ScriptFailed(spec.damage_func.clone()))?;
            let (expression, effect_bonus, floor) = crate::active_effects::damage_expression(action_key, actor_sheet, &spec.damage)
                .map_err(ActionError::BadDice)?;
            let dmg_bonus = dmg_bonus.checked_add(effect_bonus).ok_or_else(|| ActionError::BadDice("damage bonus overflow".into()))?;
            let dice_mult=match spec.damage_dice_mult_func.as_ref() {
                Some(func)=>self.call_int_ctx(func,actor_sheet,Some(target_sheet),Some(degree))
                    .and_then(|n|u32::try_from(n).ok()).ok_or_else(||ActionError::ScriptFailed(func.clone()))?,
                None=>1,
            };
            let (dmg_raw, dmg_dice) = isocosm_core::roll_scaled_dice(&expression,dice_mult,rng)
                .ok_or_else(|| ActionError::BadDice(expression.clone()))?;
            let expression=if dice_mult==1 {expression} else {format!("dice x{dice_mult} ({expression})")};
            let mult = match spec.damage_mult_func.as_ref() {
                Some(func) => self
                    .call_int_ctx(func, actor_sheet, Some(target_sheet), Some(degree))
                    .ok_or_else(|| ActionError::ScriptFailed(func.clone()))?,
                None => 100,
            };
            let dmg_total = (dmg_raw + dmg_bonus as i32).max(floor);
            let dmg_total = ((dmg_total as i64 * mult.max(0)) / 100) as i32;
            damage = Some(RollRecord {
                by,
                expr: if mult == 100 {
                    format!("{expression}{dmg_bonus:+}")
                } else {
                    format!("({expression}{dmg_bonus:+}) x{mult}%")
                },
                dice: dmg_dice,
                total: dmg_total,
            });
            if dmg_total > 0 {
                deltas.push(SheetDelta {
                    token: target,
                    key: spec.damage_field.clone(),
                    add: -(dmg_total as i64),
                });
            }
        }

        let mut defeated = Vec::new();
        if hit {
            let mut after = target_sheet.clone();
            for delta in deltas.iter().filter(|d| d.token == target) {
                after.add_int(&delta.key, delta.add);
            }
            if self.is_defeated(&after) {
                defeated.push(target);
            }
        }

        let dealt = damage.as_ref().map_or(0, |d| d.total) as i64;
        let step = isocosm_core::away(actor_at, target_at);
        let push_tiles = match (&spec.push_func, hit) {
            (Some(func), true) => self
                .call_int_ctx(func, actor_sheet, Some(target_sheet), Some(dealt))
                .ok_or_else(|| ActionError::ScriptFailed(func.clone()))?
                .max(0) as u32,
            _ => 0,
        };
        let staggered = match (&spec.stagger_func, hit) {
            (Some(func), true) => {
                self.call_int_ctx(func, actor_sheet, Some(target_sheet), Some(dealt))
                    .ok_or_else(|| ActionError::ScriptFailed(func.clone()))?
                    != 0
            }
            _ => false,
        };

        let dir = isocosm_core::compass(step);
        let suffix = |base: &str| match dir {
            Some(d) => format!("{base}-{d}"),
            None => base.to_owned(),
        };
        let victim_beat = if !defeated.is_empty() {
            spec.fall_beat.clone()
        } else if push_tiles > 0 {
            suffix(&spec.push_beat)
        } else if staggered {
            suffix(&spec.stagger_beat)
        } else if hit {
            spec.hit_beat.clone()
        } else {
            spec.miss_beat.clone()
        };
        let beats = vec![
            Beat::new(actor, spec.actor_beat.clone()),
            Beat::new(target, victim_beat),
        ];

        let mut conditions = Vec::new();
        let mut mobility = Vec::new();
        if hit && defeated.is_empty() {
            if let Some(name) = spec.condition_on_hit.clone() {
                let value = match spec.condition_value_func.as_ref() {
                    Some(f) => self
                        .call_int_ctx(f, actor_sheet, Some(target_sheet), Some(degree))
                        .unwrap_or(0),
                    None => 1,
                };
                let current = match target_sheet.fields.get(&name) {
                    Some(FieldValue::Int(n)) => *n,
                    _ => 0,
                };
                if value > current {
                    conditions.push((target, name.clone(), value));
                    let conditioned =
                        sheet_with_conditions(target_sheet, std::iter::once((&name, &value)));
                    mobility.push((target, self.mobility_for(&conditioned, true)));
                }
            }
        }

        let recruited = if hit && defeated.is_empty() && spec.recruit_on_hit {
            Some(target)
        } else {
            None
        };

        let turn_counters: Vec<(TokenId, String, i64)> = spec
            .turn_effect
            .iter()
            .map(|(key, delta)| (actor, key.clone(), *delta))
            .collect();

        let world = match &spec.world_on_hit {
            Some(record) => {
                let emits = match spec.world_func.as_ref() {
                    Some(f) => {
                        self.call_int_ctx(f, actor_sheet, Some(target_sheet), Some(degree))
                            .ok_or_else(|| ActionError::ScriptFailed(f.clone()))?
                            != 0
                    },
                    None => hit,
                };
                emits
                    .then(|| crate::world_effects::Emission {
                        record: record.clone(),
                        damage: u64::try_from(dealt).unwrap_or(0),
                    })
                    .into_iter()
                    .collect()
            },
            None => Vec::new(),
        };

        Ok(Resolution {
            attack,
            degree,
            hit,
            damage,
            deltas,
            beats,
            defeated,
            push: (push_tiles > 0).then_some((step, push_tiles)),
            conditions,
            mobility,
            recruited,
            turn_counters,
            world,
        })
    }
}
