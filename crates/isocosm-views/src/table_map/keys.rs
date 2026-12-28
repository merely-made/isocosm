use super::*;

impl UiState {
    pub(crate) fn map_steps(&self) -> Vec<Cell> {
        let Some(shown) = &self.table_map.shown else { return Vec::new() };
        self.encounter_steps(shown.map.site).into_iter().map(|(at, ..)| at).collect()
    }

    pub(crate) fn page_map(&mut self) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        let span = shown.map.max[0] - shown.map.min[0];
        if span >= shown.map.side || self.vtt_action_request.is_some() {
            return;
        }
        let followed = self.follow_target().is_some();
        let centre = match self.table_map.selected.and_then(|body| shown.person(body)?.at) {
            Some(at) if followed => [at[0], at[2]],
            _ => self.table_map.camera.column(&shown),
        };
        let far = (0..2).any(|k| {
            let middle = (shown.map.min[k] + shown.map.max[k]) / 2;
            let edge = centre[k] < span / 2 || centre[k] > shown.map.side - span / 2;
            (centre[k] - middle).abs() > span / 4 && !(edge && (middle - centre[k]).abs() <= span / 2)
        });
        let crossed = camera::crossing(centre, shown.map.side, shown.map.neighbours, shown.feet());
        if let Some((site, at)) = crossed.filter(|_| !followed) {
            self.request_map("vtt.map-look", serde_json::json!({ "site": site, "at": at }));
            return;
        }
        let clamped = centre.map(|v| v.clamp(0, shown.map.side - 1));
        if far && self.table_map.looked != Some(clamped) {
            self.table_map.looked = Some(clamped);
            self.request_map(
                "vtt.map-look",
                serde_json::json!({ "site": shown.map.site, "at": clamped }),
            );
        }
    }

    pub fn map_key(&mut self, key: &str, command: bool) -> bool {
        if !self.table_map_shown() {
            return false;
        }
        let step = self.table_map.camera.half * 0.2;
        let walk = match key {
            "w" | "W" | "up" => Some((1, 0)),
            "s" | "S" | "down" => Some((-1, 0)),
            "a" | "A" | "left" => Some((0, -1)),
            "d" | "D" | "right" => Some((0, 1)),
            _ => None,
        };
        let walk = walk.filter(|_| !command && self.follow_target().is_some());
        if let Some((ahead, right)) = walk {
            self.walk_step(ahead, right);
            return true;
        }
        match (key, command) {
            ("z", true) => self.request_map("vtt.map-undo", serde_json::Value::Null),
            ("y" | "Z", true) => self.request_map("vtt.map-redo", serde_json::Value::Null),
            (_, true) => return false,
            ("f" | "F", _) => self.toggle_follow(),
            ("g" | "G", _) => self.table_map.sightline_cut = !self.table_map.sightline_cut,
            ("c", _) => self.toggle_cutaway(),
            ("[", _) => self.move_cutaway(-2),
            ("]", _) => self.move_cutaway(2),
            ("q", _) => self.table_map.camera.turn(-1),
            ("e", _) => self.table_map.camera.turn(1),
            ("=" | "+", _) => self.table_map.camera.zoom(-1.),
            ("-", _) => self.table_map.camera.zoom(1.),
            ("left", _) => self.table_map.camera.slide([-step, 0.]),
            ("right", _) => self.table_map.camera.slide([step, 0.]),
            ("up", _) => self.table_map.camera.slide([0., step]),
            ("down", _) => self.table_map.camera.slide([0., -step]),
            ("escape", _) => {
                self.table_map.press = None;
                self.table_map.dropping = None;
            },
            ("b", _) if self.table_map.shown.as_ref().is_some_and(|s| s.map.build) => {
                self.table_map.side = match self.table_map.side {
                    Side::Build => Side::People,
                    _ => Side::Build,
                };
            },
            (digit, _) => {
                let tool = digit.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                let Some(tool) = tool.and_then(|n| Tool::ALL.get(n)) else {
                    return false;
                };
                if self.table_map.side != Side::Build {
                    return false;
                }
                self.table_map.tool.tool = *tool;
            },
        }
        self.page_map();
        true
    }
}
