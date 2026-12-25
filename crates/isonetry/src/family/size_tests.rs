use super::*;

use cosmograph::{Founding, history::Entry};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

const LARGE: usize = 3 * 1_048_576 / 2;
static DIRECTORIES: AtomicU64 = AtomicU64::new(0);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let made = DIRECTORIES.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "isonetry-family-size-{}-{made}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn ledger(&self) -> PathBuf {
        self.0.join("host.ledger")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn world() -> World {
    let genesis = Founding {
        seed: 97,
        sites: 2,
        population: 4,
        lineages: 2,
        ecology: false,
        ..Default::default()
    }
    .generate()
    .unwrap();
    let session = Session::new(genesis, Execution::Individuals).unwrap();
    World::with_sections(session, BTreeMap::from([("small".to_string(), vec![1, 2])]))
}

fn text(seed: u64, length: usize) -> Vec<u8> {
    let mut state = seed;
    (0..length)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            b' ' + (state >> 33) as u8 % 90
        })
        .collect()
}

fn put(host: &mut FamilyHost, bytes: Vec<u8>) -> Result<AcceptedRecord, String> {
    let (_, _, record) = host.accept(|_, _| {
        Ok(HostAdmission {
            value: (),
            commands: Vec::new(),
            final_tick: None,
            section_updates: BTreeMap::from([("large".to_string(), Some(bytes))]),
        })
    })?;
    Ok(record.unwrap())
}

fn large(host: &FamilyHost) -> Vec<u8> {
    host.world().section("large").unwrap().unwrap()
}

fn open(path: &std::path::Path) -> FamilyHost {
    FamilyHost::resume_file(
        path,
        Execution::Individuals,
        FamilyLimits::default(),
        FamilyLedgerLimits::default(),
    )
    .unwrap()
}

fn create(path: &std::path::Path, limits: FamilyLimits) -> FamilyHost {
    FamilyHost::create_file(
        path,
        SessionId([61; 16]),
        world(),
        limits,
        FamilyLedgerLimits::default(),
    )
    .unwrap()
}

#[test]
fn a_section_over_a_megabyte_is_saved_reopened_and_continued() {
    let folder = Folder::new();
    let path = folder.ledger();
    let mut host = create(&path, FamilyLimits::default());
    let start = host.checkpoint().unwrap();
    let mut bytes = text(5, LARGE);
    let first = put(&mut host, bytes.clone()).unwrap();
    assert!(first.encode().unwrap().len() < LARGE * 3 / 2);

    bytes.drain(1_000..3_000);
    bytes.splice(700_000..700_003, b"a new roll of the dice".iter().copied());
    bytes.extend_from_slice(b"and one more line of the log");
    let second = put(&mut host, bytes.clone()).unwrap();
    assert!(second.section_updates.is_empty());
    assert!(second.encode().unwrap().len() < 8 * 1024);
    drop(host);

    let mut host = open(&path);
    assert_eq!(large(&host), bytes);
    bytes.extend_from_slice(b"after reopening");
    let third = put(&mut host, bytes.clone()).unwrap();
    assert_eq!(large(&host), bytes);

    let checkpoint = Checkpoint::decode(&start.encode().unwrap()).unwrap();
    let suffix: Vec<_> = [first, second, third]
        .iter()
        .map(|record| AcceptedRecord::decode(&record.encode().unwrap()).unwrap())
        .collect();
    let replica = FamilyReplica::install(checkpoint, &suffix, Execution::Individuals).unwrap();
    assert_eq!(
        replica.snapshot().unwrap(),
        host.world().replication_snapshot().unwrap()
    );
    let late = host.checkpoint().unwrap();
    let encoded = late.encode().unwrap();
    assert!(encoded.len() < bytes.len() * 3 / 2);
    FamilyReplica::install(
        Checkpoint::decode(&encoded).unwrap(),
        &[],
        Execution::Individuals,
    )
    .unwrap();
}

#[test]
fn a_change_that_does_not_fit_its_section_is_refused() {
    let mut host = FamilyHost::new(SessionId([61; 16]), world()).unwrap();
    let start = host.checkpoint().unwrap();
    let mut bytes = text(9, 16 * 1024);
    let first = put(&mut host, bytes.clone()).unwrap();
    bytes.push(b'!');
    let mut second = put(&mut host, bytes).unwrap();
    second.section_changes.insert(
        "large".into(),
        SectionChange(vec![Piece::Keep(usize::MAX, 2)]),
    );
    let second = second.seal();
    let mut replica = FamilyReplica::install(start, &[first], Execution::Individuals).unwrap();
    let before = replica.snapshot().unwrap();
    assert!(replica.apply(second).unwrap_err().contains("does not fit"));
    assert_eq!(replica.snapshot().unwrap(), before);
}

#[test]
fn a_change_too_large_to_save_is_refused_and_the_ledger_stays_usable() {
    let folder = Folder::new();
    let path = folder.ledger();
    let mut host = create(
        &path,
        FamilyLimits {
            max_record_bytes: 64 * 1024,
            ..Default::default()
        },
    );
    let before = std::fs::read(&path).unwrap();
    let refusal = put(&mut host, text(3, 128 * 1024)).unwrap_err();
    assert!(refusal.contains("too large to save"), "{refusal}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    put(&mut host, vec![4]).unwrap();
    drop(host);
    assert_eq!(large(&open(&path)), vec![4]);
}

#[derive(Serialize)]
struct EarlierCheckpoint {
    format: u16,
    session: SessionId,
    sequence: u64,
    parent_digest: String,
    native_cut: usize,
    native_hash: u64,
    final_tick: u64,
    section_digest: String,
    revision: u64,
    world: WorldSave,
    digest: String,
}

#[derive(Serialize)]
struct EarlierRecord {
    format: u16,
    session: SessionId,
    sequence: u64,
    parent_digest: String,
    native_cut: usize,
    final_tick: u64,
    native_hash: u64,
    section_updates: BTreeMap<String, Option<Vec<u8>>>,
    section_digest: String,
    revision: u64,
    native_suffix: Vec<Entry>,
    digest: String,
}

#[test]
fn a_ledger_written_in_the_earlier_form_opens_and_continues() {
    let mut host = FamilyHost::new(SessionId([61; 16]), world()).unwrap();
    let start = host.checkpoint().unwrap();
    let written = put(&mut host, vec![0, 127, 255, 10]).unwrap();

    let mut checkpoint = EarlierCheckpoint {
        format: start.format,
        session: start.session,
        sequence: start.sequence,
        parent_digest: start.parent_digest,
        native_cut: start.native_cut,
        native_hash: start.native_hash,
        final_tick: start.final_tick,
        section_digest: start.section_digest,
        revision: start.revision,
        world: start.world,
        digest: String::new(),
    };
    checkpoint.digest = cosmograph::digest(&checkpoint);
    let mut record = EarlierRecord {
        format: written.format,
        session: written.session,
        sequence: written.sequence,
        parent_digest: checkpoint.digest.clone(),
        native_cut: written.native_cut,
        final_tick: written.final_tick,
        native_hash: written.native_hash,
        section_updates: written.section_updates,
        section_digest: written.section_digest,
        revision: written.revision,
        native_suffix: written.native_suffix,
        digest: String::new(),
    };
    record.digest = cosmograph::digest(&record);

    let folder = Folder::new();
    let path = folder.ledger();
    let mut bytes =
        serde_json::to_vec(&serde_json::json!({ "format": 2, "checkpoint": &checkpoint })).unwrap();
    bytes.push(b'\n');
    bytes.extend(serde_json::to_vec(&record).unwrap());
    bytes.push(b'\n');
    assert!(String::from_utf8_lossy(&bytes).contains("[0,127,255,10]"));
    std::fs::write(&path, bytes).unwrap();

    let mut reopened = open(&path);
    assert_eq!(large(&reopened), vec![0, 127, 255, 10]);
    assert_eq!(reopened.sequence(), 1);
    let next = put(&mut reopened, vec![8]).unwrap();
    assert_eq!(next.parent_digest, record.digest);
    drop(reopened);
    assert_eq!(large(&open(&path)), vec![8]);
}

#[cfg(feature = "family-net")]
#[test]
fn a_record_over_a_megabyte_can_be_signed_for_a_backup_copy() {
    use crate::family_network::{sign_record, test_key::TestKey, verify_host_record, writer_key};
    let mut host = FamilyHost::new(SessionId([61; 16]), world()).unwrap();
    let record = put(&mut host, text(11, LARGE)).unwrap();
    let key = TestKey::from_seed([0x61; 32]);
    let operation = sign_record(&record, &key, 0, None, WireLimits::default()).unwrap();
    let author = writer_key(&key).unwrap();
    let read = verify_host_record(
        &operation,
        &author,
        SessionId([61; 16]),
        WireLimits::default(),
    )
    .unwrap();
    assert_eq!(read, record);
}
