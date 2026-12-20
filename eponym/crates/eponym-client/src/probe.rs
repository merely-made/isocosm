use eponym_play::walking::{WALKER_HEIGHT, step};
use isometer::core::snapshot::{self, hash_bytes};
use serde::{Deserialize, Serialize};

use crate::room::{Room, RoomError};

#[rustfmt::skip]
pub const TRACE: [[i32; 2]; 64] = [
    [ 1,  0], [ 1,  0], [ 1,  0], [ 1,  0], [ 1,  0], [ 1,  0], [ 1,  0], [ 1,  0],
    [ 0,  1], [ 0,  1], [ 0,  1], [ 0,  1], [ 0,  1], [ 0,  1], [ 0,  1], [ 0,  1],
    [-1,  0], [-1,  0], [-1,  0], [-1,  0], [-1,  0], [-1,  0], [-1,  0], [-1,  0],
    [ 0, -1], [ 0, -1], [ 0, -1], [ 0, -1], [ 0, -1], [ 0, -1], [ 0, -1], [ 0, -1],
    [ 1,  1], [ 1,  1], [ 1,  1], [ 1,  1], [ 1,  1], [ 1,  1], [ 1,  1], [ 1,  1],
    [-1, -1], [-1, -1], [-1, -1], [-1, -1], [-1, -1], [-1, -1], [-1, -1], [-1, -1],
    [-1,  1], [-1,  1], [-1,  1], [-1,  1], [-1,  1], [-1,  1], [-1,  1], [-1,  1],
    [ 1, -1], [ 1, -1], [ 1, -1], [ 1, -1], [ 1, -1], [ 1, -1], [ 1, -1], [ 1, -1],
];

pub const TICKS: usize = TRACE.len();

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Save {
    pub seed: u64,
    pub ground_hash: u64,
    pub tick: usize,
    pub at: [i32; 3],
    pub log: Vec<[i32; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeError {
    Room(RoomError),
    GroundDiverged,
    Encode,
    Decode,
}

#[derive(Clone, Debug)]
pub struct Probe {
    room: Room,
    tick: usize,
    at: [i32; 3],
    log: Vec<[i32; 3]>,
}

impl Probe {
    pub fn new(seed: u64) -> Result<Self, ProbeError> {
        let room = Room::grow(seed).map_err(ProbeError::Room)?;
        let at = room.stance;
        Ok(Self {
            room,
            tick: 0,
            at,
            log: vec![at],
        })
    }

    pub fn room(&self) -> &Room {
        &self.room
    }

    pub fn tick_count(&self) -> usize {
        self.tick
    }

    pub fn at(&self) -> [i32; 3] {
        self.at
    }

    pub fn log(&self) -> &[[i32; 3]] {
        &self.log
    }

    pub fn running(&self) -> bool {
        self.tick < TICKS
    }

    pub fn heading(&self) -> [i32; 2] {
        TRACE[self.tick.saturating_sub(1).min(TICKS - 1)]
    }

    pub fn advance(&mut self) -> bool {
        if !self.running() {
            return false;
        }
        let [dx, dz] = TRACE[self.tick];
        let toward = [self.at[0] + dx, self.at[1], self.at[2] + dz];
        self.at = step(self.room.world.volume(), self.at, toward);
        debug_assert!(
            self.room.ground.stands(self.at, WALKER_HEIGHT),
            "step left the body unstandable at {:?}",
            self.at
        );
        self.log.push(self.at);
        self.tick += 1;
        true
    }

    pub fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            if !self.advance() {
                break;
            }
        }
    }

    pub fn hash(&self) -> u64 {
        hash_bytes(&snapshot::encode(&self.log).expect("a position log always encodes"))
    }

    pub fn ground_hash(&self) -> u64 {
        hash_bytes(&snapshot::encode(&self.room.ground).expect("ground always encodes"))
    }

    pub fn save(&self) -> Result<Vec<u8>, ProbeError> {
        let save = Save {
            seed: self.room.seed,
            ground_hash: self.ground_hash(),
            tick: self.tick,
            at: self.at,
            log: self.log.clone(),
        };
        snapshot::encode(&save).map_err(|_| ProbeError::Encode)
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, ProbeError> {
        let save: Save = snapshot::decode(bytes).map_err(|_| ProbeError::Decode)?;
        let room = Room::grow(save.seed).map_err(ProbeError::Room)?;
        let probe = Self {
            room,
            tick: save.tick,
            at: save.at,
            log: save.log,
        };
        if probe.ground_hash() != save.ground_hash {
            return Err(ProbeError::GroundDiverged);
        }
        Ok(probe)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::room::SEED;

    #[test]
    fn a_run_visits_more_than_one_voxel_and_stays_in_the_room() {
        let mut probe = Probe::new(SEED).unwrap();
        probe.run(TICKS);
        assert_eq!(probe.tick_count(), TICKS);
        assert_eq!(probe.log().len(), TICKS + 1);

        let distinct: std::collections::BTreeSet<_> = probe.log().iter().collect();
        assert!(distinct.len() > 4, "the trace barely moved: {distinct:?}");

        let (low, high) = probe.room().interior();
        for at in probe.log() {
            for axis in 0..3 {
                assert!(
                    at[axis] >= low[axis] && at[axis] <= high[axis],
                    "the body left the room at {at:?}"
                );
            }
        }
    }

    #[test]
    fn the_trace_ends_pressed_against_walls() {
        let mut probe = Probe::new(SEED).unwrap();
        probe.run(TICKS);
        let held = probe
            .log()
            .windows(2)
            .filter(|pair| pair[0] == pair[1])
            .count();
        assert!(held > 0, "no tick was refused; the walls did nothing");
    }
}
