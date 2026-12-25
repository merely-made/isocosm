use cosmograph::{
    Command, Execution, Session, asserted::Assertion, history::Saved, simulation::Genesis,
};
use cosmograph_host::{founding::{Offered, Purpose}, world::World};
use std::fmt;

mod commands;
mod loaded;
mod contract;
pub use contract::ContractError;

mod borrowed;
pub use borrowed::{WindowReading, submit_contract_assertions};
pub(crate) use borrowed::unforged;

mod characters;
pub use characters::{CharacterAdmission, RecipeBinding, admit_character};
mod placement;
pub(crate) use placement::PlacementGeometry;
pub use placement::{CharacterControl, CharacterPlacement, ControlBinding, ParticipantInput,
    PlacementWindow, PositionBinding,CharacterSpatialPlacement,SpatialSense};
pub mod standing;
pub mod eye;
mod game;
pub use game::{AdmissionBatch, Passage, GameBindings, submit_game, submit_game_as, submit_game_access,
    submit_game_access_with_roster, submit_external_table_access};
#[cfg(feature = "endpoint")]
pub(crate) use game::{Input, submit_game_input};
mod shared_roster;
pub use shared_roster::{SharedRosterInput, bind_shared_player};
pub(crate) use shared_roster::at_the_table;
pub mod seats;
pub use seats::{NAME_LIMIT, SeatAction, SeatInput, Seats};
pub mod edit_rights;
pub use edit_rights::{EditRight, Hand, Ops, Scope};
pub mod edits;
pub mod hunks;
pub use edits::{EditInput, TableEdit, submit_edit};
mod footing;
pub use footing::cells_per_foot;
mod map_people;
pub use map_people::{
    JoinMap, join_map, NewCharacter, OPEN_TAG, create_character,
    open_to_players, person_lineage, standing};
pub(crate) use map_people::keep_standing;
pub mod appearance;
pub use appearance::{Appearances, CharacterAppearance, set_appearance};
mod map_moves;
pub use map_moves::{MoveCharacter, move_character, set_aside};
#[cfg(feature = "endpoint")]
pub(crate) use map_moves::settle_in;
#[cfg(feature = "endpoint")]
pub(crate) use map_people::{HIGHEST, arrivals, create_character_as, in_region, lift, stand};
pub mod handoff;
pub use handoff::{AnswerAsk, AssignCharacter, LendCharacter, answer_ask, assign_character, lend_character};
mod movement;
pub use movement::{seat_controls, submit_table};
pub(crate) use movement::current_access;
pub mod party;
pub mod joint_journey;
mod table;
pub mod time;
pub use time::submit_time;
pub mod overmap;
pub mod hooks;
pub use hooks::{goal_hooks, submit_hook};
pub mod pack;
pub mod storylets;
pub mod physical_map;
pub mod institutions;
pub mod items;
pub use items::{ProjectCarryPolicy,ProjectCarryConfig,ProjectCustodyWitness,ProjectLocation,
    submit_project_carry_config,current_project};
pub mod graft;

mod reading;
pub use reading::{Geography, Reading, place_readings, places, polity_readings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Founding,
    Assertion {
        index: usize,
    },
    Load,
    Command { index: usize },
    Advance,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayError {
    pub phase: Phase,
    pub reason: String,
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.phase, self.reason)
    }
}

impl std::error::Error for ReplayError {}

#[derive(Clone, Debug)]
pub struct Replay {
    session: Session,
}

impl Replay {
    pub fn from_assertions(
        genesis: Genesis,
        assertions: &[Assertion],
        mode: Execution,
    ) -> Result<Self, ReplayError> {
        Self::from_assertions_for(genesis, assertions, mode, Purpose::Head, None)
    }

    pub fn from_bench_assertions(
        genesis: Genesis, assertions: &[Assertion], mode: Execution,
    ) -> Result<Self, ReplayError> {
        Self::from_assertions_for(genesis, assertions, mode, Purpose::Bench, None)
    }

    pub(crate) fn from_assertions_for(
        genesis: Genesis, assertions: &[Assertion], mode: Execution,
        purpose: Purpose, offered: Option<Offered<'_>>,
    ) -> Result<Self, ReplayError> {
        let world = cosmograph_host::founding::found(genesis, mode, purpose, offered)
            .map_err(|reason| ReplayError { phase: Phase::Founding, reason })?;
        Self::from_world_commands(world, assertions.iter().cloned().map(Command::Assert))
    }

    pub(crate) fn from_world_commands(
        world: World, commands: impl IntoIterator<Item = Command>,
    ) -> Result<Self, ReplayError> {
        for (index, command) in commands.into_iter().enumerate() {
            world.command(command).map_err(|reason| ReplayError {
                phase: Phase::Assertion { index }, reason,
            })?;
        }
        let (session, _) = world.into_parts().map_err(|reason| ReplayError {
            phase: Phase::Founding, reason,
        })?;
        Ok(Self { session })
    }

    pub fn load(saved: Saved, mode: Execution) -> Result<Self, ReplayError> {
        loaded::load(saved, mode)
            .map(|session| Self { session })
            .map_err(|reason| ReplayError {
                phase: Phase::Load,
                reason,
            })
    }

    pub fn with_assertions(&self, assertions: &[Assertion]) -> Result<Self, ReplayError> {
        Self::apply(self.session.clone(), assertions)
    }

    fn apply(mut session: Session, assertions: &[Assertion]) -> Result<Self, ReplayError> {
        for (index, assertion) in assertions.iter().enumerate() {
            session
                .command(Command::Assert(assertion.clone()))
                .map_err(|reason| ReplayError {
                    phase: Phase::Assertion { index },
                    reason,
                })?;
        }
        Ok(Self { session })
    }

    pub fn reading(&self) -> Reading<'_> {
        Reading::new(&self.session)
    }

    pub fn save(&self) -> Saved {
        self.session.save()
    }
}
