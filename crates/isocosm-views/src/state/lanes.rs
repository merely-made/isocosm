use super::*;

impl UiState {
    pub fn start_command(&mut self) {
        self.command_active = true;
        self.command_draft = cambium::TextInput::default();
        self.command_results.clear();
        self.status = "> command (enter run, esc cancel)".to_owned();
    }

    pub fn command_cancel(&mut self) {
        self.command_active = false;
        self.command_draft = cambium::TextInput::default();
        self.status = "command cancelled".to_owned();
    }

    pub fn command_submit(&mut self) {
        let input = self.command_draft.text().trim().to_owned();
        self.command_active = false;
        self.command_draft = cambium::TextInput::default();
        if input.is_empty() {
            return;
        }
        match crate::command::parse(&input) {
            crate::command::Command::Spawn(query) => self.spawn_query(&query),
            crate::command::Command::Gen(kind) => self.start_generator(&kind),
            crate::command::Command::Choose {
                seed,
                domain,
                prompt,
            } => self.choose_generator(seed, domain, prompt),
            crate::command::Command::Find(query) => self.find_query(&query),
            crate::command::Command::Roll(expr) => {
                if expr.trim().is_empty() {
                    self.status = "roll what? e.g. >roll 2d6+3".to_owned();
                } else {
                    self.roll_dice(&expr);
                }
            },
            crate::command::Command::Time(ticks) => self.pass_time(ticks),
            crate::command::Command::Help => {
                self.status = "commands: >spawn >gen >choose >find >roll >time".to_owned();
            },
            crate::command::Command::Unknown(verb) => {
                self.status = format!("unknown command: {verb} (try >help)");
            },
        }
    }

    pub fn spawn_query(&mut self, query: &str) {
        if !self.can_edit_inventory {
            self.status = "spawning requires the host".to_owned();
            return;
        }
        match self.resolve_bestiary(query) {
            Some(key) => self.spawn_monster(&key),
            None => self.status = format!("no monster matches '{query}'"),
        }
    }

    pub(crate) fn resolve_bestiary(&self, query: &str) -> Option<String> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return None;
        }
        let by = |pred: &dyn Fn(&MonsterRow) -> bool| {
            self.bestiary
                .iter()
                .find(|m| pred(m))
                .map(|m| m.key.clone())
        };
        by(&|m| m.key.to_ascii_lowercase() == q)
            .or_else(|| by(&|m| m.name.to_ascii_lowercase() == q))
            .or_else(|| by(&|m| m.name.to_ascii_lowercase().contains(&q)))
            .or_else(|| by(&|m| m.key.to_ascii_lowercase().contains(&q)))
    }

    pub fn start_generator(&mut self, kind: &str) {
        if !self.can_edit_inventory {
            self.status = "generation requires the host".to_owned();
            return;
        }
        let k = kind.trim().to_ascii_lowercase();
        if k.is_empty() {
            self.status = "generate what? e.g. >gen npc".to_owned();
            return;
        }
        let idx = self.generator_choices.iter().position(|c| {
            let suffix =
                c.id.rsplit(':')
                    .next()
                    .unwrap_or(&c.id)
                    .to_ascii_lowercase();
            suffix == k || suffix.contains(&k) || c.name.to_ascii_lowercase().contains(&k)
        });
        match idx {
            Some(i) => {
                self.generator_selected = i;
                self.generator_preview = None;
                self.generator_locks.clear();
                self.generator_open = true;
                self.generation_request = Some(GenerationRequest::Generate);
                self.status = format!("generating {}", self.generator_choices[i].name);
            },
            None => self.status = format!("no generator matches '{kind}'"),
        }
    }

    pub fn choose_generator(&mut self, seed: String, domain: String, prompt: String) {
        if !self.can_edit_inventory {
            self.status = "generation requires the host".to_owned();
            return;
        }
        if self.generator_choices.is_empty() {
            self.status = "no generator packs loaded".to_owned();
            return;
        }
        self.generator_selection_request = Some(GeneratorSelectionRequest {
            seed,
            domain,
            prompt,
        });
        self.status = "selecting a generator from the local receipt".to_owned();
    }

    pub fn find_query(&mut self, query: &str) {
        let q = query.trim().to_ascii_lowercase();
        self.command_results.clear();
        if q.is_empty() {
            self.status = "find what? e.g. >find sword".to_owned();
            return;
        }
        const CAP: usize = 12;
        let mut out = Vec::new();
        for m in &self.bestiary {
            if m.name.to_ascii_lowercase().contains(&q) || m.key.to_ascii_lowercase().contains(&q) {
                out.push(format!("monster · {} ({})", m.name, m.key));
            }
        }
        for i in &self.items {
            if i.name.to_ascii_lowercase().contains(&q) {
                out.push(format!("item · {}", i.name));
            }
        }
        for s in &self.spells {
            if s.name.to_ascii_lowercase().contains(&q) {
                out.push(format!("spell · {}", s.name));
            }
        }
        let total = out.len();
        out.truncate(CAP);
        if total > CAP {
            out.push(format!("… and {} more", total - CAP));
        }
        self.command_results = out;
        self.status = if total == 0 {
            format!("no matches for '{query}'")
        } else {
            format!(
                "{total} match{} for '{query}'",
                if total == 1 { "" } else { "es" }
            )
        };
    }

    pub fn start_compose(&mut self) {
        self.composing = true;
        self.whisper_draft = cambium::TextInput::default();
        self.status = "whisper (enter send, esc cancel)".to_owned();
    }

    pub fn compose_cancel(&mut self) {
        self.composing = false;
        self.whisper_draft = cambium::TextInput::default();
        self.status = "whisper cancelled".to_owned();
    }

    pub fn compose_send(&mut self) {
        let text = self.whisper_draft.text().trim().to_owned();
        self.composing = false;
        self.whisper_draft = cambium::TextInput::default();
        if text.is_empty() {
            return;
        }
        let target = self
            .whisper_target
            .clone()
            .unwrap_or_else(|| "table".to_owned());
        self.push_message(format!("to {target}: {text}"));
        self.whisper_outbox.push((target, text));
        self.status = "whisper sent".to_owned();
    }

    pub fn receive_whisper(&mut self, from: &str, text: &str) {
        self.push_message(format!("from {from}: {text}"));
        self.status = format!("whisper from {from}");
    }

    pub fn cycle_whisper_target(&mut self) {
        let names = &self.connected_players;
        if names.is_empty() {
            self.whisper_target = None;
            return;
        }
        self.whisper_target = match &self.whisper_target {
            None => Some(names[0].clone()),
            Some(cur) => {
                let i = names.iter().position(|n| n == cur);
                match i {
                    Some(i) if i + 1 < names.len() => Some(names[i + 1].clone()),
                    _ => None,
                }
            },
        };
    }
}
