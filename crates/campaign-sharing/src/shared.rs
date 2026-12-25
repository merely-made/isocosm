use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use campaign_records::{
    Aside, Campaign, Campaigns, Chain, End, Open, Part, Played, Point, Start, campaigns, drop_part,
    drop_start, open_on, put_aside, put_campaign, put_open, put_part, put_start,
};
use domain_store::{Kept as Records, OtherDevices, RecordMere};
use isonetry::family::{
    FamilyLedgerLimits, KeptPlay, found_from, go_on_from, session_of, world_from,
};

use crate::carrying::{self, Sent, shared};
use crate::names::{self, Naming};
use crate::settings::Settings;
use crate::worker::Front;
use crate::{Kept, Shelf, Shown, Standing, Version, now_ms, told};

const SEND_EVERY: Duration = Duration::from_secs(10);
const RETRY: Duration = Duration::from_secs(30);
const MOST_PARTS: usize = 32;
const SMALL_PART: u64 = 1024 * 1024;
const LONG_ROUTE: u64 = 8 * 1024 * 1024;
/// A device that never said it closed a campaign is believed this long.
const OPEN_FOR_MS: u64 = 24 * 60 * 60 * 1000;

type Marked = (u64, Option<SystemTime>);

struct Seen {
    marked: Marked,
    session: String,
}

/// The shared campaigns of one person, and what this device has of them.
pub(crate) struct Shared<M, S> {
    records: Records<M, Campaigns>,
    shelf: S,
    device_name: String,
    seen: BTreeMap<PathBuf, Seen>,
    plays: BTreeMap<String, KeptPlay>,
    sent: BTreeMap<String, Instant>,
    later: BTreeMap<String, Instant>,
    trouble: BTreeMap<String, String>,
}

fn marked(path: &Path) -> Option<Marked> {
    let held = std::fs::metadata(path).ok()?;
    Some((held.len(), held.modified().ok()))
}

pub(crate) fn session_name(path: &Path) -> Result<String, String> {
    let id = session_of(path)?.0;
    Ok(id.iter().map(|byte| format!("{byte:02x}")).collect())
}

impl<M: RecordMere, S: Shelf> Shared<M, S> {
    pub fn new(records: Records<M, Campaigns>, shelf: S, device_name: String) -> Self {
        Self {
            records,
            shelf,
            device_name,
            seen: BTreeMap::new(),
            plays: BTreeMap::new(),
            sent: BTreeMap::new(),
            later: BTreeMap::new(),
            trouble: BTreeMap::new(),
        }
    }

    pub fn into_shelf(self) -> S {
        self.shelf
    }

    fn chain(&self, session: &str) -> Result<Chain, String> {
        Chain::of(&self.records.shown(), session)
    }

    fn listed(&self) -> Result<BTreeMap<String, Campaign>, String> {
        Ok(campaigns(&self.records.shown())?.into_iter().collect())
    }

    /// The campaigns' files by the campaign each holds.
    fn files(&mut self) -> BTreeMap<String, Kept> {
        let mut files = BTreeMap::new();
        let kept = self.shelf.campaigns();
        self.seen
            .retain(|path, _| kept.iter().any(|kept| kept.path == *path));
        for kept in kept {
            let Some(marked) = marked(&kept.path) else {
                continue;
            };
            let known = self
                .seen
                .get(&kept.path)
                .filter(|seen| seen.marked == marked);
            let session = match known {
                Some(seen) => seen.session.clone(),
                None => match session_name(&kept.path) {
                    Ok(session) => session,
                    Err(_) => continue,
                },
            };
            let seen = Seen {
                marked,
                session: session.clone(),
            };
            self.seen.insert(kept.path.clone(), seen);
            // Of two copies of one campaign, the one on the shelf goes on.
            let held = files.entry(session).or_insert_with(|| kept.clone());
            if held.away && !kept.away {
                *held = kept;
            }
        }
        files
    }

    /// Brings this device and the records level, as far as can be done now.
    pub fn settle(&mut self, settings: &mut Settings, front: &Front) -> Result<(), String> {
        if self.records.waiting()? {
            self.records.admit(&mut || Ok(()))?;
        }
        let mut files = self.files();
        self.tell_open(settings, front, &files)?;
        let listed: BTreeSet<String> = self.listed()?.into_keys().collect();
        let waiting = settings
            .waiting
            .iter()
            .filter(|session| files.contains_key(*session));
        let sessions: BTreeSet<String> = listed.iter().chain(waiting).cloned().collect();
        for session in sessions {
            let done = self.settle_one(&session, settings, front, &mut files);
            match done {
                Ok(()) => self.trouble.remove(&session),
                Err(reason) => self.trouble.insert(session, reason),
            };
        }
        self.show(settings, front, &files)
    }

    fn settle_one(
        &mut self,
        session: &str,
        settings: &mut Settings,
        front: &Front,
        files: &mut BTreeMap<String, Kept>,
    ) -> Result<(), String> {
        if let Some(kept) = files.get(session).cloned() {
            let kept = self.name(session, &kept, settings, front)?;
            files.insert(session.to_owned(), kept.clone());
            self.send(session, &kept, front)?;
            settings.waiting.remove(session);
        }
        if let Some(kept) = self.receive(session, files.get(session), front)? {
            let record = self
                .listed()?
                .remove(session)
                .ok_or("the campaign is not listed")?;
            settings
                .named
                .insert(session.to_owned(), names::agreed(&kept, &record));
            files.insert(session.to_owned(), kept);
        }
        Ok(())
    }

    fn name(
        &mut self,
        session: &str,
        kept: &Kept,
        settings: &mut Settings,
        front: &Front,
    ) -> Result<Kept, String> {
        let record = self.listed()?.remove(session);
        let named = settings.named.get(session);
        let (kept, record) = match names::compare(kept, named, record.as_ref(), now_ms()) {
            Naming::Agreed => return Ok(kept.clone()),
            Naming::Tell(record) => {
                self.records
                    .save(|records| put_campaign(records, session, &record))?;
                (kept.clone(), record)
            },
            Naming::Follow => {
                let record = record.ok_or("the campaign is not listed")?;
                let open = front.open();
                if open.contains(&kept.path) {
                    return Ok(kept.clone());
                }
                (names::follow(&self.shelf, kept, &record)?, record)
            },
        };
        settings
            .named
            .insert(session.to_owned(), names::agreed(&kept, &record));
        Ok(kept)
    }

    fn play(&mut self, session: &str, kept: &Kept) -> Result<&KeptPlay, String> {
        let held = self
            .plays
            .remove(session)
            .filter(|play| play.path() == kept.path);
        let play = match held {
            Some(mut play) => {
                play.refresh()?;
                play
            },
            None => KeptPlay::read(&kept.path)?,
        };
        Ok(self.plays.entry(session.to_owned()).or_insert(play))
    }

    fn played(&self) -> Played {
        Played {
            device: self.device_name.clone(),
            at_ms: now_ms(),
        }
    }

    fn send(&mut self, session: &str, kept: &Kept, front: &Front) -> Result<(), String> {
        let head = shared(&self.play(session, kept)?.head());
        let chain = self.chain(session)?;
        let known = chain.points().contains(&&head);
        if known && chain.route(None, &head).is_some() {
            return self.tidy(session, &chain, &head);
        }
        let just_sent = self
            .sent
            .get(session)
            .is_some_and(|sent| sent.elapsed() < SEND_EVERY);
        if just_sent && front.open().contains(&kept.path) {
            return Ok(());
        }
        let played = self.played();
        let play = &self.plays[session];
        let sent = carrying::send(self.records.mere(), play, &chain, &played)?;
        self.put(session, sent)?;
        self.sent.insert(session.to_owned(), Instant::now());
        Ok(())
    }

    fn put(&self, session: &str, sent: Sent) -> Result<(), String> {
        self.records.save(|records| {
            if let Some(start) = &sent.start {
                put_start(records, session, start)?;
            }
            sent.parts
                .iter()
                .try_for_each(|part| put_part(records, session, part))
        })
    }

    /// Keeps the way to a campaign short once every device agrees on it.
    fn tidy(&mut self, session: &str, chain: &Chain, head: &Point) -> Result<(), String> {
        let ends = chain.ends();
        let ([_], Some(route)) = (ends.as_slice(), chain.route(None, head)) else {
            return Ok(());
        };
        let (Some(start), play) = (route.start, &self.plays[session]) else {
            return Ok(());
        };
        let size = |part: &&Part| part.body.as_ref().map_or(0, |body| body.bytes);
        let bytes: u64 = route.parts.iter().map(size).sum();
        let played = self.played();
        if bytes > LONG_ROUTE && play.start().sequence > start.at.sequence {
            let sent = carrying::again(self.records.mere(), play, chain, &played)?;
            self.put(session, sent)?;
            return self.drop_before(session, head);
        }
        let small = route
            .parts
            .iter()
            .rev()
            .take_while(|part| size(part) < SMALL_PART);
        let mut joined: Vec<&Part> = small.copied().collect();
        joined.reverse();
        if joined.len() <= MOST_PARTS {
            return Ok(());
        }
        let points = chain
            .points()
            .into_iter()
            .rev()
            .cloned()
            .collect::<Vec<_>>();
        let after = joined[0].after.clone();
        let parts = carrying::parts(self.records.mere(), play, after, &points, &played)?;
        let gone: Vec<Point> = joined.iter().map(|part| part.to.clone()).collect();
        self.records.save(|records| {
            gone.iter()
                .for_each(|point| drop_part(records, session, point));
            parts
                .iter()
                .try_for_each(|part| put_part(records, session, part))
        })
    }

    /// Lets go of what a later start made needless.
    fn drop_before(&self, session: &str, head: &Point) -> Result<(), String> {
        let chain = self.chain(session)?;
        let Some(first) = chain.route(None, head).and_then(|route| route.start) else {
            return Ok(());
        };
        let at = first.at.sequence;
        let starts: Vec<&Start> = chain
            .starts()
            .filter(|start| start.at.sequence < at)
            .collect();
        let parts = chain
            .parts()
            .filter(|part| part.to.sequence <= at && part.body.is_some());
        let parts: Vec<Part> = parts
            .map(|part| Part {
                body: None,
                ..part.clone()
            })
            .collect();
        self.records.save(|records| {
            starts
                .iter()
                .for_each(|start| drop_start(records, session, &start.at));
            parts
                .iter()
                .try_for_each(|part| put_part(records, session, part))
        })
    }

    /// Brings in what other devices played. Gives the file it founded.
    fn receive(
        &mut self,
        session: &str,
        kept: Option<&Kept>,
        front: &Front,
    ) -> Result<Option<Kept>, String> {
        let chain = self.chain(session)?;
        let Some(end) = one_end(&chain) else {
            return Ok(None);
        };
        let here = kept.map(|kept| self.play(session, kept).map(|play| shared(&play.head())));
        let here = here.transpose()?;
        let waits = self
            .later
            .get(session)
            .is_some_and(|until| Instant::now() < *until);
        if here.as_ref() == Some(&end) {
            return Ok(None);
        }
        if waits {
            let before = self.trouble.get(session).cloned();
            return before.map_or(Ok(None), Err);
        }
        let behind = here
            .as_ref()
            .filter(|here| chain.standing(here, &end) == campaign_records::Standing::Behind);
        let route = chain.route(behind, &end);
        let route = route.ok_or("its older play is not shared yet")?;
        let (start, parts) = carrying::fetched(self.records.mere(), &route).inspect_err(|_| {
            self.later
                .insert(session.to_owned(), Instant::now() + RETRY);
        })?;
        self.later.remove(session);
        let limits = FamilyLedgerLimits::default();
        let open = front.open();
        if kept.is_some_and(|kept| open.contains(&kept.path)) {
            return Ok(None);
        }
        self.plays.remove(session);
        match (kept, start) {
            (Some(kept), None) => {
                go_on_from(&kept.path, &parts, limits)?;
                Ok(None)
            },
            (Some(kept), Some(start)) => {
                found_from(&kept.path, &start, &parts, limits)?;
                Ok(None)
            },
            (None, Some(start)) => {
                let record = self.listed()?.remove(session);
                let record = record.ok_or("the campaign is not listed")?;
                let path = self.shelf.place(None, &record.name, record.away)?;
                if let Some(folder) = path.parent() {
                    std::fs::create_dir_all(folder).map_err(told)?;
                }
                found_from(&path, &start, &parts, limits)?;
                let placed = self
                    .shelf
                    .campaigns()
                    .into_iter()
                    .find(|held| held.path == path);
                placed
                    .map(Some)
                    .ok_or_else(|| "the campaign that arrived is not listed".into())
            },
            (None, None) => Err("the campaign's beginning is not shared yet".into()),
        }
    }

    /// Says which campaign this device has open, and forgets one it closed.
    fn tell_open(
        &mut self,
        settings: &Settings,
        front: &Front,
        files: &BTreeMap<String, Kept>,
    ) -> Result<(), String> {
        let open: BTreeSet<PathBuf> = front.open().clone();
        for session in self.listed()?.into_keys() {
            let kept = files
                .get(&session)
                .filter(|kept| open.contains(&kept.path))
                .cloned();
            let device = settings.device.as_str();
            let told = open_on(&self.records.shown(), &session)?;
            let told = told.iter().any(|(on, _)| on == device);
            let said = match kept {
                Some(kept) if !told => {
                    let at = shared(&self.play(&session, &kept)?.head());
                    let name = self.device_name.clone();
                    Some(Open {
                        name,
                        at,
                        since_ms: now_ms(),
                    })
                },
                None if told => None,
                _ => continue,
            };
            self.records
                .save(|records| put_open(records, &session, device, said.as_ref()))?;
        }
        Ok(())
    }

    /// Goes on with one of the places devices played on to.
    pub fn choose(&self, session: &str, digest: &str) -> Result<(), String> {
        let ends = self.chain(session)?.ends();
        let live: Vec<End> = ends.into_iter().filter(|end| !end.aside).collect();
        if !live.iter().any(|end| end.point.digest == digest) {
            return Err("that version has been played on; look again".into());
        }
        let others = live.into_iter().filter(|end| end.point.digest != digest);
        self.records.save(|records| {
            others.into_iter().try_for_each(|end| {
                let aside = Aside {
                    end: end.point,
                    set_ms: now_ms(),
                };
                put_aside(records, session, &aside)
            })
        })
    }

    /// Makes a campaign of its own from one of those places, and leaves the
    /// other as the campaign.
    pub fn split(
        &mut self,
        session: &str,
        digest: &str,
        name: &str,
        settings: &mut Settings,
    ) -> Result<(), String> {
        let chain = self.chain(session)?;
        let live: Vec<End> = chain.ends().into_iter().filter(|end| !end.aside).collect();
        let end = live.iter().find(|end| end.point.digest == digest);
        let end = end.ok_or("that version has been played on; look again")?;
        let route = chain
            .route(None, &end.point)
            .ok_or("its older play is not shared yet")?;
        let (start, parts) = carrying::fetched(self.records.mere(), &route)?;
        let start = start.ok_or("the campaign's beginning is not shared yet")?;
        let path = self.shelf.found(world_from(&start, &parts)?, name)?;
        settings.waiting.insert(session_name(&path)?);
        if live.len() < 2 {
            return Ok(());
        }
        let aside = Aside {
            end: end.point.clone(),
            set_ms: now_ms(),
        };
        self.records
            .save(|records| put_aside(records, session, &aside))
    }

    fn show(
        &mut self,
        settings: &Settings,
        front: &Front,
        files: &BTreeMap<String, Kept>,
    ) -> Result<(), String> {
        let listed = self.listed()?;
        let mut shown = Vec::new();
        for (session, campaign) in listed {
            let chain = self.chain(&session)?;
            let kept = files.get(&session);
            let here = kept.and_then(|kept| self.play(&session, kept).ok());
            let here = here.map(|play| shared(&play.head()));
            let since = now_ms().saturating_sub(OPEN_FOR_MS);
            let open = open_on(&self.records.shown(), &session)?;
            let mut open = open
                .into_iter()
                .filter(|(device, open)| *device != settings.device && open.since_ms > since);
            shown.push(Shown {
                standing: standing(&chain, here.as_ref()),
                name: kept.map_or(campaign.name, |kept| kept.name.clone()),
                away: kept.map_or(campaign.away, |kept| kept.away),
                file: kept.map(|kept| kept.path.clone()),
                open_on: open.next().map(|(_, open)| open.name),
                trouble: self.trouble.get(&session).cloned(),
                session,
            });
        }
        let waiting = settings
            .waiting
            .iter()
            .filter_map(|session| Some((session, files.get(session)?)));
        for (session, kept) in waiting {
            if !shown.iter().any(|shown| shown.session == *session) {
                shown.push(waits(session, kept, self.trouble.get(session).cloned()));
            }
        }
        front.show(shown);
        Ok(())
    }
}

pub(crate) fn waits(session: &str, kept: &Kept, trouble: Option<String>) -> Shown {
    Shown {
        session: session.to_owned(),
        name: kept.name.clone(),
        away: kept.away,
        file: Some(kept.path.clone()),
        standing: Standing::Waiting,
        open_on: None,
        trouble,
    }
}

fn one_end(chain: &Chain) -> Option<Point> {
    let mut live = chain.ends().into_iter().filter(|end| !end.aside);
    let end = live.next()?;
    live.next().is_none().then_some(end.point)
}

fn standing(chain: &Chain, here: Option<&Point>) -> Standing {
    let live: Vec<End> = chain.ends().into_iter().filter(|end| !end.aside).collect();
    if here.is_some_and(|here| !chain.points().contains(&here)) {
        return Standing::Waiting;
    }
    match live.as_slice() {
        [end] if here == Some(&end.point) => Standing::Together,
        [_] | [] => Standing::Arriving,
        _ => Standing::Apart(
            live.into_iter()
                .map(|end| Version {
                    here: here == Some(&end.point),
                    digest: end.point.digest,
                    device: end.played.device,
                    at_ms: end.played.at_ms,
                })
                .collect(),
        ),
    }
}
