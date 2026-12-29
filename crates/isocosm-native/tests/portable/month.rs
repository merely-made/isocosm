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
