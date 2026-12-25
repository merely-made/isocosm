use super::*;

mod gestures;

impl UiState {
    pub fn drag_move_token(&mut self, id: TokenId, to: TileCoord) {
        if self.request_native_move(id, to) { return; }
        if !self.map.ground.in_bounds(to.0, to.1) {
            return;
        }
        match self.map.token(id).map(|t| t.at) {
            Some(cur) if cur == to => return,
            None => return,
            _ => {},
        }
        if self.map.tokens.iter().any(|t| t.id != id && t.at == to) {
            return;
        }
        let ev = SessionEvent::TokenMoved { id, to };
        if self.net_emit(GameEvent::Map(ev.clone())) {
            return;
        }
        self.apply_step(vec![ev]);
        self.recompute_reach();
    }

    pub fn open_context_menu(&mut self, id: TokenId, at: (f32, f32)) {
        self.select_token(id);
        if self.shows_table_board() { return; }
        self.context_menu = Some((id, at));
        self.context_menu_state.selected = 0;
        self.context_menu_state.submenu = None;
        self.context_menu_state.submenu_selected = 0;
    }

    pub fn close_context_menu(&mut self) {
        self.context_menu = None;
    }

    pub fn remove_token(&mut self, id: TokenId) {
        if !self.net_emit(GameEvent::Map(SessionEvent::TokenRemoved { id })) {
            self.apply_step(vec![SessionEvent::TokenRemoved { id }]);
        }
        self.turns.remove(id);
        if self.selected_token == Some(id) {
            self.selected_token = None;
            self.reach.clear();
        }
        self.context_menu = None;
    }

    pub fn pan_tiles(&mut self, dc: f32, dr: f32) {
        self.camera.0 -= dc * self.geo.tile_w / 2.0;
        self.camera.1 -= dr * self.geo.tile_h / 2.0;
    }

    pub(crate) fn apply_step(&mut self, events: Vec<SessionEvent>) {
        let mut inverses: Step = Vec::new();
        for event in &events {
            if let Ok(inverse) = apply(&mut self.map, event) {
                inverses.push(inverse);
            }
        }
        if !inverses.is_empty() {
            inverses.reverse();
            self.undo.push(inverses);
            self.redo.clear();
        }
        self.recompute_fog();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        let Some(step) = self.undo.pop() else { return };
        let mut redo_step: Step = Vec::new();
        for event in &step {
            if let Ok(inverse) = apply(&mut self.map, event) {
                redo_step.push(inverse);
            }
        }
        redo_step.reverse();
        self.redo.push(redo_step);
        self.status = format!("undo ({} left)", self.undo.len());
        self.recompute_fog();
        self.recompute_reach();
    }

    pub fn redo(&mut self) {
        let Some(step) = self.redo.pop() else { return };
        let mut undo_step: Step = Vec::new();
        for event in &step {
            if let Ok(inverse) = apply(&mut self.map, event) {
                undo_step.push(inverse);
            }
        }
        undo_step.reverse();
        self.undo.push(undo_step);
        self.status = "redo".to_owned();
        self.recompute_fog();
        self.recompute_reach();
    }

    pub(crate) fn next_token_id(&self) -> TokenId {
        let max = self
            .campaign_maps
            .values()
            .flat_map(|m| m.document.tokens.iter())
            .chain(self.map.tokens.iter())
            .map(|t| t.id.0)
            .chain(self.inventories.keys().map(|id| id.0))
            .max()
            .unwrap_or(0);
        TokenId(max + 1)
    }

    pub(crate) fn token_at(&self, at: TileCoord) -> Option<TokenId> {
        self.map.tokens.iter().find(|t| t.at == at).map(|t| t.id)
    }

    pub fn may_move(&self, id: TokenId) -> bool {
        !self.turns.contains(id) || self.turns.active() == Some(id)
    }

    pub fn recompute_reach(&mut self) {
        self.reach.clear();
        let Some(id) = self.selected_token else {
            return;
        };
        let Some(token) = self.map.token(id) else {
            self.selected_token = None;
            return;
        };
        if !self.may_move(id) {
            return;
        }
        let (budget, _) = self.map.effective_mobility(id, (MOVE_BUDGET, SIGHT_RADIUS));
        let rules = MoveRules {
            budget,
            step_up: 1,
            step_down: 2,
            passable: &|kind| kind != "water",
        };
        self.reach = reachable(&self.map, token.at, &rules, id);
    }

    pub fn select_token(&mut self, id: TokenId) {
        self.selected_token = Some(id);
        self.recompute_reach();
        if let Some(t) = self.map.token(id) {
            let gate = if self.may_move(id) { "" } else { " (waiting)" };
            self.status = format!("{} {}{}", t.sprite, id.0, gate);
        }
    }

    pub fn toggle_turn(&mut self, id: TokenId) {
        let listed = self.turns.contains(id);
        let event = if listed {
            GameEvent::TurnRemove(id)
        } else {
            GameEvent::TurnAdd(id)
        };
        if self.net_emit(event) {
            return;
        }
        if listed {
            self.turns.remove(id);
        } else {
            self.turns.add(id);
        }
        self.recompute_reach();
    }

    pub fn end_turn(&mut self) {
        if self.net_emit(GameEvent::TurnAdvance) {
            return;
        }
        let before = self.turns.round();
        let map = &self.map;
        self.turns.advance_skipping(|id| map.is_defeated(id));
        let elapsed = self.turns.round().saturating_sub(before);
        if elapsed > 0 {
            if let Some(active) = self.active_map.clone() {
                *self.clocks.entry(active).or_insert(0) += elapsed;
            }
        }
        if let Some(active) = self.turns.active() {
            self.map.clear_turn_counters(active);
            self.select_token(active);
            if let Some(t) = self.map.token(active) {
                let owner = t.owner.as_deref().unwrap_or("dm").to_owned();
                self.status = format!("turn: {} {} ({owner})", self.turn_name(active), active.0);
            }
        }
    }

    pub fn rotate_selected(&mut self) {
        let Some(id) = self.selected_token else {
            return;
        };
        let Some(t) = self.map.token(id) else { return };
        let next = match t.facing {
            Facing::North => Facing::East,
            Facing::East => Facing::South,
            Facing::South => Facing::West,
            Facing::West => Facing::North,
        };
        if self.net_emit(GameEvent::Map(SessionEvent::TokenFaced {
            id,
            facing: next,
        })) {
            return;
        }
        self.apply_step(vec![SessionEvent::TokenFaced { id, facing: next }]);
    }

    pub fn click_token(&mut self, id: TokenId) {
        match self.mode {
            EditMode::Play => self.select_token(id),
            EditMode::Token if self.net_mode == NetMode::Local => {
                self.apply_step(vec![SessionEvent::TokenRemoved { id }]);
                self.turns.remove(id);
                self.recompute_reach();
            },
            _ => {},
        }
    }

    pub fn click_tile(&mut self, at: TileCoord) {
        if self.net_mode == NetMode::Remote
            && !matches!(
                self.mode,
                EditMode::Play | EditMode::Select | EditMode::Measure
            )
        {
            return;
        }
        match self.mode {
            EditMode::Select => {
                self.selected = Some(at);
            },
            EditMode::Measure => {
                self.measure_anchor = Some(at);
                self.status = format!("anchor ({}, {})", at.0, at.1);
            },
            EditMode::Token => {
                if let Some(id) = self.token_at(at) {
                    self.click_token(id);
                } else {
                    self.apply_step(vec![SessionEvent::TokenPlaced(Token {
                        id: self.next_token_id(),
                        at,
                        facing: Facing::South,
                        sprite: self.token_sprite.clone(),
                        owner: None,
                    })]);
                }
            },
            EditMode::Play => {
                if let Some(id) = self.token_at(at) {
                    self.select_token(id);
                } else if let Some(id) = self.selected_token {
                    if self.request_native_move(id, at) { return; }
                    if self.reach.contains_key(&at) {
                        let path = isocosm_core::path_to(&self.reach, at);
                        let from = self.map.token(id).map(|t| t.at).unwrap_or(at);
                        let last_from = path
                            .len()
                            .checked_sub(2)
                            .and_then(|i| path.get(i).copied())
                            .unwrap_or(from);
                        let facing = facing_between(last_from, at);
                        if self.net_mode == NetMode::Remote {
                            self.net_outbox
                                .push(GameEvent::Map(SessionEvent::TokenMoved { id, to: at }));
                            self.net_outbox
                                .push(GameEvent::Map(SessionEvent::TokenFaced { id, facing }));
                        } else {
                            self.apply_step(vec![
                                SessionEvent::TokenMoved { id, to: at },
                                SessionEvent::TokenFaced { id, facing },
                            ]);
                            self.recompute_reach();
                            if self.transition_at(at) {
                                self.travel(id);
                            }
                        }
                    }
                }
            },
            EditMode::PaintGround => self.apply_step(vec![SessionEvent::TilePlaced {
                layer: Layer::Ground,
                at,
                kind: self.brush,
            }]),
            EditMode::PaintProp => self.apply_step(vec![SessionEvent::TilePlaced {
                layer: Layer::Prop,
                at,
                kind: self.brush,
            }]),
            EditMode::Fill => {
                if at.0 >= 0 && at.1 >= 0 {
                    let region = self.map.ground.flood_region((at.0 as u32, at.1 as u32));
                    let kind = self.brush;
                    let events: Vec<SessionEvent> = region
                        .into_iter()
                        .map(|(c, r)| SessionEvent::TilePlaced {
                            layer: Layer::Ground,
                            at: (c as i32, r as i32),
                            kind,
                        })
                        .collect();
                    self.status = format!("filled {} tiles", events.len());
                    self.apply_step(events);
                }
            },
            EditMode::Raise | EditMode::Lower => {
                if at.0 >= 0 && at.1 >= 0 {
                    let h = *self
                        .map
                        .elevation
                        .get(at.0 as u32, at.1 as u32)
                        .unwrap_or(&0);
                    let new = if self.mode == EditMode::Raise {
                        h.saturating_add(1).min(12)
                    } else {
                        h.saturating_sub(1)
                    };
                    if new != h {
                        self.apply_step(vec![SessionEvent::ElevationSet { at, height: new }]);
                    }
                }
            },
        }
    }

    pub fn replace_map(&mut self, map: MapDocument) {
        self.map = map;
        self.undo.clear();
        self.redo.clear();
        self.selected = None;
        self.turns = TurnList::new();
        self.selected_token = None;
        self.reach.clear();
        self.explored.clear();
        self.recompute_fog();
    }
}
