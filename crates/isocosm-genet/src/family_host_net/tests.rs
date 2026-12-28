use super::*;
use crate::family_guest::FamilyGuest;
use crate::family_table::invite::now_ms;
use personae::InMemoryProvider;
use std::time::{Duration, Instant};

const HOUR_MS: u64 = 60 * 60 * 1000;

fn compacted_campaign_without_history(folder: &Path, owner: &InMemoryProvider) -> FamilyTable {
    let ledger = folder.join("vale.cosm");
    let blank = isocosm_native::founding::Blank {
        living: false,
        name: "Vale".into(),
        seed: 3,
        edition: isocosm_native::founding::PackSet::bundled("ars5").unwrap(),
        regions: [2, 2],
        land: isocosm_native::founding::Land::Flat,
    };
    drop(FamilyTable::create(&blank, &ledger).unwrap());
    let host = FamilyHost::resume_file(
        &ledger,
        Execution::Grouped,
        FamilyLimits::default(),
        FamilyLedgerLimits { max_bytes: 4 },
    )
    .unwrap();
    let mut table = FamilyTable::from_host(host, true, true, None).unwrap();
    for seed in [101, 102] {
        let friend = Contact::create(&InMemoryProvider::from_seed([seed; 32]), &TERMS).unwrap();
        let now = now_ms();
        table
            .invite(owner, friend, now, now + HOUR_MS)
            .unwrap();
    }
    drop(table);
    std::fs::remove_file(folder.join("vale.cosm.history")).unwrap();
    FamilyTable::open(&ledger).unwrap()
}

#[test]
fn a_full_table_tells_the_stack_every_seat_is_taken() {
    let most = isonetry::family_network::invited::MAX_SESSIONS;
    assert_eq!(seated_besides(MAX_ADMITTED_FAMILY_STREAMS - 1, true), 0);
    assert_eq!(seated_besides(0, true), most - 1);
    assert_eq!(seated_besides(0, false), most);
}

#[test]
fn a_backup_copy_starts_from_a_compacted_campaign_that_has_no_history() {
    let folder = std::env::temp_dir().join(format!("isocosm-backup-{}", uuid::Uuid::new_v4()));
    let owner = Arc::new(InMemoryProvider::from_seed([99; 32]));
    let mut table = compacted_campaign_without_history(&folder, &*owner);
    assert!(table.persisted_suffix_after(0).is_err());

    let replica_identity = InMemoryProvider::from_seed([100; 32]);
    let replica_contact = Contact::create(&replica_identity, &TERMS).unwrap();
    let handoff = folder.join("handoff");
    let mut net = table
        .host_peers(
            owner.clone(),
            handoff.clone(),
            Some(replica_contact),
            Reach::ThisNetwork,
            Arc::new(|| {}),
        )
        .unwrap();
    let (mut replica, _) = FamilyGuest::start(
        Arc::new(replica_identity),
        handoff,
        Reach::ThisNetwork,
        true,
        Arc::new(|| {}),
    )
    .unwrap();

    let mut pumps = Vec::new();
    let mut changed = false;
    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        let (new, _) = net.tick(&mut table, Arc::new(|| {}));
        pumps.extend(new);
        pumps.retain(|pump| table.pump_admitted_requests(pump, 8).is_ok());
        replica.tick();
        if replica.sequence() == Some(table.sequence()) {
            if changed {
                break;
            }
            let friend =
                Contact::create(&InMemoryProvider::from_seed([103; 32]), &TERMS).unwrap();
            let now = now_ms();
            table.invite(&*owner, friend, now, now + HOUR_MS).unwrap();
            changed = true;
        }
        assert!(Instant::now() < deadline, "the backup copy did not catch up");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        replica.replica().unwrap().snapshot().unwrap().save,
        table.world_save().unwrap()
    );
    replica.close();
    net.close();
    std::fs::remove_dir_all(folder).unwrap();
}
