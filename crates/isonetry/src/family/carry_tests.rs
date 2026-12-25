use super::*;

use cosmograph::Founding;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const WHOLE: usize = usize::MAX / 2;
static FOLDERS: AtomicU64 = AtomicU64::new(0);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let made = FOLDERS.fetch_add(1, Ordering::Relaxed);
        let name = format!("isonetry-carry-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn limits(max_bytes: usize) -> FamilyLedgerLimits {
    FamilyLedgerLimits { max_bytes }
}

fn made(path: &Path, session: u8) -> FamilyHost {
    let founding = Founding {
        seed: 31,
        sites: 2,
        population: 4,
        lineages: 2,
        ecology: false,
        ..Default::default()
    };
    let session_state = Session::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
    let world = World::with_sections(session_state, BTreeMap::new());
    let id = SessionId([session; 16]);
    FamilyHost::create_file(path, id, world, FamilyLimits::default(), limits(1 << 26)).unwrap()
}

fn opened(path: &Path, max_bytes: usize) -> FamilyHost {
    let limits = limits(max_bytes);
    FamilyHost::resume_file(path, Execution::Grouped, FamilyLimits::default(), limits).unwrap()
}

fn play(host: &mut FamilyHost, words: &[&str]) {
    for word in words {
        let update = BTreeMap::from([("story".to_owned(), Some(word.as_bytes().to_vec()))]);
        host.accept(|_, _| {
            Ok(HostAdmission {
                value: (),
                commands: vec![Command::Join],
                final_tick: None,
                section_updates: update,
            })
        })
        .unwrap();
    }
}

fn story(host: &FamilyHost) -> String {
    let told = host.read(|_, sections| sections["story"].clone()).unwrap();
    String::from_utf8(told).unwrap()
}

fn copied(from: &KeptPlay, to: &Path) -> ChainPoint {
    let records = from.after(from.start().sequence, WHOLE).unwrap().1;
    found_from(
        to,
        &from.start_bytes().unwrap(),
        &[records],
        limits(1 << 26),
    )
    .unwrap()
}

#[test]
fn a_campaign_is_carried_whole_and_played_on_at_either_end() {
    let folder = Folder::new();
    let (desk, laptop) = (folder.file("desk.cosm"), folder.file("laptop.cosm"));
    let mut host = made(&desk, 7);
    play(&mut host, &["one", "two"]);
    let mut kept = KeptPlay::read(&desk).unwrap();
    assert_eq!(kept.session(), SessionId([7; 16]));
    assert_eq!(session_of(&desk).unwrap(), SessionId([7; 16]));
    assert_eq!((kept.start().sequence, kept.head().sequence), (0, 2));
    assert_eq!(copied(&kept, &laptop), kept.head());

    play(&mut host, &["three"]);
    assert!(
        kept.refresh().unwrap(),
        "an open table is read as it is played"
    );
    assert!(!kept.refresh().unwrap());
    let (points, bytes) = kept.after(2, WHOLE).unwrap();
    assert_eq!(points, [kept.head()]);
    assert_eq!(
        go_on_from(&laptop, &[bytes], limits(1 << 26)).unwrap(),
        kept.head()
    );
    drop(host);

    let mut away = opened(&laptop, 1 << 26);
    assert_eq!(story(&away), "three");
    play(&mut away, &["four"]);
    let ahead = KeptPlay::read(&laptop).unwrap();
    assert!(ahead.passed(&kept.head()).unwrap());
    assert!(!kept.passed(&ahead.head()).unwrap());
    let whole = ahead.after(0, WHOLE).unwrap().1;
    go_on_from(&desk, &[whole], limits(1 << 26)).unwrap();
    assert_eq!(story(&opened(&desk, 1 << 26)), "four");
}

#[test]
fn records_are_handed_over_in_parts_that_fit() {
    let folder = Folder::new();
    let path = folder.file("desk.cosm");
    let mut host = made(&path, 7);
    play(&mut host, &["one", "two", "three"]);
    let kept = KeptPlay::read(&path).unwrap();
    let mut parts = Vec::new();
    let mut at = 0;
    while at < 3 {
        let (points, bytes) = kept.after(at, 1).unwrap();
        assert_eq!(points.len(), 1, "a record larger than the limit goes alone");
        at = points[0].sequence;
        parts.push(bytes);
    }
    let start = kept.start_bytes().unwrap();
    let copy = folder.file("laptop.cosm");
    assert_eq!(
        found_from(&copy, &start, &parts, limits(1 << 26)).unwrap(),
        kept.head()
    );
    assert_eq!(
        world_from(&start, &parts).unwrap().save.sections["story"],
        b"three"
    );
    assert_eq!(kept.after(3, WHOLE).unwrap(), (Vec::new(), Vec::new()));
}

#[test]
fn play_on_two_branches_is_told_apart_and_the_other_can_be_taken() {
    let folder = Folder::new();
    let (desk, laptop) = (folder.file("desk.cosm"), folder.file("laptop.cosm"));
    let mut host = made(&desk, 7);
    play(&mut host, &["one"]);
    let shared = KeptPlay::read(&desk).unwrap();
    copied(&shared, &laptop);
    let start = shared.start_bytes().unwrap();
    play(&mut host, &["desk two", "desk three"]);
    drop(host);
    let mut away = opened(&laptop, 1 << 26);
    play(&mut away, &["laptop two"]);
    drop(away);
    let (here, there) = (
        KeptPlay::read(&desk).unwrap(),
        KeptPlay::read(&laptop).unwrap(),
    );
    assert!(here.passed(&shared.head()).unwrap() && there.passed(&shared.head()).unwrap());
    assert!(!here.passed(&there.head()).unwrap() && !there.passed(&here.head()).unwrap());

    let before = std::fs::read(&desk).unwrap();
    let records = there.after(1, WHOLE).unwrap().1;
    // The desk is already past the laptop's sequence, so nothing is added.
    assert_eq!(
        go_on_from(&desk, &[records], limits(1 << 26)).unwrap(),
        here.head()
    );
    assert_eq!(std::fs::read(&desk).unwrap(), before);

    let set_aside = here.head();
    copied(&there, &desk);
    let mut host = opened(&desk, 1);
    assert_eq!(story(&host), "laptop two");
    play(&mut host, &["laptop three", "laptop four"]);
    let kept = KeptPlay::read(&desk).unwrap();
    assert!(
        kept.start().sequence > 1,
        "a small file keeps its older records apart"
    );
    assert!(kept.passed(&there.head()).unwrap());
    assert!(
        !kept.passed(&set_aside).unwrap(),
        "what was set aside is not this campaign"
    );
    let (points, bytes) = kept.after(0, WHOLE).unwrap();
    assert_eq!(points.len() as u64, kept.head().sequence);
    let again = folder.file("again.cosm");
    assert_eq!(
        found_from(&again, &start, &[bytes], limits(1 << 26)).unwrap(),
        kept.head()
    );
}

#[test]
fn what_does_not_replay_changes_nothing() {
    let folder = Folder::new();
    let (desk, laptop) = (folder.file("desk.cosm"), folder.file("laptop.cosm"));
    let mut host = made(&desk, 7);
    play(&mut host, &["one", "two", "three"]);
    let kept = KeptPlay::read(&desk).unwrap();
    let start = kept.start_bytes().unwrap();
    let part = |from: u64| kept.after(from, 1).unwrap().1;
    found_from(&laptop, &start, &[part(0)], limits(1 << 26)).unwrap();
    let before = std::fs::read(&laptop).unwrap();

    let mut altered = String::from_utf8(part(1)).unwrap();
    altered = altered.replacen("\"final_tick\":", "\"final_tick\":1", 1);
    let other_path = folder.file("other.cosm");
    let mut other = made(&other_path, 8);
    play(&mut other, &["one", "two"]);
    let foreign = KeptPlay::read(&other_path)
        .unwrap()
        .after(1, WHOLE)
        .unwrap()
        .1;
    let mut cut = part(1);
    cut.truncate(cut.len() / 2);
    for (what, part) in [
        ("an altered record", altered.into_bytes()),
        ("a gap", part(2)),
        ("another campaign's record", foreign),
        ("half a record", cut),
    ] {
        assert!(
            go_on_from(&laptop, &[part.clone()], limits(1 << 26)).is_err(),
            "{what}"
        );
        assert!(
            found_from(&laptop, &start, &[part], limits(1 << 26)).is_err(),
            "{what}"
        );
        assert_eq!(std::fs::read(&laptop).unwrap(), before, "{what}");
    }
    let another = found_from(&other_path, &start, &[], limits(1 << 26));
    assert!(another.is_err(), "a file being played is not replaced");
    drop(other);
    let another = found_from(&other_path, &start, &[], limits(1 << 26)).unwrap_err();
    assert!(another.contains("another campaign"));
    assert!(
        go_on_from(&desk, &[], limits(1 << 26)).is_err(),
        "nor added to"
    );
}
