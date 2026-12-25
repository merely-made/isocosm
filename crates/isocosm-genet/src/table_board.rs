use super::*;
use crate::family_table::{FamilyTable, TableGround};

pub(crate) fn asked_move(ui: &UiState, events: &[isonetry::GameEvent]) -> Option<(TokenId, isocosm_core::TileCoord)> {
    match events {
        [isonetry::GameEvent::Map(isocosm_core::SessionEvent::TokenMoved { id, to })] if ui.shows_table_board() =>
            Some((*id, *to)),
        _ => None,
    }
}

impl App {
    pub(crate) fn show_table_board(&mut self, ui: &mut UiState) {
        let Some(table) = self.family_table.as_ref() else { return };
        let sequence = table.sequence();
        if self.table_board_sequence == Some(sequence) { return; }
        self.table_board_sequence = Some(sequence);
        match table.ground(ui) {
            Ok(Some(TableGround { table, maps, sites, home, time })) => {
                ui.set_table_board(table, maps, &home, time);
                ui.set_sites(&sites);
                if self.scene_board.is_none() {
                    ui.scene_board = true;
                    let board = scene_board::SceneBoard::new(ui);
                    ui.board_pick = Some(board.pick());
                    self.scene_board = Some(board);
                }
            },
            Ok(None) => ui.table_board = None,
            Err(why) => ui.status = format!("The board could not be read: {why}"),
        }
    }

    pub(crate) fn follow_table_board(&mut self, ctx: &mut Ctx<'_>) {
        let current = self.family_table.as_ref().map(FamilyTable::sequence);
        if current.is_some() && current != self.table_board_sequence {
            ctx.runner.update(|ui| self.show_table_board(ui));
        }
    }

    pub(crate) fn move_on_table_board(&mut self, ctx: &mut Ctx<'_>, token: TokenId, to: isocosm_core::TileCoord) {
        let Some(table) = self.family_table.as_mut() else { return };
        let ui = ctx.runner.state();
        let binding = ui.native.table.as_ref().zip(ui.active_map.as_ref()).and_then(|(bound, active)|
            bound.boards.iter().find(|board| &board.map == active)).cloned();
        let outcome = binding.ok_or_else(|| "this board has no native ground".to_owned())
            .and_then(|board| table.move_token(&board, token, to));
        let projections = table.projections();
        ctx.runner.update(|ui| {
            ui.status = match outcome {
                Ok(()) => format!("{} moved", ui.turn_name(token)),
                Err(why) => format!("Move refused: {why}"),
            };
            match projections {
                Ok(projections) => ui.set_vtt_projections(projections),
                Err(error) => ui.status = format!("family projection refresh failed: {error}"),
            }
        });
    }
}
