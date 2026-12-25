use cosmograph::{Execution, Session, history::Saved};
use std::{collections::VecDeque, sync::{Mutex, PoisonError}};

const HELD: usize = 4;

static WORLDS: Mutex<VecDeque<(String, Session)>> = Mutex::new(VecDeque::new());

fn follows(world: &Session, saved: &Saved) -> bool {
    world.branch == saved.branch && world.sim.state().tick <= saved.tick
        && saved.entries.starts_with(&world.entries) && *world.sim.genesis() == saved.genesis
}

pub(super) fn load(saved: Saved, mode: Execution) -> Result<Session, String> {
    let key = cosmograph::digest(&(format!("{mode:?}"), &saved));
    let held = |key: &str| {
        let mut worlds = WORLDS.lock().unwrap_or_else(PoisonError::into_inner);
        let at = worlds.iter().position(|(k, _)| k == key)?;
        let found = worlds.remove(at)?;
        let session = found.1.clone();
        worlds.push_front(found);
        Some(session)
    };
    if let Some(session) = held(&key) {
        return Ok(session);
    }
    let prior = {
        let worlds = WORLDS.lock().unwrap_or_else(PoisonError::into_inner);
        worlds.iter().map(|(_, world)| world).filter(|world| world.sim.mode() == mode && follows(world, &saved))
            .max_by_key(|world| world.entries.len()).cloned()
    };
    let session = match prior.and_then(|world| world.load_after(&saved).ok()) {
        Some(session) => session,
        None => Session::load(saved, mode)?,
    };
    let mut worlds = WORLDS.lock().unwrap_or_else(PoisonError::into_inner);
    worlds.push_front((key, session.clone()));
    worlds.truncate(HELD);
    Ok(session)
}
