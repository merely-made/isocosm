use super::*;

impl App {
    fn refuse_unbound_native_geography(&mut self, ctx: &mut Ctx<'_>) -> bool {
        let ui = ctx.runner.state();
        if ui.native.world.is_none() { return false; }
        let pending = ui.overmap_travel_request.is_some() || ui.overmap_read_request
            || ui.overmap_pace_request.is_some() || ui.overmap_stance_request.is_some();
        if pending {
            ctx.runner.update(|ui| {
                ui.overmap_travel_request = None;
                ui.overmap_read_request = false;
                ui.overmap_pace_request = None;
                ui.overmap_stance_request = None;
                ui.status = "collective native travel and exploration need their own admitted policy".into();
            });
        }
        true
    }

    pub(crate) fn pump_overmap(&mut self, ctx: &mut Ctx<'_>) {
        if self.refuse_unbound_native_geography(ctx) { return; }
        let (request, remote) = {
            let r = &*ctx.runner;
            let s = r.state();
            (
                s.overmap_travel_request.clone(),
                s.net_mode == NetMode::Remote,
            )
        };
        let Some(to) = request else {
            return;
        };
        let world = {
            let r = &*ctx.runner;
            r.state().world.clone()
        };
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.overmap_travel_request = None);
        }
        if remote && !self.net_is_host {
            {
                let runner = &mut *ctx.runner;
                runner.update(|ui| ui.status = "the DM guides the party".to_owned());
            }
            return;
        }
        let party = ctx
            .runner
            .state()
            .viewer
            .clone()
            .unwrap_or_else(|| "dm".to_owned());
        let from = world.party_at(&party).map(str::to_owned);

        let event = match from {
            None => GameEvent::World(WorldEvent::PartyMoved {
                party: party.clone(),
                node: to.clone(),
            }),
            Some(here) if here == to => return,
            Some(here) => {
                let Some((_, weight)) = world.overmap().route(&here, &to) else {
                    {
                        let runner = &mut *ctx.runner;
                        runner.update(|ui| ui.status = format!("no route to {to}"));
                    }
                    return;
                };
                let pace = world.pace(&party);
                let (nav_sheet, stance) = {
                    let s = ctx.runner.state();
                    let tok = s
                        .map
                        .tokens
                        .iter()
                        .find(|t| t.owner.as_deref() == Some(party.as_str()));
                    (
                        tok.and_then(|t| s.map.sheet(t.id).cloned()),
                        tok.and_then(|t| s.map.stance(t.id).map(str::to_owned)),
                    )
                };
                let Some(system) = self.system.as_mut() else {
                    return;
                };
                let mut nav = nav_sheet.unwrap_or_else(|| system.default_sheet());
                if let Some(stance) = stance {
                    nav.set_text("stance", stance);
                }
                let res = system.resolve_travel(&nav, weight as u32, pace, &mut self.action_rng);
                let (ticks, lost, exhaustion, encounter, forage) = (
                    res.ticks,
                    res.lost,
                    res.exhaustion,
                    res.encounter,
                    res.forage,
                );
                {
                    let runner = &mut *ctx.runner;
                    runner.update(|ui| {
                        ui.status = if lost {
                            format!("lost the way to {to} ({ticks})")
                        } else {
                            format!("travelled to {to} ({ticks})")
                        };
                    });
                }
                GameEvent::TravelResolved {
                    party: party.clone(),
                    to: to.clone(),
                    ticks,
                    roll: res.roll,
                    lost,
                    exhaustion,
                    encounter,
                    forage,
                }
            },
        };

        self.emit_host_event(ctx, event);
    }

    pub(crate) fn pump_overmap_orders(&mut self, ctx: &mut Ctx<'_>) {
        if self.refuse_unbound_native_geography(ctx) { return; }
        let (pace_req, stance_req, remote) = {
            let r = &*ctx.runner;
            let s = r.state();
            (
                s.overmap_pace_request,
                s.overmap_stance_request.clone(),
                s.net_mode == NetMode::Remote,
            )
        };
        if pace_req.is_none() && stance_req.is_none() {
            return;
        }
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                ui.overmap_pace_request = None;
                ui.overmap_stance_request = None;
            });
        }
        if remote && !self.net_is_host {
            return;
        }
        let party = ctx
            .runner
            .state()
            .viewer
            .clone()
            .unwrap_or_else(|| "dm".to_owned());
        if let Some(pace) = pace_req {
            self.emit_host_event(
                ctx,
                GameEvent::World(WorldEvent::PartyPaceSet {
                    party: party.clone(),
                    pace,
                }),
            );
        }
        if let Some(stance) = stance_req {
            let nav = (Some(&*ctx.runner)).and_then(|r| {
                r.state()
                    .map
                    .tokens
                    .iter()
                    .find(|t| t.owner.as_deref() == Some(party.as_str()))
                    .map(|t| t.id)
            });
            if let Some(token) = nav {
                self.emit_host_event(ctx, GameEvent::StanceSet { token, stance });
            }
        }
    }

    pub(crate) fn pump_overmap_read(&mut self, ctx: &mut Ctx<'_>) {
        if self.refuse_unbound_native_geography(ctx) { return; }
        let (read_req, remote) = {
            let r = &*ctx.runner;
            let s = r.state();
            (s.overmap_read_request, s.net_mode == NetMode::Remote)
        };
        if !read_req {
            return;
        }
        let world = {
            let r = &*ctx.runner;
            r.state().world.clone()
        };
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.overmap_read_request = false);
        }
        if remote && !self.net_is_host {
            return;
        }
        let party = ctx
            .runner
            .state()
            .viewer
            .clone()
            .unwrap_or_else(|| "dm".to_owned());
        let reader = (Some(&*ctx.runner)).and_then(|r| {
            let s = r.state();
            s.map
                .tokens
                .iter()
                .find(|t| t.owner.as_deref() == Some(party.as_str()))
                .and_then(|t| s.map.sheet(t.id).cloned())
        });
        let can_read = {
            let Some(system) = self.system.as_mut() else {
                return;
            };
            let reader = reader.unwrap_or_else(|| system.default_sheet());
            system.read_map(&reader, &mut self.action_rng)
        };
        if !can_read {
            {
                let runner = &mut *ctx.runner;
                runner.update(|ui| ui.status = "you cannot make sense of the map".to_owned());
            }
            return;
        }
        let known: std::collections::BTreeSet<String> =
            world.party_known.get(&party).cloned().unwrap_or_default();
        let full = world.overmap();
        let mut reveal: Vec<String> = Vec::new();
        let push = |node: &str, reveal: &mut Vec<String>| {
            if !known.contains(node) && !reveal.iter().any(|r| r == node) {
                reveal.push(node.to_owned());
            }
        };
        for node in &known {
            for (neighbour, _) in full.neighbours(node) {
                push(neighbour, &mut reveal);
            }
        }
        {
            let runner = &*ctx.runner;
            let s = runner.state();
            for token in s
                .map
                .tokens
                .iter()
                .filter(|t| t.owner.as_deref() == Some(party.as_str()))
            {
                if let Some(inventory) = s.inventories.get(&token.id) {
                    for node in inventory.revealed_places() {
                        push(node, &mut reveal);
                    }
                }
            }
        }
        if reveal.is_empty() {
            {
                let runner = &mut *ctx.runner;
                runner.update(|ui| ui.status = "the map shows nothing you do not know".to_owned());
            }
            return;
        }
        let count = reveal.len();
        self.emit_host_events(
            ctx,
            reveal
                .into_iter()
                .map(|node| {
                    GameEvent::World(WorldEvent::NodeRevealed {
                        party: party.clone(),
                        node,
                    })
                })
                .collect(),
        );
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.status = format!("read the map: {count} place(s) revealed"));
        }
    }
}
