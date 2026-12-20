pub use eponym_play::fixtures::session::{Fixture, advance_motion};

pub fn timed_action_world() -> Fixture {
    eponym_play::fixtures::session::timed_action_world_solving(
        eponym_motion::SOLVER,
    )
}

use super::{SceneHandle, SceneModel};

pub trait FixtureScene {
    fn scene(&self) -> SceneHandle;
}

impl FixtureScene for Fixture {
    fn scene(&self) -> SceneHandle {
        SceneModel::new(self.action.session().clone(), self.keeper).into_handle()
    }
}
