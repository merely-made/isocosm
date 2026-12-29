use super::{Path, Runtime};
use crate::HostConfig;
use cosmograph_host::{
    history::{Bookmark, History},
    save::WorldSave,
};

type Result<T> = std::result::Result<T, String>;

fn bookmarked(bytes: &[u8]) -> bool {
    #[derive(serde::Deserialize)]
    struct Header {
        history_version: serde::de::IgnoredAny,
    }
    serde_json::from_slice::<Header>(bytes).is_ok_and(|h| {
        let _ = h.history_version;
        true
    })
}

pub(super) fn decode(path: &Path, bytes: &[u8]) -> Result<WorldSave> {
    if !bookmarked(bytes) {
        return Runtime::decode_world_save(bytes);
    }
    let book = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    History::beside(path)?.export(&book)
}

pub fn input(path: &Path) -> Result<Option<Bookmark>> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if !bookmarked(&bytes) {
        return Ok(None);
    }
    Bookmark::decode(&bytes).map(Some)
}

fn destination(path: &Path) -> Result<History> {
    if path.exists() {
        return Err(format!("{} already exists; choose another path", path.display()));
    }
    super::ensure_parent(path)?;
    History::beside(path)
}

pub fn save(config: &HostConfig, runtime: &Runtime) -> Result<()> {
    let Some((out, name)) = &config.bookmark else {
        return Ok(());
    };
    let store = destination(out)?;
    let book = store.record(config.parent_bookmark.as_ref(), name, [runtime.save_world()?])?;
    store.publish(&book, out)
}

fn index(value: &str) -> Result<usize> {
    value
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .ok_or_else(|| format!("expected a number starting at 1, got {value}"))
}

fn saves(paths: &[String]) -> Result<Vec<WorldSave>> {
    paths
        .iter()
        .map(|s| {
            let path = Path::new(s);
            let bytes = std::fs::read(path).map_err(|e| format!("{s}: {e}"))?;
            WorldSave::decode(&bytes).or_else(|_| decode(path, &bytes))
        })
        .collect()
}

pub fn manage(args: &[String]) -> Result<()> {
    let paths: Vec<_> = args.iter().map(String::as_str).collect();
    let (book, out) = match paths.as_slice() {
        ["list", path] => {
            let path = Path::new(path);
            let book = Bookmark::read(path)?;
            for (i, stretch) in History::beside(path)?.describe(&book)?.iter().enumerate() {
                println!(
                    "{}. {}{}: {:?} ({})",
                    i + 1,
                    stretch.name,
                    if stretch.replaced { " [replacement]" } else { "" },
                    stretch.ticks,
                    stretch.id
                );
            }
            return Ok(());
        },
        ["export", path, out] => {
            let path = Path::new(path);
            let out = Path::new(out);
            if out.exists() {
                return Err("the export would replace an existing file".into());
            }
            let store = History::beside(path)?;
            let world = store.export(&Bookmark::read(path)?)?;
            super::ensure_parent(out)?;
            return cosmograph_host::file_save::create(out, &world.encode()?).map_err(|e| e.to_string());
        },
        ["import", out, name, _, ..] => {
            let out = Path::new(out);
            (destination(out)?.record(None, name, saves(&args[3..])?)?, out)
        },
        [action, path, out, rest @ ..] => {
            let out = Path::new(out);
            let store = destination(out)?;
            let base = Bookmark::read(Path::new(path))?;
            let next = match (*action, rest) {
                ("append", [name, _, ..]) => store.record(Some(&base), name, saves(&args[4..])?)?,
                ("at", [link, point]) => store.at(&base, index(link)?, index(point)?)?,
                ("split", [link, point, name]) => store.split(&base, index(link)?, index(point)?, name)?,
                ("remove", [link]) => store.remove(&base, index(link)?)?,
                ("replace", [link, other]) => {
                    store.replace(&base, index(link)?, &Bookmark::read(Path::new(other))?)?
                },
                ("arrange", order) => store.arrange(
                    &base,
                    &order.iter().map(|s| index(s)).collect::<Result<Vec<_>>>()?,
                )?,
                _ => return Err("see --help for history commands".into()),
            };
            (next, out)
        },
        _ => return Err("see --help for history commands".into()),
    };
    History::beside(out)?.publish(&book, out)?;
    println!("{} {}", out.display(), book.id());
    Ok(())
}
