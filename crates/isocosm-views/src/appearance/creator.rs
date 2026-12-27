use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use isometer_mesh::bake::{BakeParams, bake_facing};
use isocosm_campaign::{PackPin, bundled_pack};
use isocosm_core::Look;

use super::{Library, LookInput};

const FRONT: u8 = 2;

impl Library {
    /// Dress a founder once, using the same choices as the table's editor.
    /// Leave anatomy and equipment alone. The caller saves the resulting look.
    pub fn founder_clothes(&self, seed: u64) -> Look {
        let mut tape = isocosm_campaign::EntropyTape::from_seed(seed);
        let mut pick = |count: usize| (tape.draw() % count as u64) as usize;
        let mut draft = LookDraft::new(super::LOOKS[0]);
        for slot in ["body", "hair"] {
            let choices: Vec<_> = self.choices(slot).iter()
                .filter(|layer| match slot {
                    "hair" => !matches!(layer.as_str(), "hair:helm" | "hair:hood"),
                    _ => matches!(layer.as_str(), "body:base" | "body:robe" | "body:coat"),
                })
                .collect();
            if !choices.is_empty() {
                draft.set_layer(self, slot, choices[pick(choices.len())]);
            }
        }
        for swatch in self.swatches() {
            if matches!(swatch.label.as_str(), "shirt" | "trousers" | "hair" | "hood")
                && !swatch.colours.is_empty()
            {
                let colour = swatch.colours[pick(swatch.colours.len())];
                draft.set_colour(self, swatch.index, colour);
            }
        }
        draft.appearance
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LookDraft {
    suggested_frame: Option<String>,
    pub(crate) sprite: String,
    pub(crate) appearance: Look,
    pub(crate) facing: u8,
}

impl LookDraft {
    pub(crate) fn new(sprite: &str) -> Self {
        Self::worn(sprite, None)
    }

    pub(crate) fn worn(sprite: &str, appearance: Option<&Look>) -> Self {
        Self {
            suggested_frame: None,
            sprite: sprite.to_owned(),
            appearance: appearance.cloned().unwrap_or_default(),
            facing: FRONT,
        }
    }

    pub(crate) fn person(library: &Library, person: &isocosm_core::table_map::MapPerson) -> Self {
        let look = library.person(&person.tags, person.appearance.as_ref());
        let mut draft = Self::worn(&look.sprite, look.appearance.as_ref());
        // A selected creature's own frame wins over a suggestion on a generic body.
        if library.slot_layer(&look.sprite, None, "frame").is_none() {
            draft.suggested_frame = person.suggested_frame.clone()
                .filter(|name| library.slots().iter().any(|s| s == "frame") && library.layer(name).is_ok());
        }
        draft
    }

    pub(crate) fn input(&self) -> LookInput {
        let mut appearance = self.chosen();
        if let Some(frame) = &self.suggested_frame {
            appearance.get_or_insert_with(Look::default).layers.entry("frame".into())
                .or_insert_with(|| frame.clone());
        }
        LookInput {
            sprite: self.sprite.clone(),
            appearance,
            items: Vec::new(),
        }
    }

    pub(crate) fn chosen(&self) -> Option<Look> {
        (!self.appearance.is_empty()).then(|| self.appearance.clone())
    }

    pub(crate) fn set_layer(&mut self, library: &Library, slot: &str, layer: &str) {
        if library.slot_layer(&self.sprite, None, slot) == Some(layer)
            || slot == "frame" && layer.is_empty()
        {
            self.appearance.layers.remove(slot);
        } else {
            self.appearance.layers.insert(slot.to_owned(), layer.to_owned());
        }
    }

    pub(crate) fn set_colour(&mut self, library: &Library, index: u8, colour: [u8; 3]) {
        if library.colour(&self.sprite, None, index) == Some(colour) {
            self.appearance.palette.remove(&index);
        } else {
            self.appearance.palette.insert(index, colour);
        }
    }

    pub(crate) fn turn(&mut self) {
        self.facing = (self.facing + 1) % 4;
    }
}

#[derive(Default)]
pub(crate) struct Bakes {
    held: RefCell<HashMap<(LookInput, u8, i32, u64), Rc<str>>>,
    items: RefCell<HashMap<(super::ItemLook, i32, u64), Rc<str>>>,
    campaign_libraries: RefCell<HashMap<(String, String, String, u64), Library>>,
}

impl Bakes {
    pub(crate) fn uri(
        &self,
        library: &Library,
        look: &LookInput,
        facing: u8,
        params: &BakeParams,
    ) -> Option<Rc<str>> {
        let key = (look.clone(), facing, params.half_w, library.fingerprint());
        if let Some(uri) = self.held.borrow().get(&key) {
            return Some(uri.clone());
        }
        let resolved = library.resolve(&look.sprite, look.appearance.as_ref(), &look.items).ok()?;
        let uri: Rc<str> = bake_facing(&resolved.voxels, &resolved.palette, facing, params)
            .to_png_data_uri()
            .into();
        let mut held = self.held.borrow_mut();
        if held.len() > 512 {
            held.clear();
        }
        held.insert(key, uri.clone());
        Some(uri)
    }

    pub(crate) fn item_uri(
        &self,
        library: &Library,
        item: &super::ItemLook,
        params: &BakeParams,
    ) -> Option<Rc<str>> {
        let key = (item.clone(), params.half_w, library.fingerprint());
        if let Some(uri) = self.items.borrow().get(&key) {
            return Some(uri.clone());
        }
        let resolved = library.resolve_item(item).ok()?;
        if resolved.voxels.filled() == 0 {
            return None;
        }
        let uri: Rc<str> =
            bake_facing(&resolved.voxels, &resolved.palette, FRONT, params).to_png_data_uri().into();
        let mut held = self.items.borrow_mut();
        if held.len() > 512 {
            held.clear();
        }
        held.insert(key, uri.clone());
        Some(uri)
    }

    pub(crate) fn campaign_item_uri(
        &self,
        base: &Library,
        pin: &PackPin,
        item: &super::ItemLook,
        params: &BakeParams,
    ) -> Option<Rc<str>> {
        let key = (pin.id.clone(), pin.version.clone(), pin.hash.clone(), base.fingerprint());
        let mut libraries = self.campaign_libraries.borrow_mut();
        if let Some(library) = libraries.get(&key) {
            return self.item_uri(library, item, params);
        }
        let pack = bundled_pack(&pin.id).ok()?;
        if pack.hash() != pin.hash || pack.manifest().version != pin.version {
            return None;
        }
        let sources = pack.records("appearance");
        if sources.is_empty() {
            return None;
        }
        let mut library = base.clone();
        let read = |file: &str| {
            pack.files().get(file).map(|text| text.as_bytes().to_vec())
                .ok_or_else(|| format!("pack {} has no declared appearance file {file}", pin.id))
        };
        for source in sources {
            library.overlay(source, &read).ok()?;
        }
        let uri = self.item_uri(&library, item, params);
        if libraries.len() >= 32 {
            libraries.clear();
        }
        libraries.insert(key, library);
        uri
    }
}
