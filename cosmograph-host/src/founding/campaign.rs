use crate::world::World;
use cosmograph::{Execution, Session, schema::Id};
use std::collections::BTreeMap;

type Sections = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Census {
    pub opening: u64,
    pub survivors: u64,
    pub new_lives: u64,
    pub losses: u64,
}

pub struct Witness {
    opening: String,
    execution: Execution,
    census: Census,
}

impl Witness {
    pub fn census(&self) -> Census {
        self.census
    }
}

fn residents(session: &Session, before: Id) -> u64 {
    session
        .sim
        .state()
        .population
        .groups
        .iter()
        .filter(|(_, group)| {
            let life = &group.entity;
            life.alive && life.authored.is_none() && !cosmograph::directing::is_participant(life)
        })
        .map(|(&first, group)| group.count.min(before.saturating_sub(first)))
        .sum()
}

fn settled(session: &mut Session, host: Id) -> Result<(), String> {
    let sim = &mut session.sim;
    if let Some(why) = sim.daily_refusal() {
        return Err(why);
    }
    let seat = sim
        .window_for(host, "vtt")
        .ok_or("the campaign needs a host window")?;
    let (_, _, attention) = sim.attention_window(host, seat.id())?;
    let Some(cosmograph::attention::Region::Site(site)) = attention.examined else {
        return Err("the host must be looking at a region".into());
    };
    let asleep = sim.settled_places();
    if sim.daily_running() != Some(true)
        || !sim.daily_unread().is_empty()
        || sim.daily_tally().refused != 0
        || asleep.is_empty()
        || !sim.state().sites.contains_key(&site)
        || asleep.contains(&site)
        || asleep.len() + 1 != sim.state().sites.len()
    {
        return Err(format!(
            "the campaign did not settle outside the host region: {:?}",
            sim.daily_unread()
        ));
    }
    Ok(())
}

pub fn witness(session: &Session, sections: &Sections, host: Id) -> Result<Witness, String> {
    let genesis = session.sim.genesis();
    if !genesis
        .founding
        .as_ref()
        .is_some_and(|f| f.ecology && f.real_time && f.played.is_none())
        || genesis.rules.daily.is_none()
        || session.sim.state().tick != genesis.started
        || !["vtt", "isocosm-native:campaign", "isocosm-native:edition"]
            .iter()
            .all(|key| sections.get(*key).is_some_and(|bytes| !bytes.is_empty()))
    {
        return Err("expected a newly seated living campaign with its edition".into());
    }
    let execution = session.sim.mode();
    let saved = session.save();
    let mut trial = Session::load(saved.clone(), execution)?;
    settled(&mut trial, host)?;
    let boundary = trial.sim.state().population.next_id;
    let opening = residents(&trial, boundary);
    trial.advance(1)?;
    if trial.sim.state().tick <= genesis.started {
        return Err("the campaign did not advance".into());
    }
    settled(&mut trial, host)?;
    let advanced = trial.save();
    let mut replay = Session::replay_save(advanced.clone(), execution)?;
    settled(&mut replay, host)?;
    if replay.save() != advanced {
        return Err("living campaign replay diverged".into());
    }
    let survivors = residents(&trial, boundary);
    let new_lives = residents(&trial, Id::MAX) - survivors;
    Ok(Witness {
        opening: cosmograph::digest(&(saved, sections, host)),
        execution,
        census: Census {
            opening,
            survivors,
            new_lives,
            losses: opening.saturating_sub(survivors),
        },
    })
}

pub fn admit(
    session: Session,
    sections: Sections,
    host: Id,
    witness: Option<&Witness>,
) -> Result<World, String> {
    let witness = witness.ok_or("a living campaign needs its own joint witness")?;
    if session.sim.mode() != witness.execution
        || cosmograph::digest(&(session.save(), &sections, host)) != witness.opening
    {
        return Err("the witness names another campaign opening or execution".into());
    }
    Ok(World::with_sections(session, sections))
}
