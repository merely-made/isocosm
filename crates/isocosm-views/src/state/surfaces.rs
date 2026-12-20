use super::*;

impl UiState {
    pub fn open_or_bind_sheet(&mut self) {
        let Some(id) = self.selected_token.or_else(|| self.turns.active()) else {
            self.status = "select a token first".to_owned();
            return;
        };
        if self.map.sheet(id).is_none() {
            if !self.can_edit_inventory {
                self.status = "no sheet yet; the DM binds one".to_owned();
                return;
            }
            self.bind_sheet_request = Some(id);
        }
        self.open_sheet = Some(id);
    }

    pub fn close_sheet(&mut self) {
        self.open_sheet = None;
        self.sheet_effective = None;
    }

    pub fn request_compendium_item(&mut self, item: &ItemRow) {
        let Some(token) = self.open_sheet else {
            self.status = "open a character sheet first".to_owned();
            return;
        };
        if !self.can_edit_inventory {
            self.status = "inventory changes require the host".to_owned();
            return;
        }
        self.inventory_request = Some(InventoryRequest::AddCompendiumItem {
            token,
            template: item.key.clone(),
            name: item.name.clone(),
            category: item.category.clone(),
        });
    }

    pub fn request_equip(&mut self, item: ItemId) {
        let Some(token) = self.open_sheet else {
            return;
        };
        if self.can_edit_inventory {
            self.inventory_request = Some(InventoryRequest::Equip {
                token,
                slot: EquipmentSlot::MainHand,
                item,
            });
        }
    }

    pub fn request_unequip_main_hand(&mut self) {
        if self.can_edit_inventory {
            if let Some(token) = self.open_sheet {
                self.inventory_request = Some(InventoryRequest::Unequip {
                    token,
                    slot: EquipmentSlot::MainHand,
                });
            }
        }
    }

    pub fn request_transfer(&mut self, to: TokenId, item: ItemId) {
        if self.can_edit_inventory {
            if let Some(from) = self.open_sheet {
                if from != to {
                    self.inventory_request = Some(InventoryRequest::Transfer { from, to, item });
                }
            }
        }
    }

    pub fn open_storylets(&mut self) {
        if !self.can_edit_inventory {
            self.status = "storylets are the DM's".to_owned();
        } else {
            self.storylet_open = true;
            self.storylet_selected = 0;
        }
    }

    pub fn close_storylets(&mut self) {
        self.storylet_open = false;
    }

    pub fn cycle_storylet(&mut self) {
        if !self.storylets.is_empty() {
            self.storylet_selected = (self.storylet_selected + 1) % self.storylets.len();
        }
    }

    pub fn selected_storylet(&self) -> Option<&StoryletRow> {
        self.storylets.get(self.storylet_selected)
    }

    pub fn play_storylet(&mut self) {
        if !self.can_edit_inventory {
            self.status = "storylets are the DM's".to_owned();
            return;
        }
        let picked = self.selected_storylet().map(|row| {
            (
                row.available,
                row.key.clone(),
                row.entry.clone(),
                row.status.clone(),
            )
        });
        match picked {
            Some((true, key, entry, _)) => {
                self.storylet_request = Some(key);
                self.status = format!("playing: {entry}");
            },
            Some((false, _, _, status)) => self.status = format!("not yet: {status}"),
            None => self.status = "no storylet selected".to_owned(),
        }
    }

    pub fn open_downtime(&mut self) {
        if self.native.world.is_some() {
            self.downtime_open = true;
            self.status = "native downtime: each player chooses their own yes or hold".into();
            return;
        }
        if !self.can_edit_inventory {
            self.status = "downtime is the DM's".to_owned();
            return;
        }
        self.downtime_open = true;
        self.downtime_selected = 0;
        self.downtime_roll_request = true;
    }

    pub fn close_downtime(&mut self) {
        self.downtime_open = false;
    }

    pub fn cycle_downtime(&mut self) {
        if !self.faction_moves.is_empty() {
            self.downtime_selected = (self.downtime_selected + 1) % self.faction_moves.len();
        }
    }

    pub fn reroll_downtime(&mut self) {
        if !self.can_edit_inventory {
            return;
        }
        self.downtime_selected = 0;
        self.downtime_roll_request = true;
    }

    pub fn selected_downtime_move(&self) -> Option<&FactionMoveRow> {
        self.faction_moves.get(self.downtime_selected)
    }

    pub fn toggle_strike_downtime(&mut self) {
        if let Some(row) = self.faction_moves.get_mut(self.downtime_selected) {
            row.struck = !row.struck;
        }
    }

    pub fn commit_downtime(&mut self) {
        if !self.can_edit_inventory {
            self.status = "downtime is the DM's".to_owned();
            return;
        }
        let kept = self.faction_moves.iter().filter(|m| !m.struck).count();
        if kept == 0 {
            self.status = "no moves kept to commit".to_owned();
            return;
        }
        self.downtime_commit_request = true;
        self.status = format!("committing {kept} downtime move(s)");
    }

    pub fn open_overmap(&mut self) {
        self.overmap_open = true;
    }

    pub fn close_overmap(&mut self) {
        self.overmap_open = false;
        if let Some((id, _)) = self.overmap_drag_start.take() {
            self.overmap_motion.end(&id);
        }
        self.overmap_drag_grab_offset = None;
        self.overmap_dragged_node = None;
    }

    pub fn request_travel(&mut self, node: String) {
        if self.native.world.is_some() {
            self.status = "collective native party travel has no selected admission policy".into();
            return;
        }
        self.overmap_travel_request = Some(node);
    }

    pub fn activate_overmap_node(&mut self, node: String) {
        if let Some(dragged) = self.overmap_dragged_node.take() {
            if dragged == node {
                return;
            }
        }
        self.request_travel(node);
    }

    pub fn request_pace(&mut self, pace: i64) {
        if self.native.world.is_some() {
            self.status = "native travel pace has no selected admission policy".into();
            return;
        }
        self.overmap_pace_request = Some(pace);
    }

    pub fn request_stance(&mut self, stance: &str) {
        if self.native.world.is_some() {
            self.status = "native exploration stance requires its authored process".into();
            return;
        }
        self.overmap_stance_request = Some(stance.to_owned());
    }

    pub fn request_map_read(&mut self) {
        if self.native.world.is_some() {
            self.status = "read the shared party map or deliberately disclose your known map".into();
            return;
        }
        self.overmap_read_request = true;
    }

    pub fn hover_overmap(&mut self, node: Option<String>) {
        self.overmap_hover = node;
    }

    pub fn select_overmap_relation(&mut self, relation: String) {
        self.overmap_selected_relation = Some(relation);
    }

    pub fn hover_overmap_relation(&mut self, relation: Option<String>) {
        self.overmap_hovered_relation = relation;
    }

    pub fn toggle_overmap_relation_visibility(&mut self, relation: String) {
        if !self.overmap_hidden_relations.insert(relation.clone()) {
            self.overmap_hidden_relations.remove(&relation);
        }
    }

    pub fn open_generator(&mut self) {
        if !self.can_edit_inventory {
            self.status = "generation requires the host".to_owned();
        } else if self.native.world.is_none() && self.generator_choices.is_empty()
            && self.native.quickstarts.is_empty() {
            self.status = "no generator packs loaded".to_owned();
        } else {
            self.generator_open = true;
        }
    }

    pub fn close_generator(&mut self) {
        self.generator_open = false;
        self.generator_preview = None;
        self.generation_request = None;
        self.generator_selection_request = None;
    }

    pub fn request_generation(&mut self) {
        if self.can_edit_inventory {
            self.generation_request = Some(GenerationRequest::Generate);
        } else {
            self.status = "generation requires the host".to_owned();
        }
    }

    pub fn cycle_generator(&mut self) {
        if !self.generator_choices.is_empty() {
            self.generator_selected = (self.generator_selected + 1) % self.generator_choices.len();
            self.generator_preview = None;
            self.generator_locks.clear();
            self.generation_request = None;
            self.generator_selection_request = None;
        }
    }

    pub fn selected_generator(&self) -> Option<&GeneratorChoice> {
        self.generator_choices.get(self.generator_selected)
    }

    pub fn toggle_generator_lock(&mut self) {
        if !self.can_edit_inventory {
            self.status = "generation requires the host".to_owned();
            return;
        }
        let Some(preset) = self
            .selected_generator()
            .and_then(|choice| choice.lock_presets.first())
            .cloned()
        else {
            self.status = "selected generator has no lock presets".to_owned();
            return;
        };
        if self.generator_locks.remove(&preset.key).is_some() {
            self.status = format!("unlocked {}", preset.label);
        } else {
            self.generator_locks.insert(preset.key, preset.value);
            self.status = format!("locked {}", preset.label);
        }
    }

    pub fn commit_generation_preview(&mut self) {
        if self.can_edit_inventory && self.generator_preview.is_some() {
            self.generation_request = Some(GenerationRequest::Commit);
        }
    }

    pub fn discard_generation_preview(&mut self) {
        self.generator_preview = None;
        self.generation_request = None;
        self.generator_selection_request = None;
        self.status = "discarded generation preview".to_owned();
    }

    pub fn open_governance_conflict(&mut self) {
        if self
            .governance_conflict
            .as_ref()
            .is_some_and(|conflict| conflict.candidates.len() >= 2)
        {
            self.governance_selected = self.governance_selected.min(
                self.governance_conflict
                    .as_ref()
                    .map_or(0, |conflict| conflict.candidates.len() - 1),
            );
            self.governance_conflict_open = true;
        } else {
            self.status = "no competing campaign bindings".to_owned();
        }
    }

    pub fn close_governance_conflict(&mut self) {
        self.governance_conflict_open = false;
    }

    pub fn select_governance_candidate(&mut self, index: usize) {
        if self
            .governance_conflict
            .as_ref()
            .is_some_and(|conflict| index < conflict.candidates.len())
        {
            self.governance_selected = index;
        }
    }

    pub fn request_governance_adopt(&mut self) {
        let Some(conflict) = &self.governance_conflict else {
            return;
        };
        if !conflict.can_adopt {
            self.status = conflict
                .restriction
                .clone()
                .unwrap_or_else(|| "this conflict cannot be adopted".to_owned());
            return;
        }
        let Some(candidate) = conflict.candidates.get(self.governance_selected) else {
            return;
        };
        self.governance_resolution_request = Some(GovernanceResolutionRequest::Adopt {
            selected: candidate.proposal,
        });
        self.governance_conflict_open = false;
    }

    pub fn request_governance_branch(&mut self) {
        let Some(conflict) = &self.governance_conflict else {
            return;
        };
        if !conflict.can_branch {
            self.status = conflict
                .restriction
                .clone()
                .unwrap_or_else(|| "this conflict cannot be branched".to_owned());
            return;
        }
        self.governance_resolution_request = Some(GovernanceResolutionRequest::Branch {
            candidates: conflict
                .candidates
                .iter()
                .map(|candidate| candidate.proposal)
                .collect(),
        });
        self.governance_conflict_open = false;
    }

    pub fn open_compendium(&mut self) {
        self.compendium_open = true;
    }

    pub fn close_compendium(&mut self) {
        self.compendium_open = false;
        self.compendium_search = cambium::TextInput::default();
    }

    pub fn clear_compendium_search(&mut self) {
        self.compendium_search = cambium::TextInput::default();
        self.compendium_scroll = 0.0;
    }

    pub fn compendium_escape(&mut self) {
        if self.compendium_selected.is_some() {
            self.back_to_index();
        } else {
            self.close_compendium();
        }
    }

    pub fn sort_compendium(&mut self, col: usize) {
        if self.compendium_sort.0 == col {
            self.compendium_sort.1 = !self.compendium_sort.1;
        } else {
            self.compendium_sort = (col, false);
        }
        self.compendium_scroll = 0.0;
    }

    pub fn open_entry(&mut self, key: String) {
        self.compendium_selected = Some(key);
    }

    pub fn set_compendium_tab(&mut self, tab: CompendiumTab) {
        self.compendium_tab = tab;
        self.compendium_selected = None;
        self.compendium_sort = (0, false);
        self.compendium_scroll = 0.0;
        self.compendium_search = cambium::TextInput::default();
    }

    pub fn scroll_compendium(&mut self, dy: f32, max: f32) {
        self.compendium_scroll = (self.compendium_scroll + dy).clamp(0.0, max);
    }

    pub fn back_to_index(&mut self) {
        self.compendium_selected = None;
    }

    pub fn sync_selection_rows(&mut self) {
        let mode = EditMode::ALL
            .iter()
            .position(|m| *m == self.mode)
            .unwrap_or(0);
        point_selection(&mut self.mode_selection, mode);

        let party = self.viewer.clone().unwrap_or_else(|| "dm".to_owned());
        let pace = self.world.pace(&party);
        point_selection(
            &mut self.pace_selection,
            PACE_PCTS.iter().position(|p| *p == pace).unwrap_or(1),
        );

        let stance = self
            .selected_token
            .or_else(|| self.map.tokens.first().map(|t| t.id))
            .and_then(|id| self.map.stances.get(&id).cloned())
            .unwrap_or_default();
        point_selection(
            &mut self.stance_selection,
            STANCE_KEYS
                .iter()
                .position(|k| *k == stance)
                .unwrap_or(STANCE_KEYS.len() - 1),
        );

        self.compendium_tabs.selected = CompendiumTab::ALL
            .iter()
            .position(|t| *t == self.compendium_tab)
            .unwrap_or(0);
    }
}
