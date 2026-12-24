use std::cell::RefCell;
use std::rc::Rc;

use std::collections::BTreeMap;

use isocosm_core::{Facing, IsoGeometry, MapDocument, Token, TokenId};

use crate::appearance::{Library, LookInput, PROP_CLASS};

use super::overlay::Overlays;
use super::site::SiteCells;
use super::world::{BoardWorld, tallest};
use crate::state::UiState;

pub struct BoardView {
    pub(super) native: Option<Result<Rc<super::board::native::Picture>,String>>,
    pub map: MapDocument,
    pub geo: IsoGeometry,
    pub camera: (f32, f32),
    pub pane: (f32, f32),
    pub overlays: Overlays,
    pub site: Option<Rc<SiteCells>>,
    pub(super) selected_token: Option<TokenId>,
    pub(super) terrain_revision: u64,
    tallest: u8,
    pub props: Vec<Token>,
    pub looks: BTreeMap<TokenId, LookInput>,
    pub library: Rc<Library>,
}

pub(super) fn prop_class(kind: &str) -> String {
    format!("{PROP_CLASS}{kind}")
}

pub type BoardHandle = Rc<RefCell<BoardView>>;

impl BoardView {
    pub fn new(map: MapDocument) -> Self {
        let mut view = Self {
            native: None,
            tallest: tallest(&map),
            props: Vec::new(),
            map,
            geo: IsoGeometry::default(),
            camera: (0.0, 0.0),
            pane: (0.0, 0.0),
            overlays: Overlays::default(),
            site: None,
            selected_token: None,
            terrain_revision: 1,
            looks: BTreeMap::new(),
            library: Rc::new(Library::core()),
        };
        view.props = view.standing_props();
        view
    }

    pub fn sync_preview(&mut self, ui: &UiState, pane: (f32, f32)) {
        let draft = &ui.look;
        let id = TokenId(1);
        let mut map = MapDocument::new("look preview", 1, 1);
        let stone = map.intern_tile_kind("stone");
        map.ground.set(0, 0, stone);
        map.tokens.push(Token {
            id,
            at: (0, 0),
            facing: draft.facing,
            sprite: draft.sprite.clone(),
            owner: None,
        });
        if !draft.appearance.is_empty() {
            map.appearances.insert(id, draft.appearance.clone());
        }
        if self.map != map {
            self.map = map;
            self.tallest = 0;
            self.terrain_revision += 1;
        }
        let looks = BTreeMap::from([(id, draft.input())]);
        if self.looks != looks {
            self.looks = looks;
        }
        if !Rc::ptr_eq(&self.library, &ui.appearance) {
            self.library = ui.appearance.clone();
        }
        let base = IsoGeometry::default();
        self.geo = IsoGeometry {
            tile_w: base.tile_w * 2.5,
            tile_h: base.tile_h * 2.5,
            elev_step: base.elev_step * 2.5,
        };
        self.pane = pane;
        self.camera = (pane.0 / 2.0, pane.1 * 0.82);
        self.native = None;
        self.site = None;
        self.selected_token = None;
        self.props.clear();
    }

    pub fn drawn(&self) -> impl Iterator<Item = &Token> {
        self.map.tokens.iter().chain(&self.props)
    }

    fn standing_props(&self) -> Vec<Token> {
        let map = &self.map;
        map.props
            .iter()
            .filter(|(_, _, kind)| kind.0 != 0)
            .filter(|(col, row, _)| self.site.as_ref().is_none_or(|cells| cells.painted(map, (*col as i32, *row as i32)).prop))
            .filter_map(|(col, row, kind)| Some((col, row, prop_class(map.tile_kinds.get(usize::from(kind.0))?))))
            .filter(|(_, _, class)| self.library.has_class(class))
            .zip(0..)
            .map(|((col, row, sprite), index)| Token {
                id: TokenId(u32::MAX - index),
                at: (col as i32, row as i32),
                facing: Facing::South,
                sprite,
                owner: None,
            })
            .filter(|prop| map.token(prop.id).is_none())
            .collect()
    }

    pub fn look(&self, token: &Token) -> LookInput {
        self.looks
            .get(&token.id)
            .cloned()
            .unwrap_or_else(|| LookInput::class(&token.sprite))
    }

    pub fn world(&self) -> BoardWorld {
        match &self.site {
            Some(cells) => BoardWorld::of_site(cells),
            None => BoardWorld::with_tallest(&self.map, self.tallest),
        }
    }

    pub fn tallest(&self) -> u8 {
        self.tallest
    }

    pub fn into_handle(self) -> BoardHandle {
        Rc::new(RefCell::new(self))
    }

    pub fn terrain_revision(&self) -> u64 {
        self.terrain_revision
    }

    pub fn sync(&mut self, ui: &UiState) {
        self.native=ui.native.scene.input.as_ref().map(|_|super::board::native::read(ui));
        self.selected_token = ui.selected_token;
        self.geo = ui.geo;
        self.camera = ui.camera;
        self.pane = ui.viewport;
        let overlays = Overlays::of(ui);
        let site = ui.site_cells();
        let site_moved = match (&self.site, &site) {
            (Some(held), Some(now)) => !Rc::ptr_eq(held, now) || self.map.props != ui.map.props,
            (None, None) => false,
            _ => true,
        };
        self.site = site;
        let heights_moved = self.map.elevation != ui.map.elevation;
        let terrain_moved = heights_moved
            || site_moved
            || self.map.ground != ui.map.ground
            || self.map.tile_kinds != ui.map.tile_kinds
            || self.overlays != overlays;
        let props_moved = terrain_moved || self.map.props != ui.map.props || !Rc::ptr_eq(&self.library, &ui.appearance);
        if props_moved || self.map.tokens != ui.map.tokens {
            self.map = ui.map.clone();
        }
        let looks: BTreeMap<TokenId, LookInput> = ui
            .map
            .tokens
            .iter()
            .map(|token| (token.id, LookInput::of(ui, token)))
            .filter(|(_, look)| !look.is_bare())
            .collect();
        if self.looks != looks {
            self.looks = looks;
        }
        if !Rc::ptr_eq(&self.library, &ui.appearance) {
            self.library = ui.appearance.clone();
        }
        if props_moved {
            self.props = self.standing_props();
        }
        if heights_moved {
            self.tallest = tallest(&self.map);
        }
        if terrain_moved {
            self.overlays = overlays;
            self.terrain_revision += 1;
        }
    }
}
