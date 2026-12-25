use super::*;

const ABOVE_FEET: i64 = 4;
const BELOW_ROOF: i64 = 7;
const EYE_MARGIN: f32 = 1.;

impl Shown {
    pub fn seen(&self, at: Cell) -> bool {
        self.lid.is_none_or(|lid| at[1] < lid)
    }

    pub(super) fn hidden_above(&self, hit: Hit) -> bool {
        self.material(hit.open()) != 0
    }

    pub(super) fn covered(&self, column: [i64; 2]) -> bool {
        self.top(column[0], column[1]).is_some_and(|top| self.lid.is_some_and(|lid| top >= lid))
    }

    pub(super) fn open_distance(&self, from: [f32; 3], along: [f32; 3], most: f32) -> f32 {
        let blocked = |away: &f32| {
            let at = [0, 1, 2].map(|k| (from[k] + along[k] * away).floor() as i32);
            self.ground.material(at).is_some_and(|material| material != 0)
        };
        let steps = (0..=(most * 2.) as i32).map(|step| step as f32 / 2.);
        match steps.into_iter().find(blocked) {
            Some(away) => (away - EYE_MARGIN * self.feet() as f32).max(0.),
            None => most,
        }
    }
}

impl UiState {
    pub(crate) fn toggle_cutaway(&mut self) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        let lid = match shown.lid {
            Some(_) => None,
            None => Some(self.lid_for(&shown)),
        };
        self.cut_at(lid);
    }

    pub(crate) fn move_cutaway(&mut self, by: i64) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        if let Some(lid) = shown.lid {
            self.cut_at(Some(lid + by * shown.feet()));
        }
    }

    pub(crate) fn choose_person(&mut self, body: u64) {
        self.table_map.select(body);
        let Some(shown) = self.table_map.shown.clone() else { return };
        if shown.lid.is_some() && shown.person(body).is_some_and(|person| person.at.is_some()) {
            self.cut_at(Some(self.lid_for(&shown)));
        }
    }

    pub(super) fn keep_cutaway(&mut self, held: Option<&Shown>, shown: &Shown) {
        let feet = |shown: &Shown| Some(shown.person(self.table_map.selected?)?.at?[1]);
        let Some(lid) = shown.lid else { return };
        let before = held.filter(|held| held.map.site == shown.map.site);
        match (before, before.and_then(feet), feet(shown)) {
            (Some(_), Some(was), Some(now)) if was != now => self.cut_at(Some(lid + now - was)),
            (None, _, Some(now)) | (_, None, Some(now)) => self.cut_at(Some(now + ABOVE_FEET * shown.feet())),
            (None, _, None) => self.cut_at(None),
            _ => {},
        }
    }

    fn lid_for(&self, shown: &Shown) -> i64 {
        let chosen = self.table_map.selected.and_then(|body| shown.person(body)?.at);
        if let Some(at) = chosen {
            return at[1] + ABOVE_FEET * shown.feet();
        }
        let [x, z] = self.table_map.camera.column(shown);
        // Only exposed faces are disclosed. A submerged bed and the two
        // faces of a stone crossing can all be separated by missing cells.
        // Find the first gap with headroom, then use its own ceiling, not
        // the top of a pitched roof, to decide how much wall to leave.
        let feet = shown.feet();
        let above = ABOVE_FEET * feet;
        let mut floor: Option<i64> = None;
        for y in shown.map.datum..shown.map.ceiling {
            if shown.material([x, y, z]) == 0 {
                continue;
            }
            if let Some(base) = floor.filter(|base| y > *base + above) {
                return (base + 1 + above).max(y + 1 - BELOW_ROOF * feet);
            }
            floor = Some(y);
        }
        floor.map_or(shown.map.ceiling, |base| base + 1 + above)
    }

    fn cut_at(&mut self, lid: Option<i64>) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        let lid = lid.map(|lid| lid.clamp(shown.map.datum + 1, shown.map.ceiling));
        if lid == shown.lid {
            return;
        }
        self.table_map.lid = lid;
        self.table_map.hover = None;
        self.table_map.press = None;
        self.table_map.shown = self.table_map.recut(&shown).map(Rc::new).or(Some(shown));
    }
}
