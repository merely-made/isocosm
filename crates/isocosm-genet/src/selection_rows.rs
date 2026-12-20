use super::*;

impl App {
    pub(crate) fn pump_selection_rows(&mut self, ctx: &mut Ctx<'_>) {
        let runner = &*ctx.runner;
        let ui = runner.state();

        let mode_index = ui.mode_selection.selected.first().copied().unwrap_or(0);
        let wanted_mode = EditMode::ALL.get(mode_index).copied();
        let mode_moved = wanted_mode.is_some_and(|m| m != ui.mode);

        let party = ui.viewer.clone().unwrap_or_else(|| "dm".to_owned());
        let pace_index = ui.pace_selection.selected.first().copied().unwrap_or(1);
        let wanted_pace = isocosm_views::PACE_PCTS.get(pace_index).copied();
        let pace_moved = wanted_pace.is_some_and(|p| p != ui.world.pace(&party));

        let stance_index = ui.stance_selection.selected.first().copied().unwrap_or(3);
        let wanted_stance = isocosm_views::STANCE_KEYS.get(stance_index).copied();
        let lead = ui
            .selected_token
            .or_else(|| ui.map.tokens.first().map(|t| t.id));
        let current_stance = lead
            .and_then(|id| ui.map.stances.get(&id).cloned())
            .unwrap_or_default();
        let stance_moved = wanted_stance.is_some_and(|s| s != current_stance);

        let tab_index = ui.compendium_tabs.selected;
        let wanted_tab = isocosm_views::CompendiumTab::ALL.get(tab_index).copied();
        let tab_moved = wanted_tab.is_some_and(|t| t != ui.compendium_tab);

        if !mode_moved && !pace_moved && !stance_moved && !tab_moved {
            return;
        }

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                if let Some(mode) = wanted_mode.filter(|_| mode_moved) {
                    ui.mode = mode;
                    ui.status = format!("mode: {}", mode.label());
                }
                if let Some(pace) = wanted_pace.filter(|_| pace_moved) {
                    ui.request_pace(pace);
                }
                if let Some(stance) = wanted_stance.filter(|_| stance_moved) {
                    ui.request_stance(stance);
                }
                if let Some(tab) = wanted_tab.filter(|_| tab_moved) {
                    ui.set_compendium_tab(tab);
                }
            });
        }
    }
}
