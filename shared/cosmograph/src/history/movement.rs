use super::*;

impl Session {
    pub fn new_with_movement(genesis: Genesis, mode: Execution, movement: Movement) -> Result<Self> {
        let mut session = Self::new(genesis, mode)?;
        session.sim.state.movement = movement;
        Ok(session)
    }
}
