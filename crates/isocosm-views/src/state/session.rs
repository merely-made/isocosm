use super::*;

impl UiState {
    pub fn template_preview(&self) -> std::collections::HashSet<TileCoord> {
        if self.mode != EditMode::Measure {
            return std::collections::HashSet::new();
        }
        let Some(anchor) = self.measure_anchor else {
            return std::collections::HashSet::new();
        };
        let toward = self.hover_tile.unwrap_or(anchor);
        template_tiles(
            &self.map,
            anchor,
            self.template_kind,
            self.template_size,
            toward,
        )
    }

    pub fn measured_distance(&self) -> Option<u32> {
        match (self.measure_anchor, self.hover_tile) {
            (Some(a), Some(h)) => Some(distance(a, h)),
            _ => None,
        }
    }

    pub fn turn_name(&self, id: TokenId) -> String {
        let named = self.map.sheet(id).and_then(|sheet| sheet.text("name"));
        match (named, self.map.token(id)) {
            (Some(name), _) if !name.trim().is_empty() => name.to_owned(),
            (_, Some(token)) => token.sprite.clone(),
            _ => "token".to_owned(),
        }
    }

    pub(crate) fn token_label(&self, id: TokenId) -> String {
        match self.map.token(id) {
            Some(t) => format!("{} {}", t.sprite, id.0),
            None => format!("token {}", id.0),
        }
    }

    pub fn roll_initiative(&mut self) {
        let ids: Vec<TokenId> = if self.turns.is_empty() {
            self.map.tokens.iter().map(|t| t.id).collect()
        } else {
            self.turns.entries().to_vec()
        };
        if ids.is_empty() {
            self.status = "no tokens to order".to_owned();
            return;
        }
        let mut records: Vec<RollRecord> = Vec::new();
        let order: Vec<TokenId> = match self.initiative_mode {
            InitiativeMode::Individual => {
                let mut rolled: Vec<(i32, usize, TokenId)> = ids
                    .iter()
                    .enumerate()
                    .map(|(i, &id)| {
                        let (total, dice) = roll("1d20", &mut self.rng).unwrap();
                        records.push(RollRecord {
                            by: self.token_label(id),
                            expr: "init".to_owned(),
                            dice,
                            total,
                        });
                        (total, i, id)
                    })
                    .collect();
                rolled.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                rolled.into_iter().map(|(_, _, id)| id).collect()
            },
            InitiativeMode::SideBased => {
                let mut sides: Vec<(String, Vec<TokenId>)> = Vec::new();
                for &id in &ids {
                    let owner = self
                        .map
                        .token(id)
                        .and_then(|t| t.owner.clone())
                        .unwrap_or_else(|| "dm".to_owned());
                    match sides.iter_mut().find(|(o, _)| *o == owner) {
                        Some(s) => s.1.push(id),
                        None => sides.push((owner, vec![id])),
                    }
                }
                let mut rolled: Vec<(i32, usize, Vec<TokenId>)> = sides
                    .into_iter()
                    .enumerate()
                    .map(|(i, (owner, toks))| {
                        let (total, dice) = roll("1d20", &mut self.rng).unwrap();
                        records.push(RollRecord {
                            by: format!("side {owner}"),
                            expr: "init".to_owned(),
                            dice,
                            total,
                        });
                        (total, i, toks)
                    })
                    .collect();
                rolled.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                rolled.into_iter().flat_map(|(_, _, toks)| toks).collect()
            },
        };
        self.status = format!("rolled initiative ({})", self.initiative_mode.label());
        if self.net_mode == NetMode::Remote {
            for r in records {
                self.net_outbox.push(GameEvent::Rolled(r));
            }
            self.net_outbox.push(GameEvent::TurnSetOrder(order));
        } else {
            self.roll_log.extend(records);
            let overflow = self.roll_log.len().saturating_sub(ROLL_LOG_CAP);
            if overflow > 0 {
                self.roll_log.drain(0..overflow);
            }
            self.turns.set_order(order);
            self.recompute_reach();
        }
    }

    pub fn reseed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
    }

    pub(crate) fn roller_name(&self) -> String {
        self.viewer.clone().unwrap_or_else(|| "dm".to_owned())
    }

    pub fn roll_dice(&mut self, expr: &str) {
        let by = self.roller_name();
        self.roll_labeled(&by, expr, expr);
    }

    pub fn fog_active(&self) -> bool {
        self.viewer.is_some()
    }

    pub fn fog_level(&self, at: TileCoord) -> FogLevel {
        if !self.fog_active() {
            FogLevel::Clear
        } else if self.visible.contains(&at) {
            FogLevel::Clear
        } else if self.explored.contains(&at) {
            FogLevel::Dim
        } else {
            FogLevel::Hidden
        }
    }

    pub fn commands(&self, owner: Option<&str>) -> bool {
        let Some(viewer) = self.viewer.as_deref() else {
            return false;
        };
        let Some(owner) = owner else {
            return false;
        };
        owner == viewer || self.world.faction_controller(owner) == Some(viewer)
    }

    pub fn token_visible(&self, token: &Token) -> bool {
        if !self.fog_active() {
            return true;
        }
        self.commands(token.owner.as_deref()) || self.visible.contains(&token.at)
    }

    pub fn recompute_fog(&mut self) {
        if self.viewer.is_none() {
            self.visible.clear();
            self.explored.clear();
            return;
        }
        let origins: Vec<(TileCoord, u32)> = self
            .map
            .tokens
            .iter()
            .filter(|t| self.commands(t.owner.as_deref()))
            .map(|t| {
                let (_, sight) = self
                    .map
                    .effective_mobility(t.id, (MOVE_BUDGET, self.sight_radius));
                (t.at, sight)
            })
            .collect();
        let mut visible = HashSet::new();
        for (at, radius) in origins {
            let rules = isocosm_core::HeightSightRules {
                radius,
                eye_height: 1,
                obstacle_height: &|kind| match kind {
                    "tree" | "forest-tree" => 3,
                    "wall" | "tower-wall-east" | "tower-wall-west" => 1,
                    _ => 0,
                },
            };
            visible.extend(isocosm_core::visible_from_height(&self.map, at, &rules));
        }
        self.visible = visible;
        self.explored.extend(self.visible.iter().copied());
    }

    pub fn cycle_viewer(&mut self) {
        let mut owners: Vec<String> = Vec::new();
        for t in &self.map.tokens {
            if let Some(o) = &t.owner {
                if !owners.contains(o) {
                    owners.push(o.clone());
                }
            }
        }
        let next = match &self.viewer {
            None => owners.first().cloned(),
            Some(cur) => {
                let idx = owners.iter().position(|o| o == cur);
                match idx {
                    Some(i) => owners.get(i + 1).cloned(),
                    None => None,
                }
            },
        };
        self.viewer = next;
        self.explored.clear();
        self.recompute_fog();
        self.status = match &self.viewer {
            Some(v) => format!("view: {v} (fog)"),
            None => "view: all".to_owned(),
        };
    }

    pub fn apply_snapshot(&mut self, snap: GameSnapshot) {
        if !snap.last_beats.is_empty() {
            self.stage_beats(snap.beat_seq, &snap.last_beats);
        }
        self.map = snap.map;
        self.turns = snap.turns;
        self.roll_log = snap.roll_log;
        self.inventories = snap.inventories;
        self.generations = snap.generations;
        self.campaign_maps = snap.maps;
        self.active_map = snap.active_map;
        self.world = snap.world;
        if self.native.world != snap.native || self.native.table != snap.native_table {
            self.native.party.reading = None;
            self.native.packs.reading = None;
            self.native.physical_quote = None;
            self.native.items_quote = None;
            self.native.institutions.quote = None;
        }
        self.native.world = snap.native;
        self.native.table = snap.native_table;
        self.read_sites();
        self.clocks = snap.clocks;
        self.party_cap = snap.party_cap;
        self.sheet_effective = None;
        if let Some(id) = self.selected_token {
            if self.map.token(id).is_none() {
                self.selected_token = None;
            }
        }
        if self.status == "connecting..." {
            self.status = "in session".to_owned();
        }
        self.recompute_fog();
        self.recompute_reach();
        self.sync_selection_rows();
    }

    pub(crate) fn net_emit(&mut self, event: GameEvent) -> bool {
        if self.net_mode == NetMode::Remote {
            self.net_outbox.push(event);
            true
        } else {
            false
        }
    }
}
