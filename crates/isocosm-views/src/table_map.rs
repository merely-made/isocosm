use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use isocosm_core::table_map::{
    CHUNK_VALUE, Cell, EDGE_REACH, MAP_VALUE, MapChunk, MapObject, MapPerson, OBJECTS_VALUE,
    OPEN_VALUE, OpenCharacters, TableMap, WIDEST_VIEW,
};
use isometer::SlabCamera;
use isometer_core::ground::Ground;

use crate::{UiState, VttActionRequest, VttCardView, VttProjectionView};

mod build;
mod camera;
mod cutaway;
mod follow;
mod keys;
pub(crate) mod page;
pub(crate) mod fight;
mod palette;
mod pointer;
mod probe;
mod scene;
mod shown;
#[cfg(test)]
mod tests;
pub use build::{Tool, ToolShape};
pub use page::{FileAsk, FileRequest, FilesUi, FolderFile, FriendRow, Outgoing, ShareRequest, ShareUi, ShareView, ShareWay, StoryUi};
pub(crate) use scene::Pass;
pub(crate) use shown::Shown;

pub const MAP: &str = "vtt:map";
pub(crate) const STORY: &str = "vtt:story";
pub(crate) const LEAF: u64 = 0x160_0000_0000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    People,
    Build,
    Story,
    World,
    Share,
    Files,
}

pub struct TableMapUi {
    pub(crate) shown: Option<Rc<Shown>>,
    pub(crate) camera: camera::Camera,
    pub(crate) side: Side,
    pub(crate) tool: build::Tools,
    pub(crate) hover: Option<Hit>,
    pub(crate) press: Option<Press>,
    pub(crate) selected: Option<u64>,
    pub(crate) dropping: Option<Dropping>,
    pub(crate) name: cambium::TextInput,
    copy_address: bool,
    pub(crate) look: crate::appearance::LookDraft,
    pub(crate) dressing: Option<(u64, crate::appearance::LookDraft)>,
    pub(crate) designing: bool,
    pub(crate) mine: bool,
    pub(crate) open: OpenCharacters,
    pub(crate) follow: bool,
    pub(crate) first_person: bool,
    pub(crate) sightline_cut: bool,
    pub(crate) sheet_closed: Option<u64>,
    pub(crate) campaign: String,
    pub(crate) noted_from: Option<u64>,
    looked: Option<[i64; 2]>,
    lid: Option<i64>,
    chunks: HashMap<String, Rc<MapChunk>>,
    serial: u64,
}

impl Default for TableMapUi {
    fn default() -> Self {
        Self {
            shown: None,
            camera: Default::default(),
            side: Side::People,
            tool: Default::default(),
            hover: None,
            press: None,
            selected: None,
            dropping: None,
            name: Default::default(),
            copy_address: false,
            look: crate::appearance::LookDraft::new(crate::appearance::LOOKS[0]),
            dressing: None,
            designing: false,
            mine: false,
            open: Default::default(),
            follow: false,
            first_person: false,
            sightline_cut: true,
            sheet_closed: None,
            campaign: String::new(),
            noted_from: None,
            looked: None,
            lid: None,
            chunks: HashMap::new(),
            serial: 0,
        }
    }
}

impl TableMapUi {
    pub(crate) fn select(&mut self, body: u64) {
        self.selected = Some(body);
        self.sheet_closed = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dropping {
    New,
    Held(u64),
    File,
    Corner,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Press {
    Build { from: Hit },
    Pan { at: (f32, f32) },
    Person { body: u64, from: (f32, f32) },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    pub at: Cell,
    pub normal: Cell,
}

impl Hit {
    pub fn open(self) -> Cell {
        [0, 1, 2].map(|k| self.at[k] + self.normal[k])
    }
}

impl UiState {
    pub(crate) fn refresh_table_map(&mut self, projections: &[VttProjectionView]) {
        let held = self.table_map.shown.take();
        let Some(view) = projections.iter().find(|view| view.id == MAP) else {
            self.table_map.chunks.clear();
            self.table_map.noted_from = None;
            return;
        };
        if self.table_map.noted_from.is_none() {
            self.table_map.noted_from = page::results::next(projections);
        }
        let shown = self.table_map.read(view).map(Rc::new);
        if let Some(shown) = &shown {
            self.table_map.camera.fit(shown.feet() as f32, shown.half() as f32);
            let moved = held.as_ref().is_none_or(|old| old.map.site != shown.map.site);
            if moved {
                self.table_map.hover = None;
                self.table_map.press = None;
            } else if let Some(old) = &held {
                for k in 0..3 {
                    let shift = old.origin[k] - shown.origin[k];
                    self.table_map.camera.centre[k] += shift as f32;
                }
            }
            self.table_map.looked = None;
            let gone = |body: u64| shown.person(body).is_none();
            if self.table_map.selected.is_some_and(gone) {
                self.table_map.selected = None;
            }
            if self.table_map.selected.is_none() && !shown.map.gm {
                let mine = shown.map.people.iter().find(|p| p.players.contains(&shown.map.me));
                self.table_map.selected = mine.map(|person| person.body);
            }
            if !shown.map.build && self.table_map.side == Side::Build {
                self.table_map.side = Side::People;
            }
        }
        self.table_map.copy_address = false;
        self.table_map.shown = shown.clone();
        if let Some(shown) = shown {
            self.keep_cutaway(held.as_deref(), &shown);
        }
        let moved = |shown: &Rc<Shown>| {
            held.as_ref().is_none_or(|old| old.map.site != shown.map.site)
        };
        if let Some(shown) = self.table_map.shown.clone().filter(moved) {
            self.table_map.camera.look_at(&shown, shown.map.focus);
        }
    }

    pub fn table_map_shown(&self) -> bool {
        self.table_map.shown.is_some()
    }

    pub fn address_to_copy(&self) -> Option<&str> {
        if !self.table_map.copy_address { return None; }
        let map = &self.table_map.shown.as_ref()?.map;
        map.regions.iter().find(|r| r.site == map.site)?.address.as_deref()
    }

    pub fn address_copied(&mut self, copied: bool) {
        self.table_map.copy_address = false;
        self.status = if copied { "Address copied." } else { "Could not copy the address." }.into();
    }

    pub(crate) fn find_region(&mut self) {
        let Some(shown) = &self.table_map.shown else { return };
        let words = self.fields.text("region:address");
        let address = words.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty())
            .map(str::to_lowercase).collect::<Vec<_>>().join(" ");
        let Some(region) = shown.map.regions.iter().find(|r| r.address.as_deref() == Some(address.as_str())) else {
            self.status = "That address is not on your map.".into();
            return;
        };
        let middle = shown.map.side / 2;
        let site = region.site;
        self.status.clear();
        self.request_map("vtt.map-look", serde_json::json!({ "site": site, "at": [middle, middle] }));
    }

    pub fn table_map_name(&self) -> &cambium::TextInput {
        &self.table_map.name
    }

    pub fn table_map_name_mut(&mut self) -> &mut cambium::TextInput {
        &mut self.table_map.name
    }

    pub(crate) fn request_map(&mut self, action: &str, payload: serde_json::Value) {
        let Some(shown) = self.table_map.shown.clone() else {
            return self.request_waiting_map(action, payload);
        };
        if !shown.offers(action) {
            self.status = "This seat cannot do that here.".into();
            return;
        }
        self.vtt_action_request = Some(VttActionRequest {
            projection: MAP.into(),
            card: shown.card.clone(),
            action: action.into(),
            payload: bytes(payload),
            epoch: shown.cut.0,
            revision: shown.cut.1,
        });
    }

    fn request_waiting_map(&mut self, action: &str, payload: serde_json::Value) {
        let Some(view) = self.vtt_projections.iter().find(|view| view.id == MAP) else {
            return;
        };
        let offered = |card: &&VttCardView| card.actions.iter().any(|a| a.id == action);
        let Some(card) = view.cards.iter().find(offered) else {
            return;
        };
        self.vtt_action_request = Some(VttActionRequest {
            projection: MAP.into(),
            card: card.id.clone(),
            action: action.into(),
            payload: bytes(payload),
            epoch: view.epoch,
            revision: view.revision,
        });
    }

    pub(crate) fn table_map_leaf(&self) -> Option<u64> {
        self.table_map_shown().then_some(LEAF)
    }
}

fn bytes(payload: serde_json::Value) -> Vec<u8> {
    if payload.is_null() { Vec::new() } else { payload.to_string().into_bytes() }
}
