use super::{Beat, Id, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub struct Swim<'a> {
    pub beat: &'a Beat,
    pub function: &'a str,
    pub strength: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passage {
    pub admitted: BTreeSet<Id>,
    pub blocked: BTreeSet<Id>,
}

impl Passage {
    pub fn contest(room: usize, attempts: &[Swim<'_>]) -> Result<Self> {
        let mut seen = BTreeSet::new();
        let mut tiers = BTreeMap::<u64, Vec<Id>>::new();
        let mut pulse = None;
        for Swim {
            beat,
            function,
            strength,
        } in attempts
        {
            let key = (beat.tick, beat.pulse);
            if *pulse.get_or_insert(key) != key {
                return Err("passage claims span different pulses".into());
            }
            if !seen.insert(beat.actor) {
                return Err("one life claims the same passage twice".into());
            }
            if beat.sounded().any(|f| f == *function) {
                tiers.entry(*strength).or_default().push(beat.actor);
            }
        }
        let mut answer = Self::default();
        let mut free = room;
        for actors in tiers.into_values().rev() {
            if actors.len() <= free {
                free -= actors.len();
                answer.admitted.extend(actors);
            } else {
                free = 0;
                answer.blocked.extend(actors);
            }
        }
        Ok(answer)
    }
}
