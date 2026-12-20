use super::*;

impl UiState {
    pub fn board_at(&self, pane: (f32, f32)) -> Option<BoardPick> {
        if self.scene_board {
            return self.board_pick.as_ref()?.at(pane, self.viewport);
        }
        self.geometric_pick(pane)
    }

    pub fn tile_at(&self, pane: (f32, f32)) -> Option<TileCoord> {
        self.tile_of(self.board_at(pane)?)
    }

    fn geometric_pick(&self, pane: (f32, f32)) -> Option<BoardPick> {
        let x = pane.0 - self.camera.0;
        let y = pane.1 - self.camera.1;
        let at = self.geo.screen_to_tile((x, y));
        if !self.map.ground.in_bounds(at.0, at.1) {
            return None;
        }
        Some(match self.token_at(at) {
            Some(id) => BoardPick::Token(id),
            None => BoardPick::Tile {
                at,
                elevation: *self
                    .map
                    .elevation
                    .get(at.0 as u32, at.1 as u32)
                    .unwrap_or(&0) as i32,
                top: true,
            },
        })
    }

    pub fn board_press(&mut self, pane: (f32, f32)) {
        if self.context_menu.is_some() {
            self.close_context_menu();
        }
        let pick = self.board_at(pane);
        if self.scene_board {
            self.scene_click(pick);
        }
        self.drag_token = match pick {
            Some(BoardPick::Token(id)) if self.mode == EditMode::Select => Some(id),
            _ => None,
        };
        self.drag_tile = pick.and_then(|pick| self.tile_of(pick));
    }

    fn scene_click(&mut self, pick: Option<BoardPick>) {
        match pick {
            Some(BoardPick::Token(id)) => {
                if self.picking_target() {
                    self.pick_action_target(id);
                } else {
                    self.click_token(id);
                }
            },
            Some(BoardPick::Tile { at, .. }) => self.click_tile(at),
            None => {},
        }
    }

    fn tile_of(&self, pick: BoardPick) -> Option<TileCoord> {
        match pick {
            BoardPick::Tile { at, .. } => Some(at),
            BoardPick::Token(id) => self.map.token(id).map(|token| token.at),
        }
    }

    pub fn board_drag(&mut self, pane: (f32, f32)) {
        if !self.scene_board && !self.mode.drags() {
            return;
        }
        let at = self.tile_at(pane);
        if self.scene_board {
            self.hover_tile_enter(at);
            if !self.mode.drags() {
                return;
            }
        }
        let Some(at) = at else {
            return;
        };
        if self.drag_tile == Some(at) {
            return;
        }
        self.drag_tile = Some(at);
        self.click_tile(at);
    }

    pub fn board_release(&mut self, pane: (f32, f32)) {
        self.drag_tile = None;
        let Some(id) = self.drag_token.take() else {
            return;
        };
        let Some(from) = self.map.token(id).map(|t| t.at) else {
            return;
        };
        let Some(to) = self.tile_at(pane) else {
            return;
        };
        if to != from {
            self.drag_move_token(id, to);
        }
    }

    pub fn board_cancel(&mut self) {
        self.drag_tile = None;
        self.drag_token = None;
    }

    pub fn board_context_menu(&mut self, pane: (f32, f32)) {
        let Some(pick) = self.board_at(pane) else {
            return;
        };
        let id = match pick {
            BoardPick::Token(id) => Some(id),
            BoardPick::Tile { at, .. } => self.token_at(at),
        };
        let Some(id) = id else { return };
        self.open_context_menu(id, pane);
    }

    pub fn board_wheel(&mut self, dx: f32, dy: f32) {
        let per_px = WHEEL_BOARD_TILES / WHEEL_NOTCH_PX;
        self.pan_tiles(dx * per_px, dy * per_px);
    }

    pub fn hover_tile_enter(&mut self, at: Option<TileCoord>) {
        if self.hover_tile == at {
            return;
        }
        if let Some(at) = at {
            if self.fog_level(at) == FogLevel::Hidden {
                return;
            }
            if let Some((label, _, _)) = self.authored_site_labels_at(at) {
                if self.status != label {
                    self.status = label;
                }
            }
        }
        let play = self.mode == EditMode::Play && !self.reach.is_empty();
        let measure = self.mode == EditMode::Measure && self.measure_anchor.is_some();
        if play || measure {
            self.hover_tile = at;
        }
    }
}
