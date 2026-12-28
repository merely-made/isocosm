#![cfg(feature = "endpoint")]

use cosmograph::Execution;
use cosmograph_host::world::World;
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle, Seat};
use isocosm_native::founding::{Blank, Land, PackSet};
use isocosm_native::ruleset::{self, Action, Log, State};
use isonetry::family::{FamilyHost, FamilyLedgerLimits, FamilyLimits, SessionId};
use std::path::{Path, PathBuf};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("isocosm-long-campaign-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn logged(host: &FamilyHost) -> State {
    host.read(|_, sections| State::read(sections).unwrap().unwrap())
        .unwrap()
}

fn roll(host: &mut FamilyHost, participant: u64) -> usize {
    host.drain_records();
    let world = host.world();
    world
        .product_sections(world.cut().unwrap(), |session, sections| {
            let access = OrdinaryAccess {
                participant: ParticipantHandle(participant),
                seat: Seat::Dm,
                subject: session.sim.plays(participant).map(EntityHandle),
            };
            let mut next = sections.clone();
            let dice = Action::Roll {
                dice: "2d6+3".into(),
            };
            ruleset::apply(session, &mut next, access, &dice, &[])?;
            Ok(((), next))
        })
        .unwrap();
    host.drain_records()
        .iter()
        .map(|record| record.encode().unwrap().len())
        .sum()
}

fn reopen(path: &Path) -> FamilyHost {
    FamilyHost::resume_file(
        path,
        Execution::Grouped,
        FamilyLimits::default(),
        FamilyLedgerLimits::default(),
    )
    .unwrap()
}

#[test]
fn a_campaign_with_thousands_of_log_entries_is_saved_reopened_and_continued() {
    let founded = Blank {
        living: false,
        name: "Harrow Vale".into(),
        seed: 7,
        edition: PackSet::bundled("5e-srd").unwrap(),
        regions: [2, 2],
        land: Land::ALL[0],
    }
    .found()
    .unwrap();
    let participant = founded.host;
    let mut sections = founded.sections;
    let mut state = State::new(7);
    for number in 0..4000 {
        state.log.push(Log {
            by: participant,
            tick: 0,
            action: Action::Roll { dice: "d20".into() },
            note: format!("Roll {number}: {}", "the party presses on. ".repeat(10)),
            rolls: Vec::new(),
        });
    }
    let stored = serde_json::to_vec(&state).unwrap();
    assert!(stored.len() > 1_048_576);
    sections.insert(ruleset::SECTION.into(), stored);

    let folder = Folder::new();
    let path = folder.0.join("campaign.cosm");
    let mut host = FamilyHost::create_file(
        &path,
        SessionId([23; 16]),
        World::with_sections(founded.session, sections),
        FamilyLimits::default(),
        FamilyLedgerLimits::default(),
    )
    .unwrap();
    roll(&mut host, participant);
    for _ in 0..20 {
        assert!(roll(&mut host, participant) < 128 * 1024);
    }
    let before = logged(&host);
    drop(host);

    let mut host = reopen(&path);
    assert_eq!(logged(&host), before);
    for _ in 0..20 {
        roll(&mut host, participant);
    }
    drop(host);
    let after = logged(&reopen(&path));
    assert_eq!(after.entries_made(), 4041);
    assert!(after.log.len() < 4000);
    assert!(serde_json::to_vec(&after.log).unwrap().len() < 900 * 1024);
    assert_eq!(
        after.log[after.log.len() - 41].note,
        before.log[before.log.len() - 21].note
    );
}
