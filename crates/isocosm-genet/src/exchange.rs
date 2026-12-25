use std::path::{Path, PathBuf};

use isocosm_core::table_files::{EARLIER_WORLD_FILE, WORLD_FILE};
use isocosm_views::{FileAsk, FileRequest, FolderFile, UiState};

use crate::Ctx;

const LIMIT: u64 = isocosm_core::table_files::FILE_LIMIT as u64;
const KINDS: [&str; 5] = ["isocosm", "vox", "chronicle", WORLD_FILE, EARLIER_WORLD_FILE];
const HISTORY: &str = isonetry::family::HISTORY_ENDING;
const LOCK: &str = isonetry::family::LOCK_ENDING;
const MOST_LISTED: usize = 200;
const HEAD: u64 = 4096;

fn absolute(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn documents() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    return absolute("USERPROFILE").map(|home| home.join("Documents"));
    #[cfg(not(target_os = "windows"))]
    absolute("XDG_DOCUMENTS_DIR").or_else(|| absolute("HOME").map(|home| home.join("Documents")))
}

pub(crate) fn folder() -> Option<PathBuf> {
    documents().map(|documents| documents.join("Isocosm"))
}

fn extension(path: &Path) -> Option<&str> {
    path.extension()?
        .to_str()
        .filter(|kind| KINDS.contains(kind))
}

fn placed(path: &Path) -> bool {
    use std::io::Read;
    match extension(path) {
        Some("vox") => true,
        Some("isocosm") => {
            let mut head = Vec::new();
            let read =
                std::fs::File::open(path).and_then(|file| file.take(HEAD).read_to_end(&mut head));
            let head = String::from_utf8_lossy(&head);
            let compact: String = head.chars().filter(|c| !c.is_whitespace()).collect();
            read.is_ok() && compact.contains(r#""kind":"map""#)
        },
        _ => false,
    }
}

pub(crate) fn listing(folder: &Path) -> Vec<FolderFile> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<FolderFile> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| {
            let path = entry.path();
            let campaign = [WORLD_FILE, EARLIER_WORLD_FILE].contains(&extension(&path)?);
            let name = entry.file_name().to_str()?.to_owned();
            Some(FolderFile {
                placed: placed(&path),
                campaign,
                name,
            })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found.truncate(MOST_LISTED);
    found
}

fn plain(name: &str) -> Result<&str, String> {
    let only = Path::new(name).file_name().and_then(|held| held.to_str()) == Some(name);
    match only && !name.starts_with('.') && !name.contains(['/', '\\']) {
        true => Ok(name),
        false => Err("that is not a file in the folder".into()),
    }
}

fn free(folder: &Path, name: &str) -> PathBuf {
    let (stem, kind) = name.rsplit_once('.').unwrap_or((name, ""));
    std::iter::once(folder.join(name))
        .chain((2..).map(|n| folder.join(format!("{stem} ({n}).{kind}"))))
        .find(|path| !path.exists() && !beside(path, HISTORY).exists())
        .expect("an unused file name")
}

fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(ending);
    path.with_file_name(name)
}

fn claim(staged: &Path, path: &Path) -> std::io::Result<()> {
    match std::fs::hard_link(staged, path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(error),
        Err(_) if !path.exists() => std::fs::rename(staged, path),
        Err(error) => Err(error),
    }
}

fn staging(path: &Path) -> PathBuf {
    path.with_file_name(format!(".{}.part", uuid::Uuid::new_v4().simple()))
}

fn stage(source: &mut impl std::io::Read, staged: &Path) -> std::io::Result<()> {
    let mut file = std::fs::File::create_new(staged)?;
    std::io::copy(source, &mut file)?;
    file.sync_all()
}

fn publish(source: &mut impl std::io::Read, path: &Path) -> std::io::Result<()> {
    let staged = staging(path);
    let done = stage(source, &staged).and_then(|()| claim(&staged, path));
    let _ = std::fs::remove_file(&staged);
    done
}

fn publish_history(from: &Path, to: &Path) -> std::io::Result<bool> {
    let history = beside(from, HISTORY);
    if !history.exists() {
        return Ok(false);
    }
    publish(&mut std::fs::File::open(history)?, &beside(to, HISTORY))?;
    Ok(true)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_owned()
}

pub(crate) fn write(folder: &Path, name: &str, bytes: &[u8]) -> Result<String, String> {
    use std::io::Write;
    let name = plain(name)?;
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let path = free(folder, name);
    std::fs::File::create_new(&path)
        .and_then(|mut file| file.write_all(bytes))
        .map_err(|error| error.to_string())?;
    Ok(file_name(&path))
}

pub(crate) fn read(folder: &Path, name: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let path = folder.join(plain(name)?);
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|_| "that file could not be opened".to_owned())?;
    match bytes.len() as u64 > LIMIT {
        true => Err("that file is too large to bring in".into()),
        false => Ok(bytes),
    }
}

pub(crate) fn copy_campaign(ledger: &Path, folder: &Path) -> Result<String, String> {
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let name = ledger
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("the campaign has no file")?;
    let path = free(folder, name);
    let history = publish_history(ledger, &path).map_err(|error| error.to_string())?;
    std::fs::File::open(ledger)
        .and_then(|mut source| publish(&mut source, &path))
        .map_err(|error| {
            if history {
                let _ = std::fs::remove_file(beside(&path, HISTORY));
            }
            error.to_string()
        })?;
    Ok(file_name(&path))
}

pub(crate) fn move_campaign(ledger: &Path, to: &Path) -> Result<(), String> {
    let (history, kept) = (beside(ledger, HISTORY), beside(to, HISTORY));
    if to.exists() || kept.exists() {
        return Err("a campaign with that name is already there".into());
    }
    let failed = |error: std::io::Error| format!("the campaign could not be moved: {error}");
    let guard = beside(ledger, LOCK);
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&guard)
        .map_err(failed)?;
    lock.try_lock().map_err(|_| "that campaign is open in another window".to_owned())?;
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    claim(ledger, to).map_err(failed)?;
    let followed = if history.exists() { claim(&history, &kept) } else { Ok(()) };
    if let Err(error) = followed {
        let _ = if ledger.exists() {
            std::fs::remove_file(to)
        } else {
            std::fs::rename(to, ledger)
        };
        return Err(failed(error));
    }
    for left in [ledger, history.as_path()] {
        if left.exists() {
            std::fs::remove_file(left).map_err(failed)?;
        }
    }
    drop(lock);
    let _ = std::fs::remove_file(guard);
    Ok(())
}

pub(crate) fn adopted(ledger: &Path) -> Result<PathBuf, String> {
    if ledger.extension().is_none_or(|kind| kind != EARLIER_WORLD_FILE) || !ledger.exists() {
        return Ok(ledger.to_owned());
    }
    let kept = ledger.with_extension(WORLD_FILE);
    move_campaign(ledger, &kept)?;
    Ok(kept)
}

pub(crate) fn copy_in(folder: &Path, name: &str, campaigns: &Path) -> Result<String, String> {
    let from = folder.join(plain(name)?);
    std::fs::create_dir_all(campaigns).map_err(|error| error.to_string())?;
    let path = free(campaigns, name);
    let staged = staging(&path);
    let done = bring_in(&from, &staged, &path);
    let _ = std::fs::remove_file(&staged);
    let _ = std::fs::remove_file(beside(&staged, LOCK));
    done.map(|()| file_name(&path))
}

fn bring_in(from: &Path, staged: &Path, path: &Path) -> Result<(), String> {
    let uncopied = |_| "that campaign could not be copied".to_owned();
    std::fs::File::open(from)
        .and_then(|mut source| stage(&mut source, staged))
        .map_err(uncopied)?;
    crate::family_table::FamilyTable::open(staged)
        .map(drop)
        .map_err(|_| "that is not a campaign this game can open".to_owned())?;
    let history = publish_history(from, path).map_err(uncopied)?;
    claim(staged, path).map_err(|error| {
        if history {
            let _ = std::fs::remove_file(beside(path, HISTORY));
        }
        uncopied(error)
    })
}

enum Outcome {
    Listed(Vec<FolderFile>),
    Read(FileAsk, Vec<u8>),
    Said(String),
}

fn answer(folder: &Path, ledger: Option<&Path>, request: FileRequest) -> Result<Outcome, String> {
    Ok(match request {
        FileRequest::List => Outcome::Listed(listing(folder)),
        FileRequest::Read(ask) => {
            let bytes = read(folder, &ask.name)?;
            Outcome::Read(ask, bytes)
        },
        FileRequest::Write { name, bytes } => {
            let name = write(folder, &name, &bytes)?;
            Outcome::Said(format!("Saved {name} in {}.", folder.display()))
        },
        FileRequest::CopyCampaign => {
            let ledger = ledger.ok_or("this campaign has no file to copy")?;
            let name = copy_campaign(ledger, folder)?;
            Outcome::Said(format!("Saved a copy as {name} in {}.", folder.display()))
        },
        FileRequest::CopyIn(name) => {
            copy_in(folder, &name, &crate::boot::campaign_folder())?;
            Outcome::Said("That campaign is now on the start screen.".into())
        },
    })
}

fn apply(ui: &mut UiState, folder: &Path, outcome: Result<Outcome, String>) {
    match outcome {
        Ok(Outcome::Listed(files)) => ui.files.list(folder.display().to_string(), files),
        Ok(Outcome::Read(ask, bytes)) => ui.bring_file(ask, &bytes),
        Ok(Outcome::Said(words)) => {
            ui.files.message = words;
            ui.files.list(folder.display().to_string(), listing(folder));
        },
        Err(why) => ui.files.message = why,
    }
}

impl crate::App {
    pub(crate) fn pump_files(&mut self, ctx: &mut Ctx<'_>) {
        let ledger = self
            .family_table
            .as_ref()
            .and_then(|table| table.ledger())
            .map(Path::to_path_buf);
        let state = ctx.runner.state();
        let campaign = ledger.is_some();
        if state.files.request.is_none()
            && state.files.campaign == campaign
            && !state.saved_file_waiting()
        {
            return;
        }
        let folder = folder();
        ctx.runner.update(|ui| {
            ui.files.campaign = campaign;
            let Some(folder) = &folder else {
                if ui.files.take_request().is_some() {
                    ui.files.message = "Your documents folder could not be found.".into();
                }
                return;
            };
            if let Some((name, bytes)) = ui.take_saved_file() {
                let request = FileRequest::Write { name, bytes };
                let outcome = answer(folder, ledger.as_deref(), request);
                apply(ui, folder, outcome);
            }
            if let Some(request) = ui.files.take_request() {
                let outcome = answer(folder, ledger.as_deref(), request);
                apply(ui, folder, outcome);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("isocosm-exchange-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn saving_never_writes_over_a_file_and_never_leaves_the_folder() {
        let folder = scratch("write");
        assert_eq!(
            write(&folder, "Ada.isocosm", b"one").unwrap(),
            "Ada.isocosm"
        );
        assert_eq!(
            write(&folder, "Ada.isocosm", b"two").unwrap(),
            "Ada (2).isocosm"
        );
        assert_eq!(read(&folder, "Ada.isocosm").unwrap(), b"one");
        for name in ["../out.isocosm", "a/b.vox", ".hidden", ""] {
            assert!(write(&folder, name, b"x").is_err(), "{name}");
            assert!(read(&folder, name).is_err(), "{name}");
        }
        write(&folder, "wall.vox", b"VOX ").unwrap();
        write(
            &folder,
            "ground.isocosm",
            br#"{"format": "isocosm.asset", "kind": "map"}"#,
        )
        .unwrap();
        write(&folder, "notes.txt", b"no").unwrap();
        let listed = listing(&folder);
        let names: Vec<_> = listed.iter().map(|f| (f.name.as_str(), f.placed)).collect();
        assert_eq!(
            names,
            [
                ("Ada (2).isocosm", false),
                ("Ada.isocosm", false),
                ("ground.isocosm", true),
                ("wall.vox", true),
            ]
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    struct Cut(bool);

    impl std::io::Read for Cut {
        fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
            if std::mem::replace(&mut self.0, true) {
                return Err(std::io::ErrorKind::StorageFull.into());
            }
            into[..4].copy_from_slice(b"half");
            Ok(4)
        }
    }

    #[test]
    fn a_copy_cut_short_leaves_nothing_behind() {
        let folder = scratch("cut");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(publish(&mut Cut(false), &folder.join("vale.cosm")).is_err());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        write(&folder, "vale.cosm", b"whole").unwrap();
        assert!(publish(&mut &b"new"[..], &folder.join("vale.cosm")).is_err());
        assert_eq!(read(&folder, "vale.cosm").unwrap(), b"whole");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_copy_takes_the_history_with_it_or_is_not_made() {
        let folder = scratch("history");
        let ledger = folder.join("home").join("vale.cosm");
        let blank = isocosm_native::founding::Blank {
            name: "Vale".into(),
            seed: 3,
            edition: isocosm_native::founding::PackSet::bundled("ars5").unwrap(),
            regions: [2, 2],
            land: isocosm_native::founding::Land::Flat,
        };
        drop(crate::family_table::FamilyTable::create(&blank, &ledger).unwrap());
        let history = beside(&ledger, HISTORY);
        std::fs::write(&history, b"\n").unwrap();
        let outbox = folder.join("outbox");
        let name = copy_campaign(&ledger, &outbox).unwrap();
        let campaigns = folder.join("campaigns");
        copy_in(&outbox, &name, &campaigns).unwrap();
        assert!(campaigns.join("vale.cosm.history").is_file());

        std::fs::remove_file(&history).unwrap();
        std::fs::create_dir(&history).unwrap();
        let other = folder.join("other");
        assert!(copy_campaign(&ledger, &other).is_err());
        assert_eq!(std::fs::read_dir(&other).unwrap().count(), 0);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_copy_of_a_campaign_opens_and_anything_else_is_turned_away() {
        let folder = scratch("copy");
        let ledger = folder.join("home").join("vale.cosm");
        let blank = isocosm_native::founding::Blank {
            name: "Vale".into(),
            seed: 3,
            edition: isocosm_native::founding::PackSet::bundled("ars5").unwrap(),
            regions: [2, 2],
            land: isocosm_native::founding::Land::Flat,
        };
        let table = crate::family_table::FamilyTable::create(&blank, &ledger).unwrap();
        let outbox = folder.join("outbox");
        let name = copy_campaign(table.ledger().unwrap(), &outbox).unwrap();
        assert_eq!(name, "vale.cosm");
        let campaigns = folder.join("campaigns");
        assert_eq!(copy_in(&outbox, &name, &campaigns).unwrap(), "vale.cosm");
        assert_eq!(
            copy_in(&outbox, &name, &campaigns).unwrap(),
            "vale (2).cosm"
        );
        std::fs::write(outbox.join("junk.cosm"), b"junk").unwrap();
        assert!(copy_in(&outbox, "junk.cosm", &campaigns).is_err());
        assert!(!campaigns.join("junk.cosm").exists());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
