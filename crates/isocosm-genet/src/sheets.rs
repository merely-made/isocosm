use super::*;

impl App {
    pub(crate) fn pump_sheets(&mut self, ctx: &mut Ctx<'_>) {
        if self.system.is_none() {
            let runner = &mut *ctx.runner;
            if runner.state().character_create_request.is_some() {
                runner.update(|ui| {
                    ui.character_create_request = None;
                    ui.status = "no game system loaded for character creation".to_owned();
                });
            }
            return;
        }
        let (
            bind,
            character_create,
            edit,
            action,
            inventory_request,
            open,
            intent,
            spawn_sheet,
            clear_condition,
        ) = {
            let r = &*ctx.runner;
            let s = r.state();
            (
                s.bind_sheet_request,
                s.character_create_request.clone(),
                s.sheet_edit.clone(),
                s.sheet_action.clone(),
                s.inventory_request.clone(),
                s.open_sheet,
                s.action_intent.clone(),
                s.spawn_sheet_request.clone(),
                s.clear_condition_request.clone(),
            )
        };
        let open_changed = open != self.last_sheet_open;
        let effective_missing = Some(&*ctx.runner)
            .is_some_and(|runner| open.is_some() && runner.state().sheet_effective.is_none());
        if bind.is_none()
            && character_create.is_none()
            && edit.is_none()
            && action.is_none()
            && inventory_request.is_none()
            && intent.is_none()
            && spawn_sheet.is_none()
            && clear_condition.is_none()
            && !open_changed
            && !effective_missing
        {
            return;
        }
        self.last_sheet_open = open;
        let system = self.system.as_mut().expect("system present");
        let runner = &mut *ctx.runner;

        if let Some(tok) = bind {
            let sheet = system.default_sheet();
            runner.update(|ui| {
                ui.bind_sheet_request = None;
                ui.map.set_sheet(tok, sheet.clone());
                if ui.net_mode == NetMode::Remote {
                    ui.net_outbox.push(GameEvent::SheetSet {
                        token: tok,
                        sheet: sheet.clone(),
                    });
                }
            });
        }

        if let Some(request) = character_create {
            if !runner.state().can_edit_inventory {
                runner.update(|ui| {
                    ui.character_create_request = None;
                    ui.status = "character creation requires the host".to_owned();
                });
                return;
            }
            let token = &request.token;
            let placement_is_live = {
                let ui = runner.state();
                ui.character_spawn_tile_available(token.at)
                    && !ui.map.tokens.iter().any(|existing| existing.id == token.id)
            };
            if !placement_is_live {
                runner.update(|ui| {
                    ui.character_create_request = None;
                    ui.status = "character placement is no longer available".to_owned();
                });
                return;
            }
            let mut sheet = system.default_sheet();
            sheet.set_text("name", request.name.clone());
            runner.update(|ui| {
                ui.character_create_request = None;
                if ui.net_mode == NetMode::Remote {
                    ui.net_outbox.push(GameEvent::CharacterCreated {
                        token: request.token.clone(),
                        sheet: sheet.clone(),
                    });
                    if !request.appearance.is_empty() {
                        ui.net_outbox.push(GameEvent::AppearanceSet {
                            token: request.token.id,
                            sprite: request.token.sprite.clone(),
                            appearance: request.appearance.clone(),
                        });
                    }
                } else {
                    apply(
                        &mut ui.map,
                        &SessionEvent::TokenPlaced(request.token.clone()),
                    )
                    .expect("prevalidated character placement applies");
                    ui.map.set_sheet(request.token.id, sheet.clone());
                    ui.map
                        .set_appearance(
                            request.token.id,
                            &request.token.sprite,
                            request.appearance.clone(),
                        )
                        .expect("the token was just placed");
                    ui.recompute_fog();
                    ui.recompute_reach();
                }
                ui.selected_token = Some(request.token.id);
                ui.mode = EditMode::Select;
                if ui.net_mode != NetMode::Remote {
                    ui.recompute_reach();
                }
                ui.open_sheet = Some(request.token.id);
                ui.sheet_effective = None;
                ui.status = format!("created {}", request.name);
            });
        }

        if let Some((tok, key, delta)) = edit {
            let mut updated = None;
            runner.update(|ui| {
                ui.sheet_edit = None;
                if let Some(sheet) = ui.map.sheets.get_mut(&tok) {
                    let cur = sheet.int(&key).unwrap_or(0);
                    sheet.set_int(&key, (cur + delta).max(0));
                    updated = Some(sheet.clone());
                }
            });
            if let Some(sheet) = updated {
                runner.update(|ui| {
                    if ui.net_mode == NetMode::Remote {
                        ui.net_outbox
                            .push(GameEvent::SheetSet { token: tok, sheet });
                    }
                });
            }
        }

        if let Some(request) = inventory_request {
            let mut event = None;
            runner.update(|ui| {
                ui.inventory_request = None;
                match request {
                    InventoryRequest::AddCompendiumItem {
                        token,
                        template,
                        name,
                        category,
                    } => {
                        if ui.map.token(token).is_none() {
                            ui.status = "cannot add item to a missing token".to_owned();
                            return;
                        }
                        let inventory = ui.inventories.entry(token).or_default();
                        let mut ordinal = inventory.items.len();
                        let id = loop {
                            let id = ItemId::new(format!("token-{}.item-{ordinal}", token.0));
                            if !inventory.items.contains_key(&id) {
                                break id;
                            }
                            ordinal += 1;
                        };
                        let appearance_layers = if category == "Weapon" {
                            vec![format!("weapon:{template}")]
                        } else {
                            Vec::new()
                        };
                        let item = ItemInstance {
                            id,
                            template: format!("srd5e:{template}"),
                            name: name.clone(),
                            quantity: 1,
                            tags: vec![category.to_lowercase()],
                            modifiers: Vec::new(),
                            appearance_layers,
                            material: None,
                            make: None,
                            condition: None,
                        };
                        if inventory.insert(item).is_ok() {
                            event = Some(GameEvent::InventorySet {
                                token,
                                inventory: inventory.clone(),
                            });
                            ui.status = format!("added {name}");
                        }
                    },
                    InventoryRequest::Equip { token, slot, item } => {
                        if let Some(inventory) = ui.inventories.get_mut(&token) {
                            if inventory.equip(slot, item).is_ok() {
                                event = Some(GameEvent::InventorySet {
                                    token,
                                    inventory: inventory.clone(),
                                });
                                ui.status = "equipped item".to_owned();
                            }
                        }
                    },
                    InventoryRequest::Unequip { token, slot } => {
                        if let Some(inventory) = ui.inventories.get_mut(&token) {
                            inventory.equipped.remove(&slot);
                            event = Some(GameEvent::InventorySet {
                                token,
                                inventory: inventory.clone(),
                            });
                            ui.status = "unequipped item".to_owned();
                        }
                    },
                    InventoryRequest::Transfer { from, to, item } => {
                        let destination_has_item = ui
                            .inventories
                            .get(&to)
                            .is_some_and(|inventory| inventory.items.contains_key(&item));
                        if !destination_has_item {
                            let moved = ui
                                .inventories
                                .get_mut(&from)
                                .and_then(|inventory| inventory.take(&item).ok());
                            if let Some(moved) = moved {
                                if ui.inventories.entry(to).or_default().insert(moved).is_ok() {
                                    event = Some(GameEvent::ItemTransfer { from, to, item });
                                    ui.status = "transferred item".to_owned();
                                }
                            }
                        }
                    },
                }
                ui.sheet_effective = None;
            });
            if let Some(event) = event {
                runner.update(|ui| {
                    if ui.net_mode == NetMode::Remote {
                        ui.net_outbox.push(event);
                    }
                });
            }
        }

        if let Some((tok, key)) = action {
            let (sheet, inventory) = {
                let state = runner.state();
                (
                    state.map.sheet(tok).cloned(),
                    state.native.table_inventory(state.inventories.get(&tok)),
                )
            };
            if let Some(sheet) = sheet {
                let inventory = match inventory {
                    Ok(inventory) => inventory,
                    Err(why) => { runner.update(|ui| ui.status = why); return; },
                };
                let effective = match system.effective_map_sheet(&runner.state().map, tok, &sheet, inventory.as_ref()) {
                    Ok(sheet) => sheet,
                    Err(why) => { runner.update(|ui| ui.status = why); return; },
                };
                if let Some(expr) = system.action_expr(&key, &effective) {
                    let by = sheet.text("name").unwrap_or("?").to_owned();
                    let label = system
                        .actions
                        .iter()
                        .find(|a| a.key == key)
                        .map(|a| a.label.clone())
                        .unwrap_or(key);
                    runner.update(|ui| {
                        ui.sheet_action = None;
                        ui.roll_labeled(&by, &label, &expr);
                    });
                }
            }
        }

        if let Some((token, key)) = spawn_sheet {
            let sheet = srd_bestiary()
                .iter()
                .find(|m| m.key == key)
                .map(monster_sheet);
            runner.update(|ui| {
                ui.spawn_sheet_request = None;
                let Some(sheet) = sheet else {
                    ui.status = format!("no stat block for {key}");
                    return;
                };
                ui.map.set_sheet(token, sheet.clone());
                if ui.net_mode == NetMode::Remote {
                    ui.net_outbox.push(GameEvent::SheetSet { token, sheet });
                }
            });
        }

        if let Some((token, name)) = clear_condition {
            let (sheet, remaining) = {
                let s = runner.state();
                let mut set = s.map.conditions.get(&token).cloned().unwrap_or_default();
                set.remove(&name);
                (s.map.sheet(token).cloned(), set)
            };
            let mobility = match (&sheet, remaining.is_empty()) {
                (_, true) => None,
                (Some(sheet), false) => {
                    let conditioned = sheet_with_conditions(sheet, remaining.iter());
                    system.mobility_for(&conditioned, true)
                },
                (None, false) => None,
            };
            runner.update(|ui| {
                ui.clear_condition_request = None;
                let event = GameEvent::ConditionSet {
                    token,
                    condition: name.clone(),
                    value: 0,
                    mobility,
                };
                if ui.net_mode == NetMode::Remote {
                    ui.net_outbox.push(event);
                } else {
                    ui.map.set_condition(token, &name, 0);
                    ui.map.set_mobility(token, mobility);
                    ui.recompute_fog();
                    ui.recompute_reach();
                    ui.status = format!("cleared {name}");
                }
            });
        }

        let mut intent = intent;
        if let Some((actor, target, key)) = intent.clone() {
            if self.net.is_some() && !self.net_is_host {
                if let Some(net) = self.net.as_ref() {
                    net.submit_action(ActionIntent::new(actor, target, key));
                }
                runner.update(|ui| {
                    ui.action_intent = None;
                    ui.status = "asking the host...".to_owned();
                });
                intent = None;
            }
        }

        let own = intent.map(|(actor, target, key)| {
            self.own_requests += 1;
            (RequestId::host(self.own_requests), actor, target, key)
        });

        let mut queued: Vec<(RequestId, TokenId, TokenId, String)> = Vec::new();
        if self.net_is_host {
            if let Some(net) = self.net.as_mut() {
                queued = net
                    .take_action_intents()
                    .into_iter()
                    .map(|i| (i.request, i.actor, i.target, i.action_key))
                    .collect();
            }
        }
        for pending in own.into_iter().chain(queued) {
            self.adjudicate(ctx, pending);
        }

        let open = ctx.runner.state().open_sheet;
        let Some(system) = self.system.as_mut() else {
            return;
        };
        let runner = &mut *ctx.runner;
        if let Some(tok) = open {
            let (sheet, inventory) = {
                let state = runner.state();
                (
                    state.map.sheet(tok).cloned(),
                    state.native.table_inventory(state.inventories.get(&tok)),
                )
            };
            if let Some(sheet) = sheet {
                let inventory = match inventory {
                    Ok(inventory) => inventory,
                    Err(why) => { runner.update(|ui| { ui.sheet_effective = None; ui.sheet_derived.clear(); ui.status = why; }); return; },
                };
                let effective = match system.effective_map_sheet(&runner.state().map, tok, &sheet, inventory.as_ref()) {
                    Ok(sheet) => sheet,
                    Err(why) => { runner.update(|ui| { ui.sheet_effective = None; ui.sheet_derived.clear(); ui.status = why; }); return; },
                };
                let derived = system.derived(&effective);
                runner.update(|ui| {
                    ui.sheet_effective = Some(effective);
                    ui.sheet_derived = derived;
                });
            }
        }
    }
}
