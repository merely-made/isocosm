use eponym_play::{NativeHandoff,timed_action::TimedActionSession};
use eponym_play::contract::mode::{SpatialBindingInput,actions::ActionConfig};

pub fn take_timed(owner:TimedActionSession,spatial:&SpatialBindingInput,actions:&ActionConfig)
    -> Result<NativeHandoff,(TimedActionSession,String)> {
    owner.into_native_mode(spatial,actions)
}
