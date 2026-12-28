use std::collections::HashMap;
use std::rc::Rc;

use isometer::mesh::bake::Palette;
use isometer::mesh::figure::articulate_dressed;
use isometer::mesh::voxel::Voxels;
use isometer::{PaletteColour, TokenBody, VolumeMap, material_colours};
use isocosm_core::TokenId;

use crate::appearance::{Library, LookInput};

struct Built {
    body: TokenBody,
    colours: Vec<PaletteColour>,
}

pub struct LookBodies {
    library: Rc<Library>,
    built: HashMap<u64, Built>,
    keys: HashMap<TokenId, (LookInput, Option<u64>)>,
    placeholder: Built,
    pub volumes: VolumeMap,
}

impl Default for LookBodies {
    fn default() -> Self {
        Self::new()
    }
}

impl LookBodies {
    pub fn new() -> Self {
        Self::with_library(Rc::new(Library::core()))
    }

    pub fn with_library(library: Rc<Library>) -> Self {
        let mut cell = Voxels::new(1, 1, 1);
        cell.set(0, 0, 0, 0);
        let placeholder = Built {
            body: TokenBody::from_voxels(&cell),
            colours: material_colours(&Palette::new(vec![PLACEHOLDER_COLOUR])),
        };
        let mut volumes = VolumeMap::new();
        add_volumes(&mut volumes, &placeholder.body);
        Self {
            library,
            built: HashMap::new(),
            keys: HashMap::new(),
            placeholder,
            volumes,
        }
    }

    pub fn set_library(&mut self, library: &Rc<Library>) {
        if !Rc::ptr_eq(&self.library, library) {
            self.library = library.clone();
            self.keys.clear();
        }
    }

    pub(crate) fn wear_person(&mut self, id: TokenId, person: &isocosm_core::table_map::MapPerson) -> Option<u64> {
        let draft = crate::appearance::LookDraft::person(&self.library, person);
        self.sync(id, &draft.input())
    }

    pub fn sync(&mut self, id: TokenId, look: &LookInput) -> Option<u64> {
        if let Some((held, key)) = self.keys.get(&id) {
            if held == look {
                return *key;
            }
        }
        let pose_variant = u64::from(id.0) % 9;
        let key = match self.library.resolve(&look.sprite, look.appearance.as_ref(), &look.items) {
            Ok(resolved) => {
                let key = if resolved.articulated {
                    resolved.key ^ pose_variant.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                } else {
                    resolved.key
                };
                if !self.built.contains_key(&key) {
                    let articulated = resolved
                        .articulated
                        .then(|| {
                            articulate_dressed(&resolved.cuts, &resolved.voxels, u64::from(id.0))
                        })
                        .flatten();
                    let body = if let Some((doc, map)) = articulated {
                        TokenBody::from_articulated(doc, map)
                    } else {
                        TokenBody::from_voxels(&resolved.voxels)
                    };
                    add_volumes(&mut self.volumes, &body);
                    let colours = material_colours(&resolved.palette);
                    self.built.insert(key, Built { body, colours });
                }
                Some(key)
            },
            Err(_) => None,
        };
        self.keys.insert(id, (look.clone(), key));
        key
    }

    pub fn key(&self, id: TokenId) -> Option<u64> {
        self.keys.get(&id).and_then(|(_, key)| *key)
    }

    fn built(&self, id: TokenId) -> (&Built, bool) {
        match self.key(id).and_then(|key| self.built.get(&key)) {
            Some(built) => (built, false),
            None => (&self.placeholder, true),
        }
    }

    pub fn body(&self, id: TokenId) -> (&TokenBody, bool) {
        let (built, placeholder) = self.built(id);
        (&built.body, placeholder)
    }

    pub fn colours(&self, id: TokenId) -> Vec<PaletteColour> {
        self.built(id).0.colours.clone()
    }
}

fn add_volumes(volumes: &mut VolumeMap, body: &TokenBody) {
    for (reference, volume) in body.volumes.iter() {
        volumes.insert(reference, volume.clone());
    }
}

const PLACEHOLDER_COLOUR: [u8; 3] = [220, 40, 200];

pub fn owner_tint(owner: Option<&str>) -> [f32; 3] {
    let Some(owner) = owner else {
        return [1.0; 3];
    };
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in owner.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    [0, 1, 2].map(|channel| 0.72 + ((hash >> (channel * 8)) & 0xff) as f32 / 255.0 * 0.28)
}
