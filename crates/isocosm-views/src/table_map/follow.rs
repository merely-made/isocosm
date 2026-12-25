use super::*;

const HEADROOM: i64 = 4;
const CLIMB: i64 = 2;

impl Shown {
    pub(super) fn step_from(&self, from: Cell, [dx, dz]: [i64; 2]) -> Option<Cell> {
        let (x, z) = (from[0] + dx, from[2] + dz);
        if !self.within([x, from[1], z]) {
            return None;
        }
        let empty = |y: i64| self.material([x, y, z]) == 0;
        let feet = self.feet();
        let top = (from[1] + CLIMB * feet).min(self.map.ceiling - 1);
        let y = (self.map.datum..=top).rev().find(|y| {
            (*y..(*y).max(from[1]) + HEADROOM * feet).all(empty)
                && (*y == self.map.datum || !empty(*y - 1))
        })?;
        Some([x, y, z])
    }

    pub(super) fn leaves_by(&self, from: Cell, [dx, dz]: [i64; 2]) -> Option<u8> {
        let (x, z) = (from[0] + dx, from[2] + dz);
        let side = self.map.side;
        [z < 0, x >= side, z >= side, x < 0].iter().position(|past| *past).map(|side| side as u8)
    }

    pub(super) fn edge_near(&self, at: Cell) -> Option<u8> {
        let last = self.map.side - 1;
        let away = [at[2], last - at[0], last - at[2], at[0]];
        (0..4u8)
            .filter(|side| away[usize::from(*side)] <= EDGE_REACH * self.feet())
            .filter(|side| !self.map.gm || self.map.neighbours[usize::from(*side)].is_some())
            .min_by_key(|side| {
                let side = usize::from(*side);
                (self.map.neighbours[side].is_none(), away[side])
            })
    }
}

impl UiState {
    pub(crate) fn follow_target(&self) -> Option<[f32; 3]> {
        if !self.table_map.follow {
            return None;
        }
        let shown = self.table_map.shown.as_ref()?;
        let at = shown.person(self.table_map.selected?)?.at?;
        let [x, y, z] = shown.local(at).map(|v| v as f32);
        Some([x + 0.5, y + 3. * shown.feet() as f32, z + 0.5])
    }

    pub(crate) fn toggle_follow(&mut self) {
        if self.table_map.follow {
            if let Some(target) = self.follow_target() {
                self.table_map.camera.centre = target;
            }
            self.table_map.follow = false;
            return;
        }
        let placed = self.table_map.shown.as_ref().is_some_and(|shown| {
            self.table_map.selected.and_then(|body| shown.person(body)?.at).is_some()
        });
        if !placed {
            self.status = "Choose a character on the map to follow.".into();
            return;
        }
        self.status.clear();
        self.table_map.follow = true;
        self.table_map.press = None;
        self.page_map();
    }

    pub(super) fn walk_step(&mut self, ahead: i64, right: i64) {
        let Some(shown) = self.table_map.shown.clone() else { return };
        let Some(body) = self.table_map.selected else { return };
        let Some(person) = shown.person(body) else { return };
        let Some(from) = person.at else { return };
        if !shown.map.gm && !person.players.contains(&shown.map.me) {
            self.status = "That is not your character.".into();
            return;
        }
        let [x, z] = self.table_map.camera.heading();
        let along = [x * ahead - z * right, z * ahead + x * right];
        let square = shown.map.cells_per_square.max(1);
        let (mut at, mut free) = (from, from);
        for taken in 1..=square * 2 {
            let Some(next) = shown.step_from(at, along) else { break };
            at = next;
            if !shown.taken(at, body) {
                free = at;
                if taken >= square {
                    break;
                }
            }
        }
        let bound = person.fighting && !shown.map.gm;
        let known = |side: &u8| shown.map.neighbours[usize::from(*side)].is_some();
        let out = shown.leaves_by(at, along).filter(|side| free == from || !bound && known(side));
        self.status.clear();
        match out {
            Some(_) if bound => self.status = "Nobody leaves the region in a fight.".into(),
            Some(side) => {
                self.request_map("vtt.map-move", serde_json::json!({ "body": body, "over": side }));
            },
            None if free == from => self.status = "Something is in the way.".into(),
            None => self.walk_to(body, free, Some((from, along))),
        }
    }

    pub(crate) fn page_followed(&mut self) {
        if let Some(target) = self.follow_target() {
            self.table_map.camera.centre = target;
            self.page_map();
        }
    }
}
