#![cfg(feature = "endpoint")]

use cosmograph::Session;
use isocosm_native::founding::{Blank, BlankTable, Land, PackSet};

fn living() -> BlankTable {
    Blank {
        living: true,
        name: "Vale".into(),
        seed: 3,
        edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: Land::Flat,
    }
    .found()
    .unwrap()
}

#[test]
fn only_the_certified_opening_can_be_offered_as_a_campaign() {
    use cosmograph::{Command, Execution};
    use cosmograph_host::founding::{Purpose, campaign, found};
    let BlankTable {
        session,
        sections,
        host,
    } = living();
    let original = session.save();
    let witness = campaign::witness(&session, &sections, host).unwrap();
    assert_eq!(session.sim.state().tick, session.sim.genesis().started);
    assert_eq!(session.save(), original);
    assert_eq!(witness.census().new_lives, 0);
    let offer = |s, sections, proof| campaign::admit(s, sections, host, proof);
    assert!(offer(session.clone(), sections.clone(), None).is_err());
    assert!(
        found(
            original.genesis.clone(),
            Execution::Grouped,
            Purpose::Head,
            None
        )
        .is_err()
    );
    let mut changed = sections.clone();
    changed.get_mut("vtt").unwrap().push(b' ');
    assert!(offer(session.clone(), changed, Some(&witness)).is_err());
    let other = Session::load(original, Execution::Individuals).unwrap();
    assert!(offer(other, sections.clone(), Some(&witness)).is_err());
    let mut changed = session.clone();
    changed.command(Command::DailyRunning(false)).unwrap();
    assert!(campaign::witness(&changed, &sections, host).is_err());
    assert!(offer(changed, sections.clone(), Some(&witness)).is_err());
    let mut awake = session.clone();
    let site = *awake.sim.settled_places().iter().next().unwrap();
    let other = awake.command(Command::Join).unwrap();
    let guest = other.strip_prefix("participant:").unwrap().parse().unwrap();
    awake
        .attach_window(
            guest,
            "vtt".into(),
            cosmograph::attention::WindowAttention {
                examined: Some(cosmograph::attention::Region::Site(site)),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(awake.sim.settled_places().len(), 2);
    assert!(
        matches!(campaign::witness(&awake, &sections, host), Err(e) if e.contains("did not settle"))
    );
    let mut divergent = session.clone();
    divergent.entries[0].outcome.push('!');
    assert!(campaign::witness(&divergent, &sections, host).is_err());
    assert!(offer(session, sections, Some(&witness)).is_ok());
}

#[test]
fn stopping_twice_preserves_the_remaining_life_clock_and_calendar() {
    use cosmograph::{Command, Execution};
    let mut paused = living().session;
    let mut active = paused.clone();
    let epoch = paused.sim.state().tick;
    let mut skipped = 0;
    for (elapsed, gap) in [(17, 43830), (48, 1441)] {
        active.advance(elapsed).unwrap();
        paused.advance(elapsed).unwrap();
        let now = active.sim.state().tick;
        paused.command(Command::DailyRunning(false)).unwrap();
        paused.advance(gap).unwrap();
        skipped += gap;
        let frozen = Session::load(paused.save(), Execution::Grouped).unwrap();
        assert_eq!(frozen.sim.biological_tick(), now);
        assert_eq!(frozen.sim.state().tick, now + skipped);
        paused = frozen;
        paused.command(Command::DailyRunning(true)).unwrap();
        assert_eq!(paused.entries.last().unwrap().tick, now + skipped);
        assert_eq!(paused.sim.biological_tick(), now);
        assert_eq!(
            cosmograph::digest(&paused.sim.state().population),
            cosmograph::digest(&active.sim.state().population)
        );
        assert_eq!(paused.sim.state().through, active.sim.state().through);
        assert_eq!(paused.sim.state().settled, active.sim.state().settled);
    }
    assert_eq!(paused.entries.first().unwrap().tick, epoch);
    assert_eq!(
        Session::load(paused.save(), Execution::Grouped)
            .unwrap()
            .sim
            .state_hash(),
        paused.sim.state_hash()
    );
}

#[test]
fn a_stopped_campaign_travels_in_the_table_file() {
    use cosmograph::{Command, Execution};
    use cosmograph_host::world::World;
    use isonetry::family::{FamilyHost, FamilyLedgerLimits, FamilyLimits, SessionId};

    let folder = std::env::temp_dir().join(format!("living-transfer-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let source = folder.join("original.cosm");
    let copy = folder.join("imported.cosm");
    let made = living();
    let saved = {
        let host = FamilyHost::create_file(
            &source,
            SessionId([93; 16]),
            World::with_sections(made.session, made.sections),
            FamilyLimits::default(),
            FamilyLedgerLimits::default(),
        )
        .unwrap();
        let world = host.world();
        world.advance(3).unwrap();
        world.command(Command::DailyRunning(false)).unwrap();
        world.advance(43_830).unwrap();
        world.save().unwrap()
    };
    std::fs::copy(&source, &copy).unwrap();
    {
        let imported = FamilyHost::resume_file(
            &copy,
            Execution::Grouped,
            FamilyLimits::default(),
            FamilyLedgerLimits::default(),
        )
        .unwrap();
        let world = imported.world();
        assert_eq!(world.save().unwrap(), saved);
        world.command(Command::DailyRunning(true)).unwrap();
        world.advance(1).unwrap();
        assert_eq!(
            world.session().unwrap().sim.biological_tick(),
            saved.native.genesis.started + 4
        );
    }
    std::fs::remove_dir_all(&folder).unwrap();
}
