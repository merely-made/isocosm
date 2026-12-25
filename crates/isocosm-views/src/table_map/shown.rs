use super::*;

pub(crate) struct Shown {
    pub cut: (u64, u64),
    pub card: String,
    pub actions: Vec<String>,
    pub map: TableMap,
    pub objects: Vec<MapObject>,
    pub ground: Rc<Ground>,
    pub lid: Option<i64>,
    pub origin: Cell,
    pub serial: u64,
    whole: Rc<Ground>,
}

fn half_of(map: &TableMap) -> i64 {
    (0..2).map(|k| (map.max[k] - map.min[k] + 1) / 2).max().unwrap_or(0)
}

impl Shown {
    pub fn feet(&self) -> i64 {
        self.map.cells_per_foot()
    }

    pub fn half(&self) -> i64 {
        half_of(&self.map)
    }

    pub fn length(&self, cells: i64) -> String {
        let feet = self.feet();
        match (cells / feet, cells % feet * 12 / feet) {
            (whole, 0) => format!("{whole} ft"),
            (0, inches) => format!("{inches} in"),
            (whole, inches) => format!("{whole} ft {inches} in"),
        }
    }

    pub fn offers(&self, action: &str) -> bool {
        self.actions.iter().any(|offered| offered == action)
    }

    pub fn local(&self, at: Cell) -> [i32; 3] {
        [0, 1, 2].map(|k| (at[k] - self.origin[k]) as i32)
    }

    pub fn world(&self, at: [i32; 3]) -> Cell {
        [0, 1, 2].map(|k| i64::from(at[k]) + self.origin[k])
    }

    pub fn material(&self, at: Cell) -> u8 {
        palette::plain(self.whole.material(self.local(at)).unwrap_or(0))
    }

    pub fn person(&self, body: u64) -> Option<&MapPerson> {
        self.map.people.iter().find(|person| person.body == body)
    }

    pub fn person_at(&self, at: Cell) -> Option<&MapPerson> {
        self.map.people.iter().find(|person| person.at == Some(at))
    }

    pub fn taken(&self, at: Cell, body: u64) -> bool {
        self.map.people.iter().any(|person| person.at == Some(at) && person.body != body)
    }

    pub fn top(&self, x: i64, z: i64) -> Option<i64> {
        self.highest(&self.whole, x, z)
    }

    pub fn floor(&self, x: i64, z: i64) -> Option<i64> {
        self.highest(&self.ground, x, z)
    }

    fn highest(&self, ground: &Ground, x: i64, z: i64) -> Option<i64> {
        let solid = |y: &i64| ground.material(self.local([x, *y, z])).is_some_and(|held| held != 0);
        (self.map.datum..self.map.ceiling).rev().find(solid)
    }

    pub fn within(&self, at: Cell) -> bool {
        let (min, max) = (self.map.min, self.map.max);
        (min[0]..max[0]).contains(&at[0]) && (min[1]..max[1]).contains(&at[2])
    }
}

fn value<'a>(card: &'a VttCardView, label: &str) -> Option<&'a str> {
    let held = card.values.iter().find(|value| value.label == label)?;
    Some(held.value.as_str())
}

fn painted(map: &TableMap, origin: Cell, cells: Vec<(Cell, u16)>) -> Vec<([i32; 3], u8)> {
    let key = |material: u16| map.materials.get(usize::from(material)).map_or("", String::as_str);
    let covered: HashSet<Cell> = cells.iter().map(|(at, _)| *at).collect();
    let placed = cells.into_iter().map(|(at, material)| {
        let bare = !covered.contains(&[at[0], at[1] + 1, at[2]]);
        let slot = match key(material) {
            "world:soil" if bare => palette::TURF,
            _ => palette::index(material),
        };
        let built = !key(material).starts_with("world:");
        let local = [0, 1, 2].map(|k| (at[k] - origin[k]) as i32);
        (local, palette::shaded(slot, at, map.cells_per_square, built))
    });
    placed.collect()
}

impl TableMapUi {
    pub(super) fn read(&mut self, view: &VttProjectionView) -> Option<Shown> {
        let mut head = None;
        let mut objects = Vec::new();
        let mut chunks = HashMap::new();
        self.open = Default::default();
        for card in &view.cards {
            if let Some(text) = value(card, MAP_VALUE) {
                head = Some((card, serde_json::from_str::<TableMap>(text).ok()?));
            } else if let Some(text) = value(card, OPEN_VALUE) {
                self.open = serde_json::from_str(text).ok()?;
            } else if let Some(text) = value(card, OBJECTS_VALUE) {
                objects = serde_json::from_str(text).ok()?;
            } else if let Some(text) = value(card, CHUNK_VALUE) {
                let chunk = match self.chunks.get(text) {
                    Some(kept) => kept.clone(),
                    None => {
                        let chunk: MapChunk = serde_json::from_str(text).ok()?;
                        if !chunk.fits() {
                            return None;
                        }
                        Rc::new(chunk)
                    },
                };
                chunks.insert(text.to_owned(), chunk);
            }
        }
        self.chunks = chunks;
        let (card, map) = head?;
        let origin = [
            map.min[0] + half_of(&map),
            map.datum,
            map.min[1] + half_of(&map),
        ];
        let height = map.ceiling - map.datum;
        if !(0..=4096).contains(&height) || (0..2).any(|k| !(0..=WIDEST_VIEW).contains(&(map.max[k] - map.min[k]))) {
            return None;
        }
        let (whole, ground) = self.grounds(&map, &objects, origin)?;
        self.serial = self.serial.wrapping_add(1);
        Some(Shown {
            cut: (view.epoch, view.revision),
            card: card.id.clone(),
            actions: card.actions.iter().map(|action| action.id.clone()).collect(),
            map,
            objects,
            ground,
            lid: self.lid,
            origin,
            serial: self.serial,
            whole,
        })
    }

    fn grounds(
        &self,
        map: &TableMap,
        objects: &[MapObject],
        origin: Cell,
    ) -> Option<(Rc<Ground>, Rc<Ground>)> {
        let written = |cells: Vec<([i32; 3], u8)>| {
            let mut ground = Ground::empty(half_of(map) as i32, 0);
            ground.write(cells).ok()?;
            Some(Rc::new(ground))
        };
        let terrain = self.chunks.values().flat_map(|chunk| chunk.cells());
        let resting = objects.iter().flat_map(|object| object.cells.iter().copied());
        let mut cells = painted(map, origin, terrain.chain(resting).collect());
        let Some(lid) = self.lid else {
            let whole = written(cells)?;
            return Some((whole.clone(), whole));
        };
        let whole = written(cells.clone())?;
        cells.retain(|(at, _)| i64::from(at[1]) + origin[1] < lid);
        Some((whole, written(cells)?))
    }

    pub(super) fn recut(&mut self, shown: &Shown) -> Option<Shown> {
        let (whole, ground) = self.grounds(&shown.map, &shown.objects, shown.origin)?;
        self.serial = self.serial.wrapping_add(1);
        Some(Shown {
            cut: shown.cut,
            card: shown.card.clone(),
            actions: shown.actions.clone(),
            map: shown.map.clone(),
            objects: shown.objects.clone(),
            ground,
            lid: self.lid,
            origin: shown.origin,
            serial: self.serial,
            whole,
        })
    }
}
