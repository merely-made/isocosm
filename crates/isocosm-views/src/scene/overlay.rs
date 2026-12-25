use std::collections::BTreeSet;

use isometer_lens::{MAX_TERRAIN_MATERIALS, TerrainPalette};
use isocosm_core::{MapDocument, TileCoord, Token, path_to};

use crate::state::{EditMode, FogLevel, UiState};
#[cfg(test)]
use crate::theme::SHROUD;
use crate::theme::{TILE_TINTS, hex_rgb, shrouded, tile_kind_colour};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Selected,
    Reach,
    Path,
    Template,
    Door,
    Encounter,
}

impl Tint {
    pub const ALL: [Tint; 6] = [
        Tint::Selected,
        Tint::Reach,
        Tint::Path,
        Tint::Template,
        Tint::Door,
        Tint::Encounter,
    ];

    fn slot(self) -> usize {
        Tint::ALL
            .iter()
            .position(|tint| *tint == self)
            .expect("every tint is in ALL")
    }

    pub fn colour(self) -> [f32; 3] {
        hex_rgb(TILE_TINTS[self.slot()].1)
    }

    pub fn class(self) -> &'static str {
        TILE_TINTS[self.slot()].0
    }
}

pub const SHROUDED_KIND_LIMIT: usize = (MAX_TERRAIN_MATERIALS - 1) / 2 - Tint::ALL.len();

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlays {
    pub selected: Option<TileCoord>,
    pub reach: BTreeSet<TileCoord>,
    pub path: BTreeSet<TileCoord>,
    pub template: BTreeSet<TileCoord>,
    pub doors: BTreeSet<TileCoord>,
    pub encounters: BTreeSet<TileCoord>,
    pub dim: BTreeSet<TileCoord>,
    pub hidden: BTreeSet<TileCoord>,
    pub focus: Option<i32>,
    pub people: BTreeSet<TileCoord>,
    pub chosen: Option<TileCoord>,
    pub turn: Option<TileCoord>,
}

impl Overlays {
    pub fn of(ui: &UiState) -> Self {
        let playing = ui.mode == EditMode::Play;
        let path: BTreeSet<TileCoord> = if playing {
            ui.hover_tile
                .filter(|at| ui.reach.contains_key(at))
                .map(|at| path_to(&ui.reach, at).into_iter().collect())
                .unwrap_or_default()
        } else {
            BTreeSet::new()
        };
        let reach = if playing {
            ui.reach.keys().copied().collect()
        } else {
            BTreeSet::new()
        };
        let (mut dim, mut hidden) = (BTreeSet::new(), BTreeSet::new());
        if ui.fog_active() {
            for (col, row, kind) in ui.map.ground.iter() {
                if kind.0 == 0 {
                    continue;
                }
                let at = (col as i32, row as i32);
                match ui.fog_level(at) {
                    FogLevel::Clear => {},
                    FogLevel::Dim => {
                        dim.insert(at);
                    },
                    FogLevel::Hidden => {
                        hidden.insert(at);
                    },
                }
            }
        }
        let on_site = ui.site_cells().is_some();
        let standing = |id| ui.map.token(id).filter(|token| on_site && ui.token_visible(token)).map(|token| token.at);
        Self {
            selected: ui.selected,
            reach,
            path,
            template: ui.template_preview().into_iter().collect(),
            doors: ui.door_tiles().into_iter().collect(),
            encounters: encounter_tiles(ui),
            dim,
            hidden,
            focus: ui.focus_elevation,
            people: if on_site { ui.map.tokens.iter().map(|token| token.at).collect() } else { BTreeSet::new() },
            chosen: ui.selected_token.and_then(standing),
            turn: ui.turns.active().and_then(standing),
        }
    }

    pub fn tint(&self, at: TileCoord) -> Option<Tint> {
        if self.doors.contains(&at) {
            Some(Tint::Door)
        } else if self.encounters.contains(&at) {
            Some(Tint::Encounter)
        } else if self.template.contains(&at) {
            Some(Tint::Template)
        } else if self.path.contains(&at) {
            Some(Tint::Path)
        } else if self.reach.contains(&at) {
            Some(Tint::Reach)
        } else if self.selected == Some(at) {
            Some(Tint::Selected)
        } else {
            None
        }
    }
}

impl Overlays {
    pub fn cuts(&self, map: &MapDocument, token: &Token) -> bool {
        if self.hidden.contains(&token.at) {
            return true;
        }
        let Some(focus) = self.focus else {
            return false;
        };
        let elevation = i32::from(
            *map.elevation
                .get(token.at.0.max(0) as u32, token.at.1.max(0) as u32)
                .unwrap_or(&0),
        );
        elevation > focus
    }
}

fn encounter_tiles(ui: &UiState) -> BTreeSet<TileCoord> {
    let Some(active) = ui.active_map.as_ref() else {
        return BTreeSet::new();
    };
    ui.campaign_maps
        .get(active)
        .map(|map| {
            map.encounter_anchors
                .iter()
                .map(|anchor| (anchor.at.col as i32, anchor.at.row as i32))
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardPalette {
    kinds: usize,
    shrouded_half: bool,
}

impl BoardPalette {
    pub fn of(map: &MapDocument) -> Self {
        let kinds = map.tile_kinds.len();
        Self {
            kinds,
            shrouded_half: kinds <= SHROUDED_KIND_LIMIT,
        }
    }

    pub fn tint_material(&self, tint: Tint) -> u8 {
        (self.kinds + 1 + tint.slot()) as u8
    }

    pub fn shrouded_material(&self, material: u8) -> u8 {
        if !self.shrouded_half {
            return self.flat_shroud();
        }
        material + (self.kinds + Tint::ALL.len()) as u8
    }

    fn flat_shroud(&self) -> u8 {
        (self.kinds + 1 + Tint::ALL.len()) as u8
    }

    pub fn len(&self) -> usize {
        let plain = 1 + self.kinds + Tint::ALL.len();
        if self.shrouded_half {
            2 * (self.kinds + Tint::ALL.len()) + 1
        } else {
            plain + 1
        }
    }

    pub fn is_empty(&self) -> bool {
        false
    }
}

pub fn terrain_palette(map: &MapDocument) -> TerrainPalette {
    let layout = BoardPalette::of(map);
    let mut colours = vec![[0.0, 0.0, 0.0]];
    for kind in &map.tile_kinds {
        colours.push(tile_kind_colour(kind).unwrap_or([0.0, 0.0, 0.0]));
    }
    colours.truncate(layout.kinds + 1);
    for tint in Tint::ALL {
        colours.push(tint.colour());
    }
    if layout.shrouded_half {
        let plain: Vec<[f32; 3]> = colours[1..].to_vec();
        colours.extend(plain.into_iter().map(shrouded));
    } else {
        colours.push(shrouded([0.0, 0.0, 0.0]));
    }
    colours.truncate(MAX_TERRAIN_MATERIALS);
    TerrainPalette::new(colours)
}

#[cfg(test)]
mod tests;
