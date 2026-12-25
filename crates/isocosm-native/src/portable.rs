use crate::endpoint::{Act, Built, MODE, VttEndpoint};
use crate::native::GameBindings;
use cosmograph::{
    Session,
    schema::{Id, Key},
};
use cosmograph_host::endpoint::disclosure::{Item, action, card, value};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_campaign::{Deed, Inventory, ItemId, PackPin, PartOrigin};
use isocosm_core::table_files::{self as shared, Area, Bring, FileNotice, Save};
use isocosm_core::table_story::{EntryKind, Reach};
use isocosm_core::{SheetData, TokenId};
use isocosm_system::pf2e::draft::Draft;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[path = "portable/belongings.rs"]
mod belongings;
#[path = "portable/character.rs"]
mod character;
#[path = "portable/copies.rs"]
mod copies;
#[path = "portable/history.rs"]
mod history;
#[path = "portable/ranges.rs"]
mod ranges;
#[path = "portable/shape.rs"]
mod shape;
#[path = "portable/waiting.rs"]
mod waiting;
pub use copies::{CopyCharacter, SettleCopy};
pub(crate) use waiting::offer as offer_waiting;

pub const FORMAT: &str = "isocosm.asset";
pub const FORMAT_VERSION: u32 = 1;
pub(crate) const SECTION: &str = "isocosm-native:assets";
use crate::founding::CAMPAIGN_SECTION as CAMPAIGN;
const OBJECT: &str = r#"{"type":"object"}"#;
const MOST_ENTRIES: usize = 256;
const MOST_ITEMS: usize = 512;
const MOST_DEEDS: usize = 4096;
const MOST_HELD: usize = 2048;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Producer {
    pub name: String,
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub pack: String,
    pub version: String,
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Envelope {
    pub format: String,
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub producer: Option<Producer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Source>,
    #[serde(flatten)]
    pub asset: Asset,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "asset", rename_all = "lowercase")]
pub enum Asset {
    Character(Box<CharacterFile>),
    Items(ItemsFile),
    Journal(JournalFile),
    Map(MapFile),
}

impl Envelope {
    pub fn new(asset: Asset) -> Self {
        Self {
            format: FORMAT.into(),
            version: FORMAT_VERSION,
            producer: Some(Producer {
                name: "Isocosm".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            }),
            sources: Vec::new(),
            asset,
        }
    }

    pub fn drawn_from(mut self, sections: &BTreeMap<String, Vec<u8>>) -> Self {
        let Ok(set) = crate::ruleset::pack_set(sections) else {
            return self;
        };
        let source = |pin: PackPin, license: Option<String>, credit: Option<String>| Source {
            pack: pin.id,
            version: pin.version,
            hash: pin.hash,
            license,
            credit,
        };
        self.sources = match set.resolve() {
            Ok(held) => held
                .iter()
                .map(|pack| {
                    let terms = pack.manifest();
                    source(pack.pin(), terms.license.clone(), terms.credit.clone())
                })
                .collect(),
            Err(_) => set.packs.into_iter().map(|pin| source(pin, None, None)).collect(),
        };
        self
    }

    pub fn write(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec_pretty(self).map_err(|e| e.to_string())
    }

    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Head {
            format: String,
            version: u32,
        }
        let unknown = "that is not a file this game can read";
        let head: Head = serde_json::from_slice(bytes).map_err(|_| unknown.to_owned())?;
        if head.format != FORMAT {
            return Err(unknown.into());
        }
        if head.version > FORMAT_VERSION {
            return Err("that file comes from a newer version of the game".into());
        }
        if head.version < FORMAT_VERSION {
            return Err("that file comes from an older version that this game no longer reads".into());
        }
        serde_json::from_slice(bytes).map_err(|_| "that file is damaged".into())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CharacterFile {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<isocosm_core::TokenAppearance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<BodyFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<SheetFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inventory: Option<ItemsFile>,
    #[serde(default, skip_serializing_if = "JournalFile::is_empty")]
    pub journal: JournalFile,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonds: Vec<Bond>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub chronicle: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BodyFile {
    pub lineage: String,
    pub seed: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SheetFile {
    pub edition: String,
    pub sheet: SheetData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creation: Option<Draft>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ItemsFile {
    pub inventory: Inventory,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub weapon_damage: BTreeMap<ItemId, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryFile {
    pub kind: EntryKind,
    pub name: String,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default)]
    pub reach: Reach,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TieFile {
    pub from: (EntryKind, String),
    pub to: (EntryKind, String),
    pub words: String,
    #[serde(default)]
    pub reach: Reach,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bond {
    pub kind: String,
    pub with: String,
    #[serde(default)]
    pub value: i64,
    #[serde(default)]
    pub toward: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalFile {
    #[serde(default)]
    pub entries: Vec<EntryFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<TieFile>,
}

impl JournalFile {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty() && self.links.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapFile {
    pub size: [i64; 3],
    pub materials: Vec<String>,
    pub runs: Vec<(u32, u16)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Kept {
    pub id: String,
    #[serde(default)]
    pub species: u32,
    #[serde(default)]
    pub parts: Vec<PartOrigin>,
    #[serde(default)]
    pub deeds: Vec<Deed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<SheetFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonds: Vec<Bond>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Ledger {
    pub characters: BTreeMap<Key, Kept>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub waiting: BTreeMap<Id, waiting::Waiting>,
}

impl Ledger {
    pub fn read(sections: &BTreeMap<String, Vec<u8>>) -> Result<Self, String> {
        match sections.get(SECTION) {
            None => Ok(Self::default()),
            Some(bytes) => serde_json::from_slice(bytes)
                .map_err(|_| "what was saved about these characters cannot be read".into()),
        }
    }

    pub fn write(&self, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        if self.characters.len() > MOST_HELD {
            return Err("this campaign holds too many brought characters".into());
        }
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        sections.insert(SECTION.into(), bytes);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    Save,
    Bring,
    Accept(Id),
    TurnDown(Id),
    Copy,
    Settle,
}

const EDITS: [(Edit, &str, &str); 4] = [
    (Edit::Save, shared::SAVE, "Save to a file"),
    (Edit::Bring, shared::BRING, "Bring in a file"),
    (Edit::Copy, "vtt.map-copy", "Play on with a copy"),
    (Edit::Settle, "vtt.map-settle", "Settle a copy"),
];

pub(crate) fn payload(intent: &str, json: &[u8]) -> Option<Result<Vec<u8>, String>> {
    use crate::vtt_payload::typed;
    let (edit, ..) = EDITS.iter().find(|(_, id, _)| *id == intent)?;
    Some(match edit {
        Edit::Save => typed::<Save>(json),
        Edit::Bring => typed::<Bring>(json),
        Edit::Copy => typed::<CopyCharacter>(json),
        Edit::Settle => typed::<SettleCopy>(json),
        Edit::Accept(_) | Edit::TurnDown(_) => return None,
    })
}

#[derive(Default)]
pub(crate) struct Desk {
    pub serial: u64,
    pub notice: Option<FileNotice>,
}

pub(crate) struct Ctx<'a> {
    pub access: OrdinaryAccess,
    pub campaign: &'a [u8],
    pub events: &'a BTreeSet<Key>,
    pub bodies: &'a BTreeSet<Id>,
}

impl Ctx<'_> {
    pub fn me(&self) -> Id {
        self.access.participant.0
    }

    pub fn gm(&self) -> bool {
        self.access.seat == Seat::Dm
    }

    pub fn plays(&self, session: &Session, body: Id) -> bool {
        self.gm() || session.sim.plays_body(self.me(), body)
    }

    pub fn gm_only(&self) -> Result<(), String> {
        match self.gm() {
            true => Ok(()),
            false => Err("only a GM may bring that in".into()),
        }
    }
}

enum Outcome {
    Ready { name: String, bytes: Vec<u8> },
    Already(String),
    Done(String),
    Settled,
}

pub(crate) fn act(endpoint: &mut VttEndpoint, edit: Edit, payload: &[u8]) -> Result<(), String> {
    let cut = endpoint.window.projection()?;
    let access = cut.access;
    if access.seat == Seat::CreativeObserver {
        return Err("someone watching cannot save or bring in files".into());
    }
    let bodies: BTreeSet<Id> = cut.visible.things.keys().copied().collect();
    let before = endpoint.window.cut()?;
    let outcome = endpoint
        .world
        .product_sections(before, |session, sections| {
            let game = sections.get(MODE).cloned().unwrap_or_default();
            crate::native::seats::require_held(&game, access)?;
            let campaign = sections.get(CAMPAIGN).map_or(&[][..], Vec::as_slice);
            let cx = Ctx {
                access,
                campaign,
                events: &cut.visible.events,
                bodies: &bodies,
            };
            let mut next = sections.clone();
            let outcome = match edit {
                Edit::Save => {
                    let save: Save =
                        chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                    save_one(&cx, session, &mut next, &save)?
                },
                Edit::Bring => {
                    let bring: Bring =
                        chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                    bring_in(&cx, session, &mut next, &bring)?
                },
                Edit::Copy => {
                    let input = chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                    copies::copy(&cx, session, &mut next, &input)?;
                    Outcome::Settled
                },
                Edit::Settle => {
                    let input = chirograph::wire::decode(payload).map_err(|e| e.to_string())?;
                    copies::settle(&cx, session, &mut next, &input)?;
                    Outcome::Settled
                },
                Edit::Accept(body) => Outcome::Done(waiting::decide(&cx, session, &mut next, body, true)?),
                Edit::TurnDown(body) => Outcome::Done(waiting::decide(&cx, session, &mut next, body, false)?),
            };
            crate::ruleset::State::read(&next)?;
            crate::ruleset::settle(session, &mut next)?;
            Ok((outcome, next))
        })?;
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |since| since.as_micros());
    let serial = u64::try_from(now).unwrap_or(0).max(endpoint.desk.serial + 1);
    let notice = match outcome {
        Outcome::Ready { name, bytes } => FileNotice::Ready {
            serial,
            name,
            data: shared::pack(&bytes),
        },
        Outcome::Already(who) => FileNotice::Already { serial, who },
        Outcome::Done(words) => FileNotice::Done { serial, words },
        Outcome::Settled => return Ok(()),
    };
    endpoint.desk.serial = serial;
    endpoint.desk.notice = Some(notice);
    Ok(())
}

fn save_one(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    save: &Save,
) -> Result<Outcome, String> {
    let ready = |name: String, bytes| Outcome::Ready { name, bytes };
    Ok(match *save {
        Save::Character { body } => {
            let file = character::gather(cx, session, sections, body)?;
            let name = format!("{}.isocosm", shared::file_stem(&file.name));
            ready(
                name,
                Envelope::new(Asset::Character(Box::new(file))).drawn_from(sections).write()?,
            )
        },
        Save::Creature { body } => {
            let file = character::gather(cx, session, sections, body)?;
            let bytes = shared::unpack(&file.chronicle).ok_or("that character has no history")?;
            ready(format!("{}.chronicle", shared::file_stem(&file.name)), bytes)
        },
        Save::Items { body } => {
            let (who, items) = belongings::belongings(cx, session, sections, body)?;
            let name = format!("{} items.isocosm", shared::file_stem(&who));
            ready(name, Envelope::new(Asset::Items(items)).drawn_from(sections).write()?)
        },
        Save::Journal => {
            let journal = character::journal(cx, session, sections)?;
            ready(
                "Journal.isocosm".into(),
                Envelope::new(Asset::Journal(journal)).write()?,
            )
        },
        Save::Vox { area } => {
            let held = shape::gather(cx, session, sections, area)?;
            ready("Map piece.vox".into(), shape::to_vox(session, &held)?)
        },
        Save::Map { area } => {
            let held = shape::gather(cx, session, sections, area)?;
            let file = shape::to_file(session, &held)?;
            ready(
                "Map piece.isocosm".into(),
                Envelope::new(Asset::Map(file)).write()?,
            )
        },
        Save::RegionVox { site } => {
            let held = shape::region(cx, session, sections, site)?;
            ready("Region.vox".into(), shape::to_vox(session, &held)?)
        },
        Save::RegionMap { site } => {
            let side = session.sim.atlas()?.footprint.side;
            if i64::try_from(side).is_ok_and(|side| side > shared::AREA_SIDE) {
                return Err(format!(
                    "This region is too large to save as one map. Mark a box up to {} ft a side and save that.",
                    shared::AREA_SIDE
                ));
            }
            let held = shape::region(cx, session, sections, site)?;
            let file = shape::to_file(session, &held)?;
            ready(
                "Region.isocosm".into(),
                Envelope::new(Asset::Map(file)).write()?,
            )
        },
    })
}

fn bring_in(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    bring: &Bring,
) -> Result<Outcome, String> {
    let large = "that file is too large to bring in";
    if bring.data.len() > shared::FILE_LIMIT / 3 * 4 + 4 {
        return Err(large.into());
    }
    let bytes = shared::unpack(&bring.data).ok_or("that file is damaged")?;
    if bytes.starts_with(b"VOX ") {
        cx.gm_only()?;
        let shape = shape::from_vox(session, &isometer_mesh::vox::read(&bytes)?)?;
        return shape::place(cx, session, sections, bring, &shape).map(Outcome::Done);
    }
    let stem = bring
        .name
        .rsplit_once('.')
        .map_or(bring.name.as_str(), |(stem, _)| stem);
    let asset = match bytes.starts_with(b"MESOCHRN") {
        true => Asset::Character(Box::new(history::stranger(&bytes, stem)?)),
        false => Envelope::read(&bytes)?.asset,
    };
    Ok(match asset {
        Asset::Character(file) => match character::admit(cx, session, sections, bring, &file)? {
            character::Admitted::Already(who) => Outcome::Already(who),
            character::Admitted::Done(words) => Outcome::Done(words),
        },
        Asset::Items(items) => {
            Outcome::Done(belongings::equip(cx, session, sections, bring.onto, &items)?)
        },
        Asset::Journal(journal) => Outcome::Done(character::record(cx, session, &journal)?),
        Asset::Map(file) => {
            cx.gm_only()?;
            let shape = shape::from_file(session, &file)?;
            Outcome::Done(shape::place(cx, session, sections, bring, &shape)?)
        },
    })
}

pub(crate) fn offer(endpoint: &VttEndpoint, built: &mut Built) -> Result<(), String> {
    let access = endpoint.window.projection()?.access;
    if access.seat == Seat::CreativeObserver {
        return Ok(());
    }
    let head = crate::endpoint::map::HEAD;
    if let Some(item) = built.items.iter_mut().find(|item| item.id == head) {
        for (edit, id, label) in EDITS {
            if edit == Edit::Copy && access.seat != Seat::Dm {
                continue;
            }
            item.actions.push(action(
                id,
                label,
                "",
                OBJECT,
                chirograph::IntentEffect::DomainTruth,
            ));
            built.acts.insert((head.into(), id.into()), Act::File(edit));
        }
    }
    if let Some(notice) = &endpoint.desk.notice {
        let text = serde_json::to_string(notice).map_err(|e| e.to_string())?;
        let held = card("Files", vec![value(shared::FILE_VALUE, text)], &[]);
        built.push(
            Item {
                id: "file".into(),
                card: held,
                actions: Vec::new(),
            },
            Vec::new(),
        );
    }
    Ok(())
}
