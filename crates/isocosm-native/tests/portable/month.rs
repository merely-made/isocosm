use super::*;
use cosmograph::Execution;
use cosmograph_host::save::WorldSave;
use isonetry::family::{FamilyHost, SessionId};
use std::time::Instant;

pub(super) fn reopen(world: &World, hosted: &WorldSave) {
    use isonetry::family::{FamilyLedgerLimits, FamilyLimits};
    let folder = std::env::temp_dir().join(format!("living-month-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let file = folder.join("month.cosm");
    let independent = world.read_sections(|session, sections| {
        World::with_sections(session.clone(), sections.clone())
    }).unwrap();
    let start = Instant::now();
    drop(FamilyHost::create_file(&file, SessionId([78; 16]), independent,
        FamilyLimits::default(), FamilyLedgerLimits::default()).unwrap());
    let written = start.elapsed();
    let resumed = FamilyHost::resume_file(&file, Execution::Grouped,
        FamilyLimits::default(), FamilyLedgerLimits::default()).unwrap();
    eprintln!("living month .cosm save {written:?}, save and reopen {:?}, {} bytes",
        start.elapsed(), std::fs::metadata(&file).unwrap().len());
    assert_eq!(&resumed.world().save().unwrap(), hosted);
    drop(resumed);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_living_world_follows_seats_not_camera_motion_and_obeys_the_time_vote() {
    let made = Blank {
        living: true, name: "Vale".into(), seed: 3, edition: PackSet::bundled("ars5").unwrap(),
        regions: [2, 2], land: Land::Flat,
    }.found().unwrap();
    use isonetry::family::{AcceptedRecord, Checkpoint, FamilyReplica, WireLimits};
    let mut authority = FamilyHost::new(SessionId([77; 16]), World::with_sections(made.session, made.sections)).unwrap();
    let mut replica = FamilyReplica::install(authority.checkpoint().unwrap(), &[], Execution::Grouped).unwrap();
    let world = authority.world().share();
    let mut gm = VttEndpoint::for_table(&world, ParticipantHandle(made.host), Seat::Dm).unwrap();
    let first = shown(&mut gm, MAP);
    let map = first.map.unwrap();
    let here = map.site;
    let there = map.neighbours.into_iter().flatten().next().unwrap();
    let entries = world.session().unwrap().entries.len();
    done(&mut gm, "vtt.map-look", json!({"site":here,"at":[O,O]}));
    assert_eq!(world.session().unwrap().entries.len(), entries);
    let mut table = Table { world, gm };
    let (player, mut guest) = table.guest();
    let floor = first.cells.keys().next().unwrap()[1];
    done(&mut guest, "vtt.map-add", json!({
        "name":"Bo", "site":here, "at":[O+60,floor+1,O+58], "player":player
    }));
    done(&mut table.gm, "vtt.map-look", json!({"site":there,"at":[O,O]}));
    let host = table.map();
    let guest_map = shown(&mut guest, MAP).map.unwrap();
    assert_eq!((host.site, guest_map.site), (there, here));
    let sim = table.world.session().unwrap();
    assert!(!sim.sim.settled_places().contains(&here));
    assert!(!sim.sim.settled_places().contains(&there));
    assert_eq!(sim.sim.settled_places().len(), 2);
    assert!(guest_map.wildlife.iter().all(|e| e.site == here));
    assert!(host.wildlife.iter().any(|e| e.site == there));
    assert!(host.wildlife.iter().any(|e| e.site != there));
    assert!(host.people.iter().all(|p| p.name == "Bo"));
    drop(sim);
    assert_ne!(act(&mut guest, MAP, "vtt.sim-off", Value::Null), IntentResult::Accepted);
    done(&mut table.gm, "vtt.sim-off", Value::Null);
    assert_eq!(table.world.session().unwrap().sim.daily_running(), Some(false));
    assert!(table.map().wildlife.is_empty());
    let before = table.world.read(|s| cosmograph::digest(&s.sim.state().population)).unwrap();
    done(&mut table.gm, "vtt.propose-month", Value::Null);
    assert_ne!(act(&mut table.gm, MAP, "vtt.advance", Value::Null), IntentResult::Accepted);
    done(&mut guest, "vtt.consent", Value::Null);
    done(&mut table.gm, "vtt.advance", Value::Null);
    assert_eq!(before, table.world.read(|s| cosmograph::digest(&s.sim.state().population)).unwrap());
    let paused = table.world.save().unwrap();
    let frozen = World::resume(cosmograph_host::save::WorldSave::decode(&paused.encode().unwrap()).unwrap(), Execution::Grouped).unwrap();
    assert_eq!(frozen.session().unwrap().sim.daily_running(), Some(false));
    assert_eq!(frozen.cut().unwrap(), table.world.cut().unwrap());
    for accepted in authority.drain_records() { replica.apply(accepted).unwrap(); }
    assert_eq!(replica.snapshot().unwrap().save, paused);
    let mut audit = FamilyReplica::install(authority.checkpoint().unwrap(), &[], Execution::Grouped).unwrap();
    done(&mut table.gm, "vtt.sim-on", Value::Null);
    assert_eq!(table.world.session().unwrap().sim.settled_places().len(), 2);
    done(&mut table.gm, "vtt.propose-month", Value::Null);
    done(&mut guest, "vtt.consent", Value::Null);
    let mut last = std::collections::BTreeMap::from_iter(cosmograph::profile_totals());
    let mut report = |stage: &str| {
        for (label, totals) in cosmograph::profile_totals() {
            let prior = last.insert(label.clone(), totals).unwrap_or_default();
            let ns = totals[0] - prior[0];
            if ns != 0 {
                eprintln!("month {stage} {label} {} {ns}ns", totals[1] - prior[1]);
            }
        }
    };
    let sequence = authority.sequence();
    let start = Instant::now();
    done(&mut table.gm, "vtt.advance", Value::Null);
    assert_eq!(authority.sequence(), sequence + 1);
    eprintln!("host month {:?}", start.elapsed());
    report("host");
    let mut changes = authority.drain_records();
    let vote = changes.pop().expect("the accepted time vote");
    for accepted in changes { audit.apply(accepted.clone()).unwrap(); replica.apply(accepted).unwrap(); }
    let start = Instant::now();
    let result = authority.checkpoint().unwrap();
    let bytes = result.encode_advance(&vote, WireLimits::default()).unwrap();
    let received = AcceptedRecord::decode(&bytes).unwrap();
    let checkpoint = Checkpoint::decode_advance(&bytes, WireLimits::default()).unwrap().unwrap();
    replica.apply_checkpoint(received, checkpoint).unwrap();
    eprintln!("guest checkpoint {:?} ({} bytes)", start.elapsed(), bytes.len());
    report("guest");
    let start = Instant::now();
    audit.apply(vote).unwrap();
    eprintln!("independent audit {:?}", start.elapsed());
    report("audit");
    assert_eq!(audit.snapshot().unwrap(), replica.snapshot().unwrap());
    let hosted = table.world.save().unwrap();
    assert_eq!(replica.snapshot().unwrap().save, hosted);
    assert_eq!(hosted.native.tick - paused.native.tick, 43_830);
    assert_eq!(table.world.session().unwrap().sim.biological_tick(), hosted.native.genesis.started + 43_830);
    eprintln!("living month hash: {}", hosted.native.state_hash);
    let copy = table.world.save().unwrap().encode().unwrap();
    report("snapshot");
    let start = Instant::now();
    let restored = World::resume(cosmograph_host::save::WorldSave::decode(&copy).unwrap(), Execution::Grouped).unwrap();
    eprintln!("guest snapshot restore {:?}", start.elapsed());
    report("restore");
    assert_eq!(restored.cut().unwrap(), table.world.cut().unwrap());
    let mut seat = VttEndpoint::for_table(&restored, ParticipantHandle(player), Seat::Player).unwrap();
    assert_eq!(shown(&mut seat, MAP).map, shown(&mut guest, MAP).map);
    reopen(&table.world, &hosted);
}
