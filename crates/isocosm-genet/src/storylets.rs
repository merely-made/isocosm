use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StoryletInputs {
    Table { world: CampaignWorld, secret_ids: Vec<String> },
    Native { cursor: isocosm_native::founding::NativeCursor,
        content_digest: String, table: Option<String>, secret_ids: Vec<String> },
}

impl App {
    pub(crate) fn refresh_storylet_rows(&mut self, ctx: &mut Ctx<'_>) {
        let secret_ids: Vec<String> = self.campaign.secret_ids().map(str::to_owned).collect();
        if let Some(world) = &ctx.runner.state().native.world {
            let result = (|| {
                let inputs = StoryletInputs::Native { cursor:world.cursor()?,
                    content_digest:world.content_digest()?,table:isonetry::native_table::table_digest(ctx.runner.state().native.table.as_ref()),
                    secret_ids:secret_ids.clone() };
                if self.last_storylet_inputs.as_ref() == Some(&inputs) { return Ok(None); }
                let campaign = world.load(cosmograph::Execution::Grouped)?;
                let reading = campaign.reading();
                let mut offers = campaign.content().storylets.clone();
                if let Some(table) = &ctx.runner.state().native.table {
                    table.validate_history(campaign.table_session())?;
                    let access = cosmograph_overlay::OrdinaryAccess {
                        participant:cosmograph_overlay::ParticipantHandle(table.host_participant),seat:cosmograph_overlay::Seat::Dm,
                        subject:campaign.table_session().sim.plays(table.host_participant).map(cosmograph_overlay::EntityHandle) };
                    for (key,storylet) in isocosm_native::native::pack::active_content(campaign.table_session(),&table.game,access)?.storylets {
                        if offers.get(&key).is_some_and(|existing| existing != &storylet) {
                            return Err(format!("native campaign and pack disagree about storylet {key}"));
                        }
                        offers.insert(key,storylet);
                    }
                }
                let rows = offers.iter().map(|(key, storylet)| {
                    match reading.resolve_storylet(storylet, secret_ids.iter().map(String::as_str)) {
                        Ok(resolved) => StoryletRow { key:key.clone(), entry:storylet.entry.clone(),
                            available:!resolved.effects.iter().any(|effect|matches!(effect,
                                isocosm_campaign::StoryletEffect::LocalMap {..}|isocosm_campaign::StoryletEffect::Item {..})),
                            status:if resolved.effects.iter().any(|effect|matches!(effect,
                                isocosm_campaign::StoryletEffect::LocalMap {..}|isocosm_campaign::StoryletEffect::Item {..})) {
                                "supply complete physical storylet input and use Quote/Apply".into()
                            } else {"ready".into()}, cast:resolved.cast.into_iter().map(|(role, character)| {
                                let name = reading.authored_entity(&character).and_then(|(_, entity)| entity.authored.as_ref())
                                    .map(|fill| fill.name.clone()).unwrap_or(character);
                                (role, name)
                            }).collect() },
                        Err(error) => StoryletRow { key:key.clone(), entry:storylet.entry.clone(),
                            available:false, status:describe_storylet_error(&error), cast:Vec::new() },
                    }
                }).collect();
                Ok::<_, String>(Some((inputs, rows)))
            })();
            match result {
                Ok(Some((inputs, rows))) => {
                    self.last_storylet_inputs = Some(inputs);
                    ctx.runner.update(|ui| {
                        ui.storylets = rows;
                        if ui.storylet_selected >= ui.storylets.len() { ui.storylet_selected = 0; }
                    });
                },
                Ok(None) => {},
                Err(why) => {
                    self.last_storylet_inputs = None;
                    ctx.runner.update(|ui| { ui.storylets.clear(); ui.status = why; });
                },
            }
            return;
        }
        let runner = &*ctx.runner;
        let world = &runner.state().world;
        if matches!(self.last_storylet_inputs.as_ref(), Some(StoryletInputs::Table { world:seen, secret_ids:ids })
            if seen == world && ids == &secret_ids) {
            return;
        }

        let rows = storylet_rows(world, &secret_ids);
        self.last_storylet_inputs = Some(StoryletInputs::Table { world:world.clone(), secret_ids });

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                if ui.storylets != rows {
                    ui.storylets = rows;
                    if ui.storylet_selected >= ui.storylets.len() {
                        ui.storylet_selected = 0;
                    }
                }
            });
        }
    }

    pub(crate) fn pump_storylets(&mut self, ctx: &mut Ctx<'_>) {
        let (open, request, can_edit) = {
            let r = &*ctx.runner;
            let s = r.state();
            (
                s.storylet_open,
                s.storylet_request.clone(),
                s.can_edit_inventory,
            )
        };
        if !can_edit || (!open && request.is_none()) {
            return;
        }

        if open {
            self.refresh_storylet_rows(ctx);
        }

        let Some(key) = request else {
            return;
        };
        let (item_owner, snapshot, any_storylets) = {
            let r = &*ctx.runner;
            let s = r.state();
            let owner = if s.native.world.is_some() { s.selected_token }
                else { s.turns.active().or_else(|| s.map.tokens.first().map(|t| t.id)) };
            (owner, self.snapshot_of(s), s.native.world.is_some() || !s.world.storylets.is_empty())
        };
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.storylet_request = None);
        }
        if !any_storylets {
            return;
        }
        let remote = matches!(Some(ctx.runner.state().net_mode), Some(NetMode::Remote));
        if remote {
            if let Some(net) = self.net.as_mut() {
                let request = net.commit_storylet(key.clone(), item_owner);
                {
                    let runner = &mut *ctx.runner;
                    runner.update(|ui| {
                        ui.status = match request {
                            Some(request) => format!("playing storylet (request {request})"),
                            None => "storylet authority actor stopped".to_owned(),
                        };
                    });
                }
            }
        } else {
            let mut host =
                HostSession::with_history(snapshot, self.campaign.clone(), self.history.clone());
            match host.commit_storylet(&key, item_owner) {
                Ok(_) => {
                    self.campaign = host.campaign().clone();
                    self.history = host.history().clone();
                    self.journal = host.state().journal.clone();
                    let snapshot = host.state().clone();
                    {
                        let runner = &mut *ctx.runner;
                        runner.update(|ui| {
                            ui.apply_snapshot(snapshot);
                            ui.status = format!("played storylet: {key}");
                        });
                    }
                },
                Err(error) => {
                    let runner = &mut *ctx.runner;
                    runner.update(|ui| ui.status = format!("storylet failed: {error}"));
                },
            }
        }
    }

    pub(crate) fn pump_downtime(&mut self, ctx: &mut Ctx<'_>) {
        let ui = ctx.runner.state();
        if !ui.downtime_roll_request && !ui.downtime_commit_request { return; }
        ctx.runner.update(|ui| {
            ui.downtime_roll_request = false;
            ui.downtime_commit_request = false;
            ui.faction_moves.clear();
            ui.status = "advance native downtime with every participant's consent".into();
        });
    }

    pub(crate) fn emit_host_event(&mut self, ctx: &mut Ctx<'_>, event: GameEvent) {
        self.emit_host_events(ctx, vec![event]);
    }

    pub(crate) fn emit_host_events(&mut self, ctx: &mut Ctx<'_>, events: Vec<GameEvent>) {
        if events.is_empty() {
            return;
        }
        let remote = Some(&*ctx.runner)
            .map(|r| r.state().net_mode == NetMode::Remote)
            .unwrap_or(false);
        if remote {
            if let Some(net) = self.net.as_mut() {
                for event in events {
                    net.submit(event);
                }
            }
        } else {
            let snapshot = {
                let r = &*ctx.runner;
                self.snapshot_of(r.state())
            };
            let mut host =
                HostSession::with_history(snapshot, self.campaign.clone(), self.history.clone());
            for event in events {
                let _ = host.local_event(event);
            }
            self.campaign = host.campaign().clone();
            self.history = host.history().clone();
            self.journal = host.state().journal.clone();
            let snapshot = host.state().clone();
            {
                let runner = &mut *ctx.runner;
                runner.update(|ui| ui.apply_snapshot(snapshot));
            }
            self.refresh_source_history(ctx);
        }
    }
}

fn describe_storylet_error(error: &isocosm_campaign::StoryletError) -> String {
    use isocosm_campaign::StoryletError::*;
    match error {
        MissingFactionTag(tag) => format!("needs a faction tagged '{tag}'"),
        MissingHiddenFact(id) => format!("needs the secret '{id}' to be true"),
        MissingWorldLaw(id) => format!("needs the law '{id}'"),
        UncastRole(role) => format!("no character fits the role '{role}'"),
    }
}

fn storylet_rows(world: &CampaignWorld, secret_ids: &[String]) -> Vec<StoryletRow> {
    world
        .storylets
        .iter()
        .map(|(key, storylet)| {
            match world.resolve_storylet(storylet, secret_ids.iter().map(String::as_str)) {
                Ok(resolved) => StoryletRow {
                    key: key.clone(),
                    entry: storylet.entry.clone(),
                    available: true,
                    status: "ready".to_owned(),
                    cast: resolved
                        .cast
                        .into_iter()
                        .map(|(role, character_id)| {
                            let name = world
                                .characters()
                                .get(&character_id)
                                .map(|c| c.name.clone())
                                .unwrap_or(character_id);
                            (role, name)
                        })
                        .collect(),
                },
                Err(error) => StoryletRow {
                    key: key.clone(),
                    entry: storylet.entry.clone(),
                    available: false,
                    status: describe_storylet_error(&error),
                    cast: Vec::new(),
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use isocosm_views::synth_world;

    #[test]
    fn storylet_rows_are_a_function_of_world_and_secrets() {
        let world = synth_world(24, 12);
        let secrets: Vec<String> = vec!["secret4".to_owned()];
        assert_eq!(
            storylet_rows(&world, &secrets),
            storylet_rows(&world, &secrets),
            "unchanged inputs must give unchanged rows, or the refresh gate is unsound"
        );
    }

    #[test]
    fn storylet_rows_track_both_cached_inputs() {
        let world = synth_world(24, 12);
        let none: Vec<String> = Vec::new();
        let base = storylet_rows(&world, &none);

        let with_secret = storylet_rows(&world, &["secret2".to_owned()]);
        assert_ne!(
            base, with_secret,
            "a revealed secret must change the rows, or secret_ids need not be cached"
        );

        let mut thinner = world.clone();
        thinner
            .edit(|e| e.retain(|a| !matches!(a, cosmograph::asserted::Assertion::Character(_))))
            .unwrap();
        assert_ne!(
            base,
            storylet_rows(&thinner, &none),
            "a changed world must change the rows"
        );
    }
}
