use super::*;

const CLICK: f32 = 6.;

impl UiState {
    pub(crate) fn map_size(&self) -> (f32, f32) {
        let (width, height) = self.viewport;
        let width = width - page::SIDE_W;
        (width.max(200.).floor(), (height - page::TOP_H).max(200.).floor())
    }

    pub(crate) fn map_view(&self) -> Option<SlabCamera> {
        let (width, height) = self.map_size();
        let camera = self.table_map.camera;
        match self.follow_from() {
            Some((target, away)) => camera.third_person(target, away, width / height),
            None => camera
                .slab(width / height)
                .map(|c| c.with_sightline(self.map_sightline())),
        }
    }

    pub(crate) fn map_sightline(&self) -> Option<isometer::SightlineCut> {
        if !self.table_map.sightline_cut || self.follow_from().is_some() {
            return None;
        }
        let shown = self.table_map.shown.as_ref()?;
        let body = self.table_map.selected?;
        let person = shown.person(body)?;
        let at = person.at.filter(|at| shown.seen(*at))?;
        let [x, y, z] = shown.local(at).map(|v| v as f32);
        let feet = shown.feet() as f32;
        Some(isometer::SightlineCut {
            target: [x + 0.5, y + 3.0 * feet, z + 0.5],
            // Subject radius (~1.0 cell) + 2 cells margin per D20.
            radius: 3.0 * feet,
        })
    }

    fn follow_from(&self) -> Option<([f32; 3], f32)> {
        let target = self.follow_target()?;
        let shown = self.table_map.shown.as_ref()?;
        let eyes=self.table_map.first_person && self.vtt_selected_projection=="eponym:next-life";
        Some((target, if eyes {0.0} else {self.table_map.camera.distance(shown, target)}))
    }

    pub(crate) fn map_haze(&self) -> Option<f32> {
        self.follow_from().map(|(_, away)| self.table_map.camera.haze(away))
    }

    pub(crate) fn map_through_eyes(&self) -> Option<u64> {
        let (_, away) = self.follow_from()?;
        self.table_map.selected.filter(|_| self.table_map.camera.through_eyes(away))
    }

    pub(crate) fn map_pixel(&self, point: [f32; 3]) -> Option<(f32, f32)> {
        let (width, height) = self.map_size();
        let [x, y] = self.map_view()?.ndc_of(point)?;
        (x.abs() <= 1. && y.abs() <= 1.)
            .then_some(((x + 1.) * width / 2., (1. - y) * height / 2.))
    }

    pub(crate) fn map_hit(&self, (x, y): (f32, f32)) -> Option<Hit> {
        let (width, height) = self.map_size();
        let ndc = [x * 2. / width - 1., 1. - y * 2. / height];
        let shown = self.table_map.shown.as_ref()?;
        let view = self.map_view()?;
        let (from, along) = view.trace()?.ray_at(ndc)?;
        camera::strike_with_sightline(shown, from, along, view.sightline, view.forward)
    }

    fn map_person_at(&self, (x, y): (f32, f32)) -> Option<u64> {
        let shown = self.table_map.shown.as_ref()?;
        let near = shown.map.people.iter().filter_map(|person| {
            let at = person.at.filter(|at| shown.seen(*at))?;
            let [px, py, pz] = shown.local(at).map(|v| v as f32 + 0.5);
            let (_, feet) = self.map_pixel([px, py - 0.5, pz])?;
            let (_, head) = self.map_pixel([px, py + 5.5, pz])?;
            let (middle_x, middle_y) = self.map_pixel([px, py + 2.5, pz])?;
            let tall = (feet - head).abs().max(1.);
            let (dx, dy) = ((middle_x - x) / (tall * 0.35), (middle_y - y) / (tall * 0.6));
            let away = dx * dx + dy * dy;
            (away <= 1.).then_some((away, person.body))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, body)| body)
    }

    pub(crate) fn map_hover(&mut self, at: Option<(f32, f32)>) {
        self.table_map.hover = at.and_then(|at| self.map_hit(at));
    }

    pub(crate) fn map_press(&mut self, at: (f32, f32)) {
        let hit = self.map_hit(at);
        self.table_map.hover = hit;
        if self.aim_on_map(hit.map(|h|(h.at,h.open()))) {
            self.table_map.press = None;
            return;
        }
        if let Some(dropping) = self.table_map.dropping {
            if let Some(hit) = hit {
                self.drop_person(dropping, hit);
            }
            return;
        }
        if self.table_map.side == Side::Build {
            self.table_map.press = hit.map(|from| Press::Build { from });
            return;
        }
        let person = self.map_person_at(at);
        if let Some(body) = person {
            self.choose_person(body);
        }
        self.table_map.press = match person {
            Some(body) => Some(Press::Person { body, from: at }),
            None => self.follow_target().is_none().then_some(Press::Pan { at }),
        };
    }

    pub(crate) fn map_pan_from(&mut self, at: (f32, f32)) {
        self.table_map.press = Some(Press::Pan { at });
    }

    pub(crate) fn map_drag(&mut self, at: (f32, f32)) {
        match self.table_map.press {
            Some(Press::Pan { at: from }) => {
                let (_, height) = self.map_size();
                let delta = (at.0 - from.0, at.1 - from.1);
                self.table_map.camera.pan(delta, height);
                self.table_map.press = Some(Press::Pan { at });
                self.page_map();
            },
            Some(_) => self.table_map.hover = self.map_hit(at),
            None => {},
        }
    }

    pub(crate) fn map_release(&mut self, at: (f32, f32)) {
        match self.table_map.press.take() {
            Some(Press::Build { from }) => {
                let to = self.map_hit(at).unwrap_or(from);
                self.build_stroke(from, to);
            },
            Some(Press::Person { body, from }) => {
                let dragged = (at.0 - from.0).hypot(at.1 - from.1) > CLICK;
                let elsewhere = dragged && self.map_person_at(at) != Some(body);
                if let Some(hit) = self.map_hit(at).filter(|_| elsewhere) {
                    self.move_person(body, hit);
                }
            },
            _ => {},
        }
    }

    pub(crate) fn map_walk(&mut self, at: (f32, f32)) {
        let (Some(body), Some(hit)) = (self.table_map.selected, self.map_hit(at)) else {
            return;
        };
        if self.table_map.side == Side::People {
            self.move_person(body, hit);
        }
    }

    fn standing(&self, hit: Hit) -> Option<Cell> {
        let shown = self.table_map.shown.as_ref()?;
        let mut at = hit.open();
        while at[1] > shown.map.datum && shown.material([at[0], at[1] - 1, at[2]]) == 0 {
            at[1] -= 1;
        }
        (shown.within(at) && shown.material(at) == 0).then_some(at)
    }

    fn move_person(&mut self, body: u64, hit: Hit) {
        match self.standing(hit) {
            Some(at) => self.move_to(body, at),
            None => self.status = "Nobody can stand there.".into(),
        }
    }

    pub(super) fn move_to(&mut self, body: u64, at: Cell) {
        self.walk_to(body, at, None);
    }

    pub(super) fn walk_to(&mut self, body: u64, at: Cell, heading: Option<(Cell, [i64; 2])>) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        if shown.map.turn == Some(body) {
            let reach = i64::from(shown.map.cells_per_square.max(1));
            let near = |step: &(Cell, String, String)| {
                (0..3).map(|k| (step.0[k] - at[k]).abs()).max().unwrap_or(0)
            };
            let ahead = |step: &(Cell, String, String)| {
                heading.is_none_or(|(from, [x, z])| {
                    let [dx, dz] = [step.0[0] - from[0], step.0[2] - from[2]];
                    dx * x + dz * z > 0 && (dx * z - dz * x).abs() * 2 <= reach
                })
            };
            let steps = self.encounter_steps(shown.map.site).into_iter();
            let steps = steps.filter(|step| near(step) <= reach && ahead(step));
            if let Some((_, card, action)) = steps.min_by_key(|step| near(step)) {
                self.request_encounter(card, action);
                return;
            }
            if heading.is_some() && !shown.map.gm {
                self.status = "Your turn has no move that way.".into();
                return;
            }
        }
        let mut going = serde_json::json!({ "body": body, "at": at });
        if shown.map.gm && shown.person(body).is_some_and(|person| person.at.is_none()) {
            going["site"] = shown.map.site.into();
        }
        self.request_map("vtt.map-move", going);
    }

    fn drop_person(&mut self, dropping: Dropping, hit: Hit) {
        let (Some(at), Some(shown)) = (self.standing(hit), self.table_map.shown.clone()) else {
            return;
        };
        self.table_map.dropping = None;
        match dropping {
            Dropping::File => self.place_file(shown.map.site, at),
            Dropping::Corner => self.mark_corner(shown.map.site, hit.at),
            Dropping::Held(body) => self.move_person(body, hit),
            Dropping::New => {
                let person = self.new_person(shown.map.site, at, shown.map.gm.then_some(shown.map.me));
                self.request_map("vtt.map-add", person);
            },
        }
    }

    fn new_person(&mut self, site: u64, at: Cell, gm: Option<u64>) -> serde_json::Value {
        let name = self.table_map.name.text().trim().to_owned();
        self.table_map.name = Default::default();
        let look = self.table_map.look.clone();
        self.table_map.look = crate::appearance::LookDraft::new(&look.sprite);
        let appearance = look.chosen();
        let mut tags = vec![format!("{}{}", crate::appearance::LOOK_TAG, look.sprite)];
        let me = self.table_map.shown.as_ref().map(|shown| shown.map.me);
        let player = match gm {
            Some(me) => self.table_map.mine.then_some(me),
            None => me,
        };
        if player.is_some() {
            tags.push("player-character".into());
        }
        serde_json::json!({
            "name": name, "tags": tags, "site": site, "at": at, "player": player,
            "appearance": appearance,
        })
    }

    pub(crate) fn start_newcomer(&mut self) {
        if self.table_map.name.text().trim().is_empty() {
            self.status = "Give them a name first.".into();
            return;
        }
        self.status.clear();
        self.table_map.dropping = Some(Dropping::New);
    }

    pub(crate) fn join_map(&mut self) {
        let name = self.table_map.name.text().trim().to_owned();
        if name.is_empty() {
            self.status = "Give them a name first.".into();
            return;
        }
        let look = self.table_map.look.clone();
        self.table_map.look = crate::appearance::LookDraft::new(&look.sprite);
        let joining = serde_json::json!({
            "name": name, "look": look.sprite, "appearance": look.chosen(),
        });
        self.table_map.name = Default::default();
        self.request_map("vtt.map-join", joining);
    }

    pub fn map_name_entered(&mut self) {
        if self.table_map.shown.is_some() { self.start_newcomer() } else { self.join_map() }
    }
}
