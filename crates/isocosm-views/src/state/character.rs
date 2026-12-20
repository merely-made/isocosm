use super::*;

impl UiState {
    pub fn open_character(&mut self) {
        if !self.can_edit_inventory {
            self.status = "character creation requires the host".to_owned();
            return;
        }
        self.look = crate::appearance::LookDraft::new(&self.look.sprite);
        self.character_open = true;
        self.look_open = false;
    }

    pub fn close_character(&mut self) {
        self.character_open = false;
    }

    pub fn create_character(&mut self) {
        if !self.can_edit_inventory {
            self.status = "character creation requires the host".to_owned();
            return;
        }
        let name = self.character_name.text().trim();
        if name.is_empty() {
            self.status = "enter a character name".to_owned();
            return;
        }
        let owner = self.character_owner.text().trim();
        let Some(at) = self.available_spawn_tile() else {
            self.status = "no free tile for a character".to_owned();
            return;
        };
        let token = Token {
            id: self.next_token_id(),
            at,
            facing: Facing::South,
            sprite: self.look.sprite.clone(),
            owner: (!owner.is_empty()).then(|| owner.to_owned()),
        };
        self.character_create_request = Some(CharacterCreateRequest {
            token,
            name: name.to_owned(),
            appearance: self.look.appearance.clone(),
        });
        self.character_open = false;
        self.status = format!("creating {name}");
    }
}
