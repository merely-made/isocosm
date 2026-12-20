use super::*;

impl System {
    pub fn load(
        id: impl Into<String>,
        name: impl Into<String>,
        fields: Vec<FieldDef>,
        derived: Vec<DerivedDef>,
        actions: Vec<ActionDef>,
        script: &str,
    ) -> Result<Self, String> {
        Self::load_with_limits(id, name, fields, derived, actions, script, RulesLimits::default())
    }

    pub fn load_with_limits(
        id: impl Into<String>,
        name: impl Into<String>,
        fields: Vec<FieldDef>,
        derived: Vec<DerivedDef>,
        actions: Vec<ActionDef>,
        script: &str,
        rules_limits: RulesLimits,
    ) -> Result<Self, String> {
        let mut lua = Lua::core();
        let ex = lua
            .try_enter(|ctx| {
                let closure = Closure::load(ctx, Some("system"), script.as_bytes())?;
                Ok(ctx.stash(Executor::start(ctx, closure.into(), ())))
            })
            .map_err(|e| format!("load system script: {e}"))?;
        drive_rules(&mut lua, &ex, rules_limits).map_err(|e| format!("run system script: {e}"))?;
        lua.try_enter(|ctx| ctx.fetch(&ex).take_result::<()>(ctx)?)
            .map_err(|e| format!("run system script: {e}"))?;
        Ok(Self {
            id: id.into(),
            name: name.into(),
            fields,
            derived,
            actions,
            defeat_func: None,
            speed_func: None,
            sight_func: None,
            nav_func: None,
            toll_func: None,
            encounter_func: None,
            map_read_func: None,
            forage_func: None,
            rules_limits,
            lua,
        })
    }

    pub fn with_rules_limits(mut self, limits: RulesLimits) -> Self {
        self.rules_limits = limits;
        self
    }

    pub fn with_defeat(mut self, func: impl Into<String>) -> Self {
        self.defeat_func = Some(func.into());
        self
    }

    pub fn with_mobility(
        mut self,
        speed_func: impl Into<String>,
        sight_func: impl Into<String>,
    ) -> Self {
        self.speed_func = Some(speed_func.into());
        self.sight_func = Some(sight_func.into());
        self
    }

    pub fn with_nav(mut self, func: impl Into<String>) -> Self {
        self.nav_func = Some(func.into());
        self
    }

    pub fn with_toll(mut self, func: impl Into<String>) -> Self {
        self.toll_func = Some(func.into());
        self
    }

    pub fn with_encounters(mut self, func: impl Into<String>) -> Self {
        self.encounter_func = Some(func.into());
        self
    }

    pub fn with_map_reading(mut self, func: impl Into<String>) -> Self {
        self.map_read_func = Some(func.into());
        self
    }

    pub fn with_foraging(mut self, func: impl Into<String>) -> Self {
        self.forage_func = Some(func.into());
        self
    }

    pub fn read_map(&mut self, reader: &SheetData, rng: &mut Rng) -> bool {
        let Some(func) = self.map_read_func.clone() else {
            return true;
        };
        let (raw, _) = roll("1d20", rng).unwrap_or((0, vec![0]));
        self.call_int_ctx(&func, reader, None, Some(raw as i64))
            .unwrap_or(0)
            != 0
    }

    pub fn resolve_travel(
        &mut self,
        navigator: &SheetData,
        weight: u32,
        pace: i64,
        rng: &mut Rng,
    ) -> TravelResolution {
        let (raw, dice) = roll("1d20", rng).unwrap_or((0, vec![0]));
        let base = ((weight as u64 * pace.max(1) as u64) / 100).max(1);
        let nav_pct = match self.nav_func.clone() {
            Some(func) => self
                .call_int_ctx2(&func, navigator, None, Some(raw as i64), Some(weight as i64))
                .unwrap_or(100),
            None => 100,
        };
        let ticks = ((base * nav_pct.max(0) as u64) / 100).max(1);
        let exhaustion = match self.toll_func.clone() {
            Some(func) => self
                .call_int_ctx(&func, navigator, None, Some(ticks as i64))
                .unwrap_or(0)
                .max(0),
            None => 0,
        };
        let encounter = match self.encounter_func.clone() {
            Some(func) => {
                let (peril_roll, _) = roll("1d20", rng).unwrap_or((0, vec![0]));
                self.call_int_ctx2(&func, navigator, None, Some(peril_roll as i64), Some(ticks as i64))
                    .unwrap_or(0)
                    != 0
            }
            None => false,
        };
        let forage = match self.forage_func.clone() {
            Some(func) => {
                let (forage_roll, _) = roll("1d20", rng).unwrap_or((0, vec![0]));
                self.call_int_ctx(&func, navigator, None, Some(forage_roll as i64))
                    .unwrap_or(0)
                    .max(0)
            }
            None => 0,
        };
        TravelResolution {
            roll: RollRecord {
                by: navigator.text("name").unwrap_or("party").to_owned(),
                expr: "1d20".to_owned(),
                dice,
                total: raw,
            },
            ticks,
            lost: nav_pct > 100,
            exhaustion,
            encounter,
            forage,
        }
    }

    pub fn mobility_for(
        &mut self,
        conditioned: &SheetData,
        any_condition: bool,
    ) -> Option<(u32, u32)> {
        if !any_condition {
            return None;
        }
        let (speed_func, sight_func) =
            (self.speed_func.clone()?, self.sight_func.clone()?);
        let speed = self.call_int(&speed_func, conditioned)?.max(0) as u32;
        let sight = self.call_int(&sight_func, conditioned)?.max(0) as u32;
        Some((speed, sight))
    }

    pub fn is_defeated(&mut self, sheet: &SheetData) -> bool {
        let Some(func) = self.defeat_func.clone() else {
            return false;
        };
        self.call_int(&func, sheet).is_some_and(|v| v != 0)
    }

    pub fn default_sheet(&self) -> SheetData {
        let mut sheet = SheetData::new(&self.id);
        for f in &self.fields {
            sheet.fields.insert(f.key.clone(), f.default.clone());
        }
        sheet
    }

    pub fn effective_sheet(&self, sheet: &SheetData, inventory: Option<&Inventory>) -> SheetData {
        let mut effective = sheet.clone();
        let Some(inventory) = inventory else {
            return effective;
        };
        for item_id in inventory.equipped.values() {
            let Some(item) = inventory.items.get(item_id) else {
                continue;
            };
            for modifier in &item.modifiers {
                for (key, bonus) in &modifier.stats {
                    match effective.fields.get_mut(key) {
                        Some(FieldValue::Int(value)) => *value += bonus,
                        None => {
                            effective
                                .fields
                                .insert(key.clone(), FieldValue::Int(*bonus));
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        effective
    }

    pub fn effective_map_sheet(&self, map: &isocosm_core::MapDocument, token: TokenId,
        sheet: &SheetData, inventory: Option<&Inventory>) -> Result<SheetData, String> {
        let equipped = self.effective_sheet(sheet, inventory);
        crate::active_effects::project_sheet(map, token, inventory, &equipped)
    }

    pub(crate) fn call_int(&mut self, func: &str, sheet: &SheetData) -> Option<i64> {
        self.call_int_ctx(func, sheet, None, None)
    }

    pub(crate) fn call_int_ctx(
        &mut self,
        func: &str,
        sheet: &SheetData,
        target: Option<&SheetData>,
        extra: Option<i64>,
    ) -> Option<i64> {
        self.call_int_ctx2(func, sheet, target, extra, None)
    }

    pub(crate) fn call_int_ctx2(
        &mut self,
        func: &str,
        sheet: &SheetData,
        target: Option<&SheetData>,
        extra: Option<i64>,
        extra2: Option<i64>,
    ) -> Option<i64> {
        let func = func.to_owned();
        let own = |s: &SheetData| -> Vec<(String, FieldValue)> {
            s.fields.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
        };
        let fields = own(sheet);
        let target_fields = target.map(own);
        let ex = self
            .lua
            .try_enter(move |ctx| {
                let build = |fields: &[(String, FieldValue)]| -> Result<Table<'_>, didgeridoo::Error<'_>> {
                    let table = Table::new(&ctx);
                    for (k, v) in fields {
                        let key = didgeridoo::String::from_slice(&ctx, k.as_bytes());
                        match v {
                            FieldValue::Int(n) => table.set(ctx, key, *n)?,
                            FieldValue::Bool(b) => table.set(ctx, key, *b)?,
                            FieldValue::Text(s) => {
                                let ls = didgeridoo::String::from_slice(&ctx, s.as_bytes());
                                table.set(ctx, key, ls)?
                            }
                            FieldValue::Float(f) => table.set(ctx, key, *f)?,
                            FieldValue::List(_) | FieldValue::Map(_) => Value::Nil,
                        };
                    }
                    Ok(table)
                };
                let table = build(&fields)?;
                let t = match &target_fields {
                    Some(f) => Value::Table(build(f)?),
                    None => Value::Nil,
                };
                let n = match extra {
                    Some(n) => Value::Integer(n),
                    None => Value::Nil,
                };
                let m = match extra2 {
                    Some(m) => Value::Integer(m),
                    None => Value::Nil,
                };
                let fname = didgeridoo::String::from_slice(&ctx, func.as_bytes());
                let f = ctx.globals().get_value(ctx, fname);
                let Value::Function(f) = f else {
                    return Err("not a function".into_value(ctx).into());
                };
                Ok(ctx.stash(Executor::start(ctx, f, (table, t, n, m))))
            })
            .ok()?;
        drive_rules(&mut self.lua, &ex, self.rules_limits).ok()?;
        self.lua
            .try_enter(|ctx| ctx.fetch(&ex).take_result::<i64>(ctx)?)
            .ok()
    }

}

fn drive_rules(
    lua: &mut Lua,
    executor: &StashedExecutor,
    limits: RulesLimits,
) -> Result<u64, didgeridoo::DriveError> {
    didgeridoo::drive(
        lua,
        executor,
        didgeridoo::DriveLimits {
            max_ops: Some(limits.fuel),
            max_heap_bytes: limits.max_heap_bytes,
        },
    )
}
