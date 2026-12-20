use super::*;

impl App {
    pub(crate) fn maybe_convince_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.convince_selftest || self.convince_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
        {
            return;
        }
        self.convince_fired = true;

        let Some(system) = self.system.as_mut() else {
            return;
        };
        let mut bard = system.default_sheet();
        bard.set_text("name", "Bard");
        bard.set_int("cha", 18);
        bard.set_int("prof", 2);
        let goblin = |will: i64| {
            let mut s = srd_bestiary()
                .iter()
                .find(|m| m.key == "goblin")
                .map(monster_sheet)
                .unwrap_or_else(|| system.default_sheet());
            s.set_int("will", will);
            s
        };
        let (g1, g2) = (goblin(4), goblin(4));

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                ui.map.set_sheet(TokenId(1), bard.clone());
                ui.map.set_sheet(TokenId(2), g1.clone());
                ui.map.set_sheet(TokenId(4), g2.clone());
                let anchor = ui.map.token(TokenId(1)).map(|t| t.at).unwrap_or((10, 14));
                for (id, dx) in [(TokenId(2), 2), (TokenId(4), 3)] {
                    if let Some(g) = ui.map.tokens.iter_mut().find(|t| t.id == id) {
                        g.at = (anchor.0 + dx, anchor.1);
                        g.owner = None;
                    }
                }
                let mut away = isocosm_core::MapDocument::new("waystation", 6, 6);
                away.tokens.push(isocosm_core::Token {
                    id: TokenId(50),
                    at: (2, 2),
                    facing: isocosm_core::Facing::South,
                    sprite: "knight".to_owned(),
                    owner: Some("A".to_owned()),
                });
                ui.campaign_maps.insert(
                    "waystation".to_owned(),
                    isocosm_campaign::CampaignMap {
                        id: "waystation".to_owned(),
                        scale: isocosm_campaign::MapScale::Local,
                        document: away,
                        spawn_zones: Vec::new(),
                        transitions: Vec::new(),
                        encounter_anchors: Vec::new(),
                    },
                );
                ui.party_cap = 4;
                ui.viewer = Some("A".to_owned());
                ui.recompute_fog();
                let a_active = ui.map.tokens.iter().filter(|t| t.owner.as_deref() == Some("A")).count();
                eprintln!(
                    "[isocosm] convince selftest: A owns {a_active} here + 1 stored = 3 global, cap {}",
                    ui.party_cap
                );
            });
        }

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                ui.action_intent = Some((TokenId(1), TokenId(2), "convince".to_owned()))
            });
        }
        self.pump_sheets(ctx);
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                ui.action_intent = Some((TokenId(1), TokenId(4), "convince".to_owned()))
            });
        }
        self.pump_sheets(ctx);

        {
            let runner = &*ctx.runner;
            let ui = runner.state();
            let owner = |id| ui.map.token(id).and_then(|t| t.owner.clone());
            let a_here = ui
                .map
                .tokens
                .iter()
                .filter(|t| t.owner.as_deref() == Some("A"))
                .count();
            let a_global = a_here
                + ui.campaign_maps
                    .values()
                    .flat_map(|m| m.document.tokens.iter())
                    .filter(|t| t.owner.as_deref() == Some("A"))
                    .count();
            eprintln!(
                "[isocosm] convince selftest: goblin2 owner {:?} | goblin4 owner {:?} | A owns {a_here} here, {a_global} global (cap 4) | status: {}",
                owner(TokenId(2)),
                owner(TokenId(4)),
                ui.status,
            );
        }
    }

    pub(crate) fn maybe_combat_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.combat_selftest || (self.combat_swings == 0 && self.combat_emoted) {
            return;
        }
        let due = match self.last_swing {
            None => self
                .started
                .is_some_and(|t| t.elapsed() > Duration::from_secs(2)),
            Some(last) => last.elapsed() > Duration::from_millis(1000),
        };
        if !due {
            return;
        }
        let first = self.last_swing.is_none();
        self.last_swing = Some(Instant::now());

        if self.combat_swings == 0 {
            self.combat_emoted = true;
            {
                let runner = &mut *ctx.runner;
                runner.update(|ui| ui.emote(TokenId(1), "cheer"));
                eprintln!(
                    "[isocosm] combat selftest: emote | beats = {:?}",
                    runner.state().beats
                );
            }
            return;
        }
        self.combat_swings -= 1;
        let swings_left = self.combat_swings;

        let Some(system) = self.system.as_mut() else {
            return;
        };
        let mut knight = system.default_sheet();
        knight.set_text("name", "Knight");
        knight.set_int("str", 18);
        knight.set_int("prof", 3);
        let Some(goblin) = srd_bestiary()
            .iter()
            .find(|m| m.key == "goblin")
            .map(monster_sheet)
        else {
            eprintln!("[isocosm] combat selftest: no goblin in the bestiary");
            return;
        };
        let runner = &mut *ctx.runner;
        runner.update(|ui| {
            if first {
                if let Some(at) = ui.map.token(TokenId(1)).map(|t| t.at) {
                    if let Some(g) = ui.map.tokens.iter_mut().find(|t| t.id == TokenId(2)) {
                        g.at = (at.0 + 1, at.1);
                    }
                }
                ui.map.set_sheet(TokenId(1), knight.clone());
                ui.map.set_sheet(TokenId(2), goblin.clone());
                ui.open_sheet = Some(TokenId(1));
                ui.recompute_fog();
                eprintln!(
                    "[isocosm] combat selftest: knight@{:?} vs goblin@{:?} | goblin hp {:?}, ac {:?} (1d20+7 to hit)",
                    ui.map.token(TokenId(1)).map(|t| t.at),
                    ui.map.token(TokenId(2)).map(|t| t.at),
                    ui.map.sheet(TokenId(2)).and_then(|s| s.int("hp_current")),
                    ui.map.sheet(TokenId(2)).and_then(|s| s.int("ac")),
                );
            }
            let action = if swings_left == 2 { "trip" } else { "attack" };
            ui.action_intent = Some((TokenId(1), TokenId(2), action.to_owned()));
        });
        self.pump_sheets(ctx);
        {
            let runner = &*ctx.runner;
            let ui = runner.state();
            eprintln!(
                "[isocosm] combat selftest: {} | goblin hp {:?} conds {:?} mobility {:?} | beats = {:?}",
                ui.status,
                ui.map.sheet(TokenId(2)).and_then(|s| s.int("hp_current")),
                ui.map.conditions.get(&TokenId(2)),
                ui.map.effective_mobility(TokenId(2), (5, 6)),
                ui.beats,
            );
        }
    }
}
