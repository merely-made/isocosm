use crate::{
    save::{FORMAT_VERSION, WorldSave},
    world::World,
};
use cosmograph::{
    Execution, Session,
    history::{Checkpoint, Entry, SAVE_VERSION},
};
use muniment::{BlobStore, DirectoryBackend, Hash};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Address {
    id: String,
    blob: Hash,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bookmark {
    history_version: u32,
    path: Vec<Address>,
    head: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    name: String,
    parent: Option<Address>,
    replaces: Option<Address>,
    points: Vec<Point>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Point {
    tick: u64,
    entries: usize,
    state_hash: u64,
    image: Address,
}

#[derive(Serialize, Deserialize)]
struct Image {
    pages: Vec<Address>,
    checkpoints: Vec<Address>,
    world: WorldSave,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stretch {
    pub name: String,
    pub id: String,
    pub replaced: bool,
    pub ticks: Vec<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Retention {
    pub ticks: u64,
    pub records: usize,
}

impl Default for Retention {
    fn default() -> Self {
        Self {
            ticks: 1440,
            records: 4096,
        }
    }
}

pub struct History {
    store: BlobStore<DirectoryBackend>,
    retention: Retention,
}

fn reason(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Bookmark {
    fn new(path: Vec<Address>) -> Self {
        let head = cosmograph::digest(&("world-path/1", &path));
        Self {
            history_version: 1,
            path,
            head,
        }
    }

    fn check(&self) -> Result<()> {
        if self.history_version != 1
            || self.path.is_empty()
            || self.head != cosmograph::digest(&("world-path/1", &self.path))
        {
            return Err("the saved order of world links has changed".into());
        }
        Ok(())
    }

    pub fn id(&self) -> &str {
        &self.head
    }

    pub fn read(path: &Path) -> Result<Self> {
        Self::decode(&std::fs::read(path).map_err(reason)?)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let book: Self = serde_json::from_slice(bytes).map_err(reason)?;
        book.check()?;
        Ok(book)
    }

    pub fn through(&self, count: usize) -> Result<Self> {
        self.check()?;
        if count == 0 || count > self.path.len() {
            return Err("no such saved point".into());
        }
        Ok(Self::new(self.path[..count].to_vec()))
    }
}

impl History {
    pub fn beside(path: &Path) -> Result<Self> {
        Self::open(&path.with_file_name("world-history"), Retention::default())
    }

    pub fn open(directory: &Path, retention: Retention) -> Result<Self> {
        let backend = DirectoryBackend::open(directory).map_err(reason)?;
        Ok(Self {
            store: BlobStore::new(backend),
            retention,
        })
    }

    fn put(&self, value: &impl Serialize) -> Result<Address> {
        let bytes = serde_json::to_vec(value).map_err(reason)?;
        let blob = Hash::of(&bytes);
        if !pollster::block_on(self.store.has(&blob)).map_err(reason)? {
            pollster::block_on(self.store.put(&bytes)).map_err(reason)?;
        }
        Ok(Address {
            id: cosmograph::digest(value),
            blob,
        })
    }

    fn get<T: Serialize + DeserializeOwned>(&self, at: &Address) -> Result<T> {
        let bytes = pollster::block_on(self.store.get(&at.blob))
            .map_err(reason)?
            .ok_or_else(|| format!("missing history object {}", at.id))?;
        if Hash::of(&bytes) != at.blob {
            return Err(format!("damaged history object {}", at.id));
        }
        let value: T = serde_json::from_slice(&bytes).map_err(reason)?;
        if cosmograph::digest(&value) != at.id {
            return Err(format!("wrong history object {}", at.id));
        }
        Ok(value)
    }

    fn links(&self, book: &Bookmark) -> Result<Vec<Link>> {
        book.check()?;
        let mut links = Vec::new();
        let mut parent = None;
        for (index, address) in book.path.iter().enumerate() {
            let link: Link = self
                .get(address)
                .map_err(|e| format!("link {}: {e}", index + 1))?;
            if link.parent.as_ref() != parent || link.points.is_empty() || link.name.trim().is_empty() {
                return Err(format!("world link {} is out of order or empty", index + 1));
            }
            parent = Some(address);
            links.push(link);
        }
        Ok(links)
    }

    pub fn describe(&self, book: &Bookmark) -> Result<Vec<Stretch>> {
        Ok(self
            .links(book)?
            .into_iter()
            .zip(&book.path)
            .map(|(link, address)| Stretch {
                name: link.name,
                id: address.id.clone(),
                replaced: link.replaces.is_some(),
                ticks: link.points.iter().map(|p| p.tick).collect(),
            })
            .collect())
    }

    fn pages<T: Serialize>(&self, rows: &mut Vec<T>, count: usize) -> Result<Vec<Address>> {
        let pages = rows[..count]
            .chunks(4096)
            .map(|chunk| self.put(&chunk))
            .collect::<Result<_>>()?;
        rows.drain(..count);
        Ok(pages)
    }

    fn checkpoint(&self, mut world: WorldSave) -> Result<Point> {
        let saved = &mut world.native;
        let tick = saved.tick;
        let entries = saved.entries.len();
        let state_hash = saved.state_hash;
        let floor = tick.saturating_sub(self.retention.ticks);
        let keep = self.retention.records;
        let cut = saved
            .entries
            .partition_point(|e| e.tick < floor)
            .max(entries.saturating_sub(keep));
        let pages = self.pages(&mut saved.entries, cut)?;
        let cut = saved
            .checkpoints
            .partition_point(|e| e.tick < floor)
            .max(saved.checkpoints.len().saturating_sub(keep));
        let checkpoints = self.pages(&mut saved.checkpoints, cut)?;
        let image = self.put(&Image {
            pages,
            checkpoints,
            world,
        })?;
        Ok(Point {
            tick,
            entries,
            state_hash,
            image,
        })
    }

    fn restore_rows<T: Serialize + DeserializeOwned>(
        &self,
        rows: &mut Vec<T>,
        pages: &[Address],
    ) -> Result<()> {
        if pages.is_empty() {
            return Ok(());
        }
        let mut full = Vec::new();
        for page in pages {
            full.extend(self.get::<Vec<T>>(page)?);
        }
        full.append(rows);
        *rows = full;
        Ok(())
    }

    fn restore(&self, point: &Point) -> Result<WorldSave> {
        let mut image: Image = self.get(&point.image)?;
        let saved = &mut image.world.native;
        self.restore_rows::<Entry>(&mut saved.entries, &image.pages)?;
        self.restore_rows::<Checkpoint>(&mut saved.checkpoints, &image.checkpoints)?;
        if saved.entries.len() != point.entries
            || saved.tick != point.tick
            || saved.state_hash != point.state_hash
        {
            return Err("history point disagrees with its saved world".into());
        }
        Ok(image.world)
    }

    pub fn export(&self, book: &Bookmark) -> Result<WorldSave> {
        let links = self.links(book)?;
        let point = links
            .last()
            .and_then(|link| link.points.last())
            .ok_or("empty history")?;
        self.restore(point)
    }

    pub fn resume(&self, book: &Bookmark, execution: Execution) -> Result<World> {
        World::resume(self.export(book)?, execution)
    }

    pub fn publish(&self, book: &Bookmark, path: &Path) -> Result<()> {
        self.resume(book, Execution::Grouped)?;
        crate::file_save::create(path, &serde_json::to_vec(book).map_err(reason)?).map_err(reason)
    }

    fn append(&self, mut path: Vec<Address>, mut link: Link) -> Result<Bookmark> {
        if link.points.is_empty() || link.name.trim().is_empty() {
            return Err("a link needs a name and a verified save point".into());
        }
        link.parent = path.last().cloned();
        path.push(self.put(&link)?);
        Ok(Bookmark::new(path))
    }

    pub fn record(
        &self,
        base: Option<&Bookmark>,
        name: &str,
        saves: impl IntoIterator<Item = WorldSave>,
    ) -> Result<Bookmark> {
        let mut previous = base.map(|b| self.export(b)).transpose()?;
        let mut points = Vec::new();
        for mut save in saves {
            if save.format != FORMAT_VERSION {
                return Err("unknown host save format".into());
            }
            let checked = Session::load(save.native.clone(), Execution::Grouped)?;
            if save.native.version != SAVE_VERSION {
                save.native = checked.save();
            }
            if let Some(before) = &previous {
                let a = &before.native;
                let b = &save.native;
                if a.genesis_digest != b.genesis_digest
                    || a.tick > b.tick
                    || a.movement != b.movement
                    || a.life_history != b.life_history
                    || !b.entries.starts_with(&a.entries)
                    || !b.checkpoints.starts_with(&a.checkpoints)
                    || b.entries.get(a.entries.len()).is_some_and(|e| e.tick < a.tick)
                    || (a.tick == b.tick && a.entries == b.entries && a.state_hash != b.state_hash)
                {
                    return Err("save does not continue this point; choose a replacement explicitly".into());
                }
            }
            points.push(self.checkpoint(save.clone())?);
            previous = Some(save);
        }
        self.append(
            base.map_or_else(Vec::new, |b| b.path.clone()),
            Link {
                name: name.into(),
                parent: None,
                replaces: None,
                points,
            },
        )
    }

    pub fn at(&self, book: &Bookmark, link: usize, point: usize) -> Result<Bookmark> {
        let mut path = book.through(link.checked_add(1).ok_or("missing link")?)?;
        let mut selected = self.links(&path)?.pop().ok_or("missing link")?;
        let end = point
            .checked_add(1)
            .filter(|&n| n <= selected.points.len())
            .ok_or("missing save point")?;
        World::resume(self.restore(&selected.points[point])?, Execution::Grouped)?;
        if end == selected.points.len() {
            return Ok(path);
        }
        selected.points.truncate(end);
        path.path.pop();
        self.append(path.path, selected)
    }

    pub fn split(&self, book: &Bookmark, link: usize, point: usize, name: &str) -> Result<Bookmark> {
        let mut links = self.links(book)?;
        let mut path = self.at(book, link, point)?;
        let remainder = links[link].points.split_off(point + 1);
        path = self.append(
            path.path,
            Link {
                name: name.into(),
                parent: None,
                replaces: None,
                points: remainder,
            },
        )?;
        for later in links.into_iter().skip(link + 1) {
            path = self.append(path.path, later)?;
        }
        Ok(path)
    }

    pub fn remove(&self, book: &Bookmark, link: usize) -> Result<Bookmark> {
        if link >= book.path.len() {
            return Err("missing link".into());
        }
        let earlier = book.through(link)?;
        self.links(&earlier)?;
        Ok(earlier)
    }

    pub fn arrange(&self, book: &Bookmark, order: &[usize]) -> Result<Bookmark> {
        let original = self.links(book)?;
        let mut seen = std::collections::BTreeSet::new();
        let mut path = Vec::new();
        for &index in order {
            if !seen.insert(index) {
                return Err("a stretch occurs twice in the requested order".into());
            }
            let mut link = original.get(index).ok_or("missing link")?.clone();
            if link.parent.as_ref() != path.last() {
                link.replaces = Some(book.path[index].clone());
                let point = link.points.pop().ok_or("empty link")?;
                World::resume(self.restore(&point)?, Execution::Grouped)?;
                link.points = vec![point];
            }
            path = self.append(path, link)?.path;
        }
        let proposed = Bookmark::new(path);
        self.resume(&proposed, Execution::Grouped)?;
        Ok(proposed)
    }

    pub fn replace(&self, book: &Bookmark, link: usize, replacement: &Bookmark) -> Result<Bookmark> {
        book.check()?;
        let lost = book.path.get(link).ok_or("missing link")?.clone();
        let source = self.links(replacement)?.pop().ok_or("missing replacement")?;
        let point = source.points.last().unwrap();
        self.resume(replacement, Execution::Grouped)?;
        if link > 0 {
            self.links(&book.through(link)?)?;
        }
        self.append(
            book.path[..link].to_vec(),
            Link {
                points: vec![point.clone()],
                name: source.name,
                replaces: Some(lost),
                parent: None,
            },
        )
    }
}

#[cfg(test)]
mod tests;
