use super::*;

impl UiState {
    pub fn spawn_monster(&mut self, key: &str) {
        let Some(m) = self.bestiary.iter().find(|m| m.key == key) else {
            return;
        };
        let (sprite, name, key) = (m.sprite.clone(), m.name.clone(), m.key.clone());
        let at = self.free_spawn_tile();
        let id = self.next_token_id();
        let placed = SessionEvent::TokenPlaced(Token {
            id,
            at,
            facing: Facing::South,
            sprite,
            owner: None,
        });
        if !self.net_emit(GameEvent::Map(placed.clone())) {
            self.apply_step(vec![placed]);
        }
        self.spawn_sheet_request = Some((id, key));
        self.status = format!("spawned {name}");
        self.compendium_open = false;
        self.compendium_selected = None;
    }

    pub(crate) fn free_spawn_tile(&self) -> TileCoord {
        self.available_spawn_tile().unwrap_or((0, 0))
    }

    pub(crate) fn available_spawn_tile(&self) -> Option<TileCoord> {
        let free = |at: TileCoord| self.character_spawn_tile_available(at);
        let start = self.selected.filter(|&s| free(s)).unwrap_or((2, 2));
        for d in 0..64 {
            let at = (start.0 + (d % 8), start.1 + (d / 8));
            if free(at) {
                return Some(at);
            }
        }
        let (w, h) = (
            self.map.ground.width() as i32,
            self.map.ground.height() as i32,
        );
        for row in 0..h {
            for col in 0..w {
                if free((col, row)) {
                    return Some((col, row));
                }
            }
        }
        None
    }

    pub fn character_spawn_tile_available(&self, at: TileCoord) -> bool {
        if !self.map.ground.in_bounds(at.0, at.1) || self.token_at(at).is_some() {
            return false;
        }
        let kind = self
            .map
            .ground
            .get(at.0 as u32, at.1 as u32)
            .copied()
            .unwrap_or_default();
        kind.0 != 0
            && self
                .map
                .tile_kinds
                .get(kind.0 as usize)
                .is_some_and(|name| name != "water")
    }

    pub fn request_sheet_edit(&mut self, key: &str, delta: i64) {
        if let Some(id) = self.open_sheet {
            self.sheet_edit = Some((id, key.to_owned(), delta));
        }
    }

    pub fn request_action(&mut self, key: &str) {
        let Some(id) = self.open_sheet else {
            return;
        };
        let targeted = self
            .sheet_schema
            .actions
            .iter()
            .any(|(k, _, targeted)| k == key && *targeted);
        if targeted {
            let label = self
                .sheet_schema
                .actions
                .iter()
                .find(|(k, _, _)| k == key)
                .map(|(_, l, _)| l.clone())
                .unwrap_or_else(|| key.to_owned());
            self.action_pick = Some((id, key.to_owned()));
            self.status = format!("{label}: pick a target (Esc to cancel)");
        } else {
            self.sheet_action = Some((id, key.to_owned()));
        }
    }

    pub fn picking_target(&self) -> bool {
        self.action_pick.is_some()
    }

    pub fn cancel_action_pick(&mut self) {
        if self.action_pick.take().is_some() {
            self.status = "action cancelled".to_owned();
        }
    }

    pub fn pick_action_target(&mut self, target: TokenId) {
        let Some((actor, key)) = self.action_pick.take() else {
            return;
        };
        if actor == target {
            self.status = "cannot target yourself".to_owned();
            return;
        }
        if self.map.is_defeated(target) {
            self.status = "that one is already down".to_owned();
            return;
        }
        self.action_intent = Some((actor, target, key));
    }

    pub fn pass_time(&mut self, ticks: u64) {
        if self.native.world.is_some() {
            self.request_native_time(cosmograph_overlay::vtt::TimeIntent::Downtime { ticks });
            self.downtime_open = true;
            return;
        }
        let Some(active) = self.active_map.clone() else {
            self.status = "no campaign clock without a stored map".to_owned();
            return;
        };
        if self.net_emit(GameEvent::TimeAdvanced { ticks }) {
            return;
        }
        *self.clocks.entry(active.clone()).or_insert(0) += ticks;
        self.status = format!("time passes: {} on {active}", self.clock_now());
    }

    pub fn clock_now(&self) -> u64 {
        self.active_map
            .as_ref()
            .and_then(|id| self.clocks.get(id))
            .copied()
            .unwrap_or(0)
    }

    pub fn transition_at(&self, at: TileCoord) -> bool {
        let Some(active) = &self.active_map else {
            return false;
        };
        self.campaign_maps
            .get(active)
            .map(|m| {
                m.transitions
                    .iter()
                    .any(|t| (t.at.col as i32, t.at.row as i32) == at)
            })
            .unwrap_or(false)
    }

    pub fn cycle_focus_elevation(&mut self) {
        let tallest = self
            .map
            .elevation
            .iter()
            .map(|(_, _, e)| *e as i32)
            .max()
            .unwrap_or(0);
        self.focus_elevation = match self.focus_elevation {
            None => Some(0),
            Some(focus) if focus >= tallest => None,
            Some(focus) => Some(focus + 1),
        };
        self.status = match self.focus_elevation {
            Some(focus) => format!("focus: height {focus} and below"),
            None => "focus: the whole board".to_owned(),
        };
    }

    pub fn door_tiles(&self) -> HashSet<TileCoord> {
        let Some(active) = &self.active_map else {
            return HashSet::new();
        };
        self.campaign_maps
            .get(active)
            .map(|m| {
                m.transitions
                    .iter()
                    .map(|t| (t.at.col as i32, t.at.row as i32))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(crate) fn authored_site_labels_at(&self, at: TileCoord) -> Option<(String, String, bool)> {
        let active = self.active_map.as_ref()?;
        let map = self.campaign_maps.get(active)?;
        let transition = map
            .transitions
            .iter()
            .find(|transition| (transition.at.col as i32, transition.at.row as i32) == at);
        let anchor = map
            .encounter_anchors
            .iter()
            .find(|anchor| (anchor.at.col as i32, anchor.at.row as i32) == at);
        if transition.is_none() && anchor.is_none() {
            return None;
        }
        let door = transition.map(|transition| {
            let destination = self
                .campaign_maps
                .get(&transition.target_map)
                .map(|map| map.document.name.clone())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| transition.target_map.clone());
            format!("Travel to {destination}")
        });
        let encounter = anchor.map(|anchor| {
            let mut name = anchor
                .id
                .split(['-', '_'])
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            if let Some(first) = name.chars().next() {
                name = first.to_uppercase().collect::<String>() + &name[first.len_utf8()..];
            }
            let tags = if anchor.tags.is_empty() {
                String::new()
            } else {
                format!(" ({})", anchor.tags.join(", "))
            };
            (
                format!("Encounter site: {name}{tags}"),
                format!("Encounter site: {}{tags}", anchor.id),
            )
        });
        let display = [
            door.clone(),
            encounter.as_ref().map(|(display, _)| display.clone()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("; ");
        let accessible = [door, encounter.map(|(_, accessible)| accessible)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("; ");
        Some((display, accessible, anchor.is_some()))
    }

    pub fn travel(&mut self, token: TokenId) {
        if let Some(id) = &self.active_map {
            if let Some(m) = self.campaign_maps.get_mut(id) {
                m.document = self.map.clone();
            }
        }
        let mut snap = GameSnapshot {
            map: self.map.clone(),
            turns: self.turns.clone(),
            roll_log: Vec::new(),
            journal: Vec::new(),
            inventories: self.inventories.clone(),
            generations: Vec::new(),
            maps: self.campaign_maps.clone(),
            active_map: self.active_map.clone(),
            world: self.world.clone(),
            native: self.native.world.clone(),
            native_table: self.native.table.clone(),
            clocks: self.clocks.clone(),
            party_cap: self.party_cap,
            last_beats: Vec::new(),
            beat_seq: 0,
            applied_actions: Default::default(),
        };
        self.travel_requests += 1;
        let request = isonetry::RequestId::host(self.travel_requests);
        let party = self.viewer.as_deref().unwrap_or("dm");
        let ruled = isonetry::resolve_transition_for_party(&snap, token, request, party).and_then(
            |events| {
                for event in events {
                    apply_game(&mut snap, &event)?;
                }
                Ok(())
            },
        );
        match ruled {
            Ok(()) => {
                let switched = snap.active_map != self.active_map;
                self.map = snap.map;
                self.turns = snap.turns;
                self.inventories = snap.inventories;
                self.campaign_maps = snap.maps;
                self.clocks = snap.clocks;
                self.world = snap.world;
                self.party_cap = snap.party_cap;
                self.active_map = snap.active_map;
                if switched {
                    self.selected_token = None;
                    self.selected = None;
                    self.reach.clear();
                    self.explored.clear();
                    self.status = format!(
                        "the party moves on: {}",
                        self.active_map.as_deref().unwrap_or("?")
                    );
                } else {
                    self.status = "through the door".to_owned();
                }
                self.recompute_fog();
            },
            Err(error) => self.status = format!("cannot travel: {error:?}"),
        }
    }

    pub fn emote(&mut self, token: TokenId, beat: &str) {
        if self.map.token(token).is_none() || self.map.is_defeated(token) {
            return;
        }
        self.close_context_menu();
        if self.net_emit(GameEvent::Emoted {
            token,
            beat: beat.to_owned(),
        }) {
            return;
        }
        let seq = self.beat_seq.wrapping_add(1);
        self.stage_beats(seq, &[isocosm_core::Beat::new(token, beat)]);
    }

    pub fn stage_beats(&mut self, seq: u64, beats: &[isocosm_core::Beat]) {
        if seq == self.beat_seq {
            return;
        }
        self.beat_seq = seq;
        self.beats.clear();
        for beat in beats {
            self.beats.insert(beat.token, beat.name.clone());
        }
    }

    pub fn clear_beats(&mut self) {
        self.beats.clear();
    }

    pub fn push_message(&mut self, message: String) {
        self.messages.push(message);
        let overflow = self.messages.len().saturating_sub(MESSAGES_CAP);
        if overflow > 0 {
            self.messages.drain(0..overflow);
        }
    }

    pub fn push_roll(&mut self, record: RollRecord) {
        self.roll_log.push(record);
        let overflow = self.roll_log.len().saturating_sub(ROLL_LOG_CAP);
        if overflow > 0 {
            self.roll_log.drain(0..overflow);
        }
    }

    pub fn roll_labeled(&mut self, by: &str, label: &str, expr: &str) {
        let Some((total, dice)) = roll(expr, &mut self.rng) else {
            self.status = format!("bad roll: {expr}");
            return;
        };
        let record = RollRecord {
            by: by.to_owned(),
            expr: label.to_owned(),
            dice,
            total,
        };
        self.status = format!("{by} {label} = {total}");
        if self.net_mode == NetMode::Remote {
            self.net_outbox.push(GameEvent::Rolled(record));
        } else {
            self.push_roll(record);
        }
    }
}
