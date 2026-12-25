use super::*;

use cosmograph::{Execution, Founding, Session};
use std::{
    fs,
    path::PathBuf,
    process::{Command as Process, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(feature = "family-net")]
use crate::family_network::test_key::TestKey;

struct TestDirectory(PathBuf);

static DIRECTORIES: AtomicU64 = AtomicU64::new(0);

impl TestDirectory {
    fn new() -> Self {
        let made = DIRECTORIES.fetch_add(1, Ordering::Relaxed);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "isonetry-family-ledger-{}-{nonce}-{made}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create unique family ledger test directory");
        Self(path)
    }

    fn ledger(&self) -> PathBuf {
        self.0.join("host.ledger")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let Ok(entries) = fs::read_dir(&self.0) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let _ = fs::remove_dir(path);
            } else {
                let _ = fs::remove_file(path);
            }
        }
        let _ = fs::remove_dir(&self.0);
    }
}

fn initial_world() -> World {
    let genesis = Founding {
        seed: 816,
        sites: 2,
        population: 4,
        lineages: 2,
        ecology: false,
        ..Default::default()
    }
    .generate()
    .expect("small durable-test genesis");
    let session = Session::new(genesis, Execution::Individuals).expect("test session");
    World::with_sections(
        session,
        BTreeMap::from([("opaque".to_string(), vec![0, 255, 7])]),
    )
}

fn file_limits() -> FamilyLedgerLimits {
    FamilyLedgerLimits {
        max_bytes: 4 * 1_048_576,
    }
}

fn append_join(host: &mut FamilyHost) -> AcceptedRecord {
    let (_, _, record) = host
        .accept(|_, _| {
            Ok(HostAdmission {
                value: (),
                commands: vec![Command::Join],
                final_tick: None,
                section_updates: BTreeMap::from([("opaque".into(), Some(vec![9, 0, 255]))]),
            })
        })
        .expect("persisted host accepts native and section update");
    record.expect("changed host world emits a record")
}

#[test]
fn file_host_restarts_from_verified_ledger_and_returns_suffix_for_republish() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let mut host = FamilyHost::create_file(
        &path,
        SessionId([44; 16]),
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("create file-backed host");
    let record = append_join(&mut host);
    let expected = host.world().save().expect("accepted world save");
    assert_eq!(
        host.persisted_suffix_after(0).unwrap(),
        vec![record.clone()]
    );
    assert!(
        host.drain_records().len() == 1,
        "transport outbox is independent"
    );
    drop(host);

    let resumed = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("resume from persisted checkpoint and accepted suffix");
    assert_eq!(resumed.world().save().unwrap(), expected);
    assert_eq!(resumed.sequence(), 1);
    assert_eq!(resumed.persisted_suffix_after(0).unwrap(), vec![record]);
    assert!(resumed.persisted_suffix_after(1).unwrap().is_empty());
    assert!(resumed.persisted_suffix_after(2).is_err());
    drop(resumed);
}

#[test]
fn an_accepted_record_survives_termination_of_its_host_process() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let expected_path = directory.0.join("accepted.json");
    let mut child = Process::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "family::durable_tests::hold_open_process_for_crash_test",
        ])
        .env("ISONETRY_CRASH_TEST_LEDGER", &path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("start the isolated file host");
    let deadline = Instant::now() + Duration::from_secs(20);
    let expected = loop {
        if let Ok(bytes) = fs::read(&expected_path) {
            if let Ok(pair) = serde_json::from_slice::<(AcceptedRecord, WorldSave)>(&bytes) {
                break Some(pair);
            }
        }
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let killed = child.kill();
    let exit = child.wait().expect("reap the isolated file host");
    let (record, save) =
        expected.expect("child acknowledged a committed record before termination");
    killed.expect("the test killed a live child without letting it drop its host");
    assert!(!exit.success());

    let mut resumed = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("the next host acquires the writer lock and recovers the ledger");
    assert_eq!(resumed.sequence(), 1);
    assert_eq!(resumed.world().save().unwrap(), save);
    assert_eq!(
        resumed.persisted_suffix_after(0).unwrap(),
        vec![record.clone()]
    );
    let next = append_join(&mut resumed);
    assert_eq!(next.sequence, record.sequence + 1);
    assert_eq!(next.parent_digest, record.digest);
}

#[test]
fn uncertain_publication_freezes_the_writer_until_verified_reopen() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let host = FamilyHost::create_file(
        &path,
        SessionId([48; 16]),
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .unwrap();
    host.journal.fail_confirmation_once();
    let before = host.world().save().unwrap();
    let error = host.world().command(Command::Join).unwrap_err();
    assert!(error.contains("publication uncertain"), "{error}");
    assert_eq!(host.world().save().unwrap(), before);
    assert_eq!(host.sequence(), 0);
    assert!(host.drain_records().is_empty());
    assert!(host.persisted_suffix_after(0).is_err());
    let error = host.world().command(Command::Join).unwrap_err();
    assert!(error.contains("close and reopen"), "{error}");
    drop(host);

    let mut resumed = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        file_limits(),
    )
    .unwrap();
    assert_eq!(resumed.sequence(), 1);
    let suffix = resumed.persisted_suffix_after(0).unwrap();
    assert_eq!(suffix.len(), 1);
    assert_eq!(suffix[0].native_suffix[0].command, Command::Join);
    assert_eq!(append_join(&mut resumed).parent_digest, suffix[0].digest);
}

#[test]
#[ignore = "spawned and terminated by the file host crash test"]
fn hold_open_process_for_crash_test() {
    let Some(path) = std::env::var_os("ISONETRY_CRASH_TEST_LEDGER").map(PathBuf::from) else {
        return;
    };
    let mut host = FamilyHost::create_file(
        &path,
        SessionId([47; 16]),
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .unwrap();
    let record = append_join(&mut host);
    let save = host.world().save().unwrap();
    fs::write(
        path.with_file_name("accepted.json"),
        serde_json::to_vec(&(record, save)).unwrap(),
    )
    .unwrap();
    let mut byte = [0];
    let _ = std::io::Read::read(&mut std::io::stdin().lock(), &mut byte);
    drop(host);
}

#[test]
fn durable_host_refuses_a_second_writer_for_the_same_path() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let host = FamilyHost::create_file(
        &path,
        SessionId([45; 16]),
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("create first host");
    let error = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        file_limits(),
    )
    .err()
    .expect("second writer is refused");
    assert!(error.contains("writer"), "got {error}");
    drop(host);
}

#[test]
fn atomic_replacement_failure_leaves_world_revision_and_sequence_unchanged() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let host = FamilyHost::create_file(
        &path,
        SessionId([46; 16]),
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("create file-backed host");
    let before = host.world().save().unwrap();
    let before_revision = host.revision().unwrap();

    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let error = host
        .world()
        .put_section("opaque", vec![8, 8, 8])
        .unwrap_err();
    assert!(error.contains("replacement failed"), "got {error}");
    assert_eq!(host.world().save().unwrap(), before);
    assert_eq!(host.revision().unwrap(), before_revision);
    assert_eq!(host.sequence(), 0);
    assert!(host.persisted_suffix_after(0).unwrap().is_empty());
    assert!(
        path.is_dir(),
        "failed replacement leaves its conflicting target intact"
    );
    drop(host);
}

#[test]
fn a_long_campaign_checkpoints_past_the_byte_limit_and_keeps_every_record() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let limits = FamilyLedgerLimits {
        max_bytes: 8 * 1024,
    };
    let host = FamilyHost::create_file(
        &path,
        SessionId([47; 16]),
        initial_world(),
        FamilyLimits::default(),
        limits,
    )
    .unwrap();
    for turn in 0..24_u8 {
        host.world().put_section("opaque", vec![turn; 512]).unwrap();
    }
    let save = host.world().save().unwrap();
    let everything = host.persisted_suffix_after(0).unwrap();
    assert_eq!(everything.len(), 24);
    assert!(path.with_file_name("host.ledger.history").is_file());
    drop(host);

    let mut torn = fs::read(&path).unwrap();
    torn.extend_from_slice(b"{\"format\":");
    fs::write(&path, torn).unwrap();
    let mut resumed = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        limits,
    )
    .unwrap();
    assert_eq!(resumed.sequence(), 24);
    assert_eq!(resumed.world().save().unwrap(), save);
    assert_eq!(resumed.persisted_suffix_after(0).unwrap(), everything);
    assert_eq!(append_join(&mut resumed).sequence, 25);
}

#[test]
fn a_whole_file_ledger_still_opens_and_then_appends() {
    let directory = TestDirectory::new();
    let path = directory.ledger();
    let mut host = FamilyHost::create_file(
        &path,
        SessionId([49; 16]),
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .unwrap();
    let first = append_join(&mut host);
    drop(host);
    let text = fs::read_to_string(&path).unwrap();
    let mut lines = text.lines();
    let mut whole: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    whole["format"] = 1.into();
    whole["records"] = lines
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect();
    fs::write(&path, serde_json::to_vec(&whole).unwrap()).unwrap();

    let mut resumed = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        file_limits(),
    )
    .unwrap();
    let second = append_join(&mut resumed);
    assert_eq!(
        resumed.persisted_suffix_after(0).unwrap(),
        vec![first, second]
    );
    drop(resumed);
    assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 3);
}

#[cfg(feature = "family-net")]
#[test]
fn recovered_records_resign_deterministically_and_continue_the_host_log() {
    use crate::family_network::{sign_record, verify_host_record};

    let directory = TestDirectory::new();
    let path = directory.ledger();
    let session = SessionId([48; 16]);
    let key = TestKey::from_seed([0x48; 32]);
    let author = key.verifying_key();
    let mut host = FamilyHost::create_file(
        &path,
        session,
        initial_world(),
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("create durable signed host");
    let first_record = append_join(&mut host);
    let first_operation = sign_record(&first_record, &key, 0, None, WireLimits::default())
        .expect("sign initial accepted record");
    let original_header = first_operation.header.encode();
    let original_hash = first_operation.hash.clone();
    drop(host);

    let resumed = FamilyHost::resume_file(
        &path,
        Execution::Individuals,
        FamilyLimits::default(),
        file_limits(),
    )
    .expect("resume durable signed host");
    let recovered = resumed.persisted_suffix_after(0).unwrap();
    assert_eq!(recovered, vec![first_record]);
    let restored_operation = sign_record(&recovered[0], &key, 0, None, WireLimits::default())
        .expect("re-sign persisted record at original log position");
    assert_eq!(restored_operation.hash, original_hash);
    assert_eq!(restored_operation.header.encode(), original_header);
    assert_eq!(
        verify_host_record(&restored_operation, &author, session, WireLimits::default()).unwrap(),
        recovered[0]
    );

    resumed
        .world()
        .put_section("opaque", vec![10, 20, 30])
        .expect("append a new post-restart section change");
    let suffix = resumed.persisted_suffix_after(1).unwrap();
    assert_eq!(suffix.len(), 1);
    let second_record = &suffix[0];
    assert_eq!(second_record.sequence, 2);
    assert_eq!(second_record.parent_digest, recovered[0].digest);
    let second_operation = sign_record(
        second_record,
        &key,
        1,
        Some(*restored_operation.hash.as_bytes()),
        WireLimits::default(),
    )
    .expect("continue host log from recovered operation");
    assert_eq!(second_operation.header.seq_num, 1);
    assert_eq!(
        second_operation.header.backlink,
        Some(restored_operation.hash.clone())
    );
    assert_eq!(
        verify_host_record(&second_operation, &author, session, WireLimits::default()).unwrap(),
        *second_record
    );
}
