use cosmograph::{
    Simulation,
    schema::Id,
    spatial::{ArrivalGeometry, Handback, Pose, embodiment, foraging::FoodRoute},
};

pub const STEPS_PER_MINUTE: u32 = 60;

const MILLI: u128 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub edge: usize,
    pub fraction: u32,
}

#[derive(Clone, Debug)]
pub struct Walk {
    actor: Id,
    site: Id,
    body_revision: u64,
    terrain_revision: cosmograph::schema::Key,
    route: FoodRoute,
    speed: u64,
    minute_us: u64,
    taken: u32,
}

impl Walk {
    pub fn begin(sim: &Simulation, actor: Id, walk: &str) -> Result<Option<Self>, String> {
        let rules = &sim.genesis().rules;
        let speed = rules.speed.ok_or("a foreground walk needs the world's speed")?;
        let e = sim.state().population.get(actor).ok_or("walker absent")?;
        let doc = e.body.as_ref().ok_or("walker has no body")?;
        let site = sim.state().spatial_poses.get(&actor).ok_or("walker is not posed")?.site;
        let Some(target) = sim.meal_target(actor, walk) else { return Ok(None) };
        let Some(route) = sim.route_to_meal(actor, walk, target)?.route.filter(|r| r.path.len() > 1) else {
            return Ok(None);
        };
        Ok(Some(Self {
            actor,
            site,
            body_revision: e.body_revision,
            terrain_revision: sim.terrain_revision(),
            route,
            speed: speed.of(doc),
            minute_us: rules.tick_microseconds(),
            taken: 0,
        }))
    }

    pub fn route(&self) -> &FoodRoute {
        &self.route
    }

    pub fn taken(&self) -> u32 {
        self.taken
    }

    pub fn actor(&self) -> Id {
        self.actor
    }

    fn edges(&self) -> usize {
        self.route.path.len() - 1
    }

    fn travelled(&self, n: u32) -> u128 {
        u128::from(self.speed) * u128::from(self.minute_us) * u128::from(n)
            / (u128::from(STEPS_PER_MINUTE) * 1_000_000)
    }

    pub fn at(&self, n: u32) -> Step {
        let milli = self.travelled(n.min(STEPS_PER_MINUTE));
        let end = self.edges() as u128 * MILLI;
        if milli >= end {
            return Step { edge: self.edges(), fraction: 0 };
        }
        Step { edge: (milli / MILLI) as usize, fraction: (milli % MILLI) as u32 }
    }

    pub fn step(&mut self) -> Option<Step> {
        if self.taken >= STEPS_PER_MINUTE {
            return None;
        }
        self.taken += 1;
        Some(self.at(self.taken))
    }

    pub fn stance(&self, n: u32) -> &Pose {
        &self.route.path[self.at(n).edge]
    }

    pub fn cells(&self, n: u32) -> usize {
        self.at(n).edge
    }

    pub fn handback(&self, sim: &Simulation, n: u32) -> Result<Option<Handback>, String> {
        let at = self.at(n).edge;
        if at == 0 {
            return Ok(None);
        }
        let pose = self.route.path[at].clone();
        let t = sim.genesis().rules.spatial_templates.as_ref().ok_or("walking needs templates")?;
        let contacts = if at == self.edges() { vec![self.route.target] } else { Vec::new() };
        Ok(Some(Handback {
            actor: self.actor,
            site: self.site,
            body_revision: self.body_revision,
            terrain_revision: self.terrain_revision.clone(),
            geometry: ArrivalGeometry {
                window: embodiment::site_window(t, pose.at),
                eye: std::array::from_fn(|k| pose.at[k] + t.eye[k]),
                pose,
                places: t.places,
            },
            contacts,
            exertion: None,
        }))
    }
}

pub fn foreground_minute(sim: &Simulation, participant: Id, walk: &str) -> Result<Vec<Handback>, String> {
    let mut out = Vec::new();
    for actor in sim.foreground(participant) {
        let Some(w) = Walk::begin(sim, actor, walk).ok().flatten() else { continue };
        if let Some(h) = w.handback(sim, STEPS_PER_MINUTE)? {
            out.push(h);
        }
    }
    Ok(out)
}

pub fn world_foreground_walks(sim: &Simulation, participant: Id) -> Vec<Walk> {
    let rules = &sim.genesis().rules;
    let Some(t) = rules.spatial_templates.as_ref().filter(|_| rules.foreground_walks && rules.speed.is_some()) else {
        return Vec::new();
    };
    sim.foreground(participant).into_iter()
        .filter_map(|actor| t.foraging.keys().find_map(|walk| Walk::begin(sim, actor, walk).ok().flatten()))
        .collect()
}

pub fn world_foreground_minute(sim: &Simulation, participant: Id) -> Result<Vec<Handback>, String> {
    walk_handbacks(sim, &world_foreground_walks(sim, participant))
}

pub fn walk_handbacks(sim: &Simulation, walks: &[Walk]) -> Result<Vec<Handback>, String> {
    let mut out = Vec::new();
    for walk in walks {
        out.extend(walk.handback(sim, STEPS_PER_MINUTE)?);
    }
    Ok(out)
}
