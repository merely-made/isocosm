use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub state: State,
    pub issued: u128,
    pub conserved: u128,
    pub seal: Key,
}

impl Saved {
    fn snapshot_seal(&self, image: &Snapshot) -> Key {
        crate::digest(&(
            "cosmograph/snapshot/8", self.version, &self.genesis_digest, &self.branch,
            self.movement, self.life_history, self.tick, self.state_hash, &self.entries,
            &self.checkpoints, image.issued, image.conserved, &image.state,
        ))
    }

    pub(super) fn check_header(&self) -> Result<(Movement, LifeHistory)> {
        check_version(self.version)?;
        if self.version == 6 && self.genesis.rules.continuity.is_some() {
            return Err("legacy saves cannot opt into biological continuity".into());
        }
        if (self.version == SAVE_VERSION) != self.snapshot.is_some() {
            return Err("save version and snapshot disagree".into());
        }
        if crate::digest(&self.genesis) != self.genesis_digest {
            return Err("save version or genesis digest mismatch".into());
        }
        if self.tick < self.genesis.started || self.state_hash != self.witness.digest() {
            return Err("save state hash mismatch".into());
        }
        self.movement.zip(self.life_history)
            .ok_or_else(|| "save version, movement or life-history semantics mismatch".into())
    }

    pub(super) fn check_image(&self) -> Result<()> {
        let Some(image) = &self.snapshot else { return Ok(()) };
        if image.state.tick != self.tick || Some(image.state.movement) != self.movement {
            return Err("snapshot tick or movement differs from save".into());
        }
        if self.snapshot_seal(image) != image.seal {
            return Err("snapshot or retained history was changed".into());
        }
        image.state.population.validate(self.genesis.rules.limits.entities)
    }
}

fn check_version(version: u32) -> Result<()> {
    match version {
        6 | CONTINUITY_SAVE_VERSION | SAVE_VERSION => Ok(()),
        1..=5 => Err(format!("native save v{version} is retired; oldest supported version is v6")),
        _ => Err(format!("unsupported native save version {version}")),
    }
}

impl Session {
    pub fn same_authority(&self, other: &Self) -> bool {
        (std::sync::Arc::ptr_eq(&self.sim.genesis, &other.sim.genesis)
            || self.sim.genesis == other.sim.genesis)
            && self.sim.state == other.sim.state
            && self.sim.issued == other.sim.issued && self.sim.conserved == other.sim.conserved
            && self.branch == other.branch && self.life_history == other.life_history
            && self.entries == other.entries && self.checkpoints == other.checkpoints
    }

    pub fn save(&self) -> Saved {
        let witness = self.sim.witness();
        let mut saved = Saved {
            version: SAVE_VERSION,
            movement: Some(self.sim.state.movement),
            life_history: Some(self.life_history),
            genesis: self.sim.genesis.as_ref().clone(),
            genesis_digest: crate::digest(&self.sim.genesis),
            branch: self.branch.clone(),
            entries: self.entries.clone(),
            tick: self.sim.state.tick,
            state_hash: witness.digest(),
            witness,
            checkpoints: self.checkpoints.clone(),
            snapshot: None,
        };
        let mut image = Box::new(Snapshot {
            state: self.sim.state.clone(),
            issued: self.sim.issued,
            conserved: self.sim.conserved,
            seal: Key::new(),
        });
        image.state.population.restrict(&self.sim.kept());
        image.seal = saved.snapshot_seal(&image);
        saved.snapshot = Some(image);
        saved
    }

    pub fn load_json(json: &[u8], mode: Execution) -> Result<Self> {
        #[derive(Deserialize)]
        struct Header { version: u32 }
        let parse = |e: serde_json::Error| e.to_string();
        check_version(serde_json::from_slice::<Header>(json).map_err(parse)?.version)?;
        Self::load(serde_json::from_slice(json).map_err(parse)?, mode)
    }

    pub fn load(mut saved: Saved, mode: Execution) -> Result<Self> {
        let (_, life_history) = saved.check_header()?;
        if saved.snapshot.is_none() {
            return Self::replay_save(saved, mode);
        }
        saved.check_image()?;
        let image = saved.snapshot.take().unwrap();
        let mut session = Self::new(saved.genesis, mode)?;
        session.sim.state = image.state;
        session.sim.issued = image.issued;
        session.sim.conserved = image.conserved;
        if session.sim.matter() != image.conserved {
            return Err("snapshot matter differs from its accounts".into());
        }
        if let Some(d) = first_divergence(&saved.witness, &session.sim.witness()) {
            return Err(format!("save state diverges first at {}", d.label));
        }
        session.branch = saved.branch;
        session.entries = saved.entries;
        session.checkpoints = saved.checkpoints;
        session.life_history = life_history;
        Ok(session)
    }

    pub fn replay_save(saved: Saved, mode: Execution) -> Result<Self> {
        let (movement, life_history) = saved.check_header()?;
        let session = Self::replay(
            saved.genesis.clone(), saved.branch.clone(), saved.entries.clone(), saved.tick,
            mode, movement, None, &[], |_, _| Ok(()),
        )?;
        session.verify(&saved)?;
        saved.check_image()?;
        Ok(Self { life_history, ..session })
    }
}
