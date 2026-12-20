use isocosm_campaign::CampaignMap;
use isocosm_campaign::{EncounterAnchor, MapPoint, MapScale, MapTransition};

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverlayArm {
    Tints,
    Fog,
    Focus,
}

impl OverlayArm {
    pub(crate) fn of(value: &str) -> Self {
        match value {
            "fog" => Self::Fog,
            "focus" => Self::Focus,
            _ => Self::Tints,
        }
    }
}

impl App {
    pub(crate) fn maybe_overlay_selftest(&mut self, ctx: &mut Ctx<'_>) {
        let Some(arm) = self.overlay_selftest else {
            return;
        };
        if self.overlay_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|started| started.elapsed() > Duration::from_secs(3))
        {
            return;
        }
        self.overlay_fired = true;
        ctx.runner.update(|ui| {
            let step = lay_tints(ui);
            eprintln!(
                "[isocosm] overlay selftest ({arm:?}): selected {:?}, reach {} tiles, path \
                 to {step:?}, door at {DOOR:?} among {:?}, encounter site at {ENCOUNTER:?}",
                ui.selected,
                ui.reach.len(),
                ui.door_tiles(),
            );
            match arm {
                OverlayArm::Tints => {},
                OverlayArm::Fog => {
                    ui.cycle_viewer();
                    ui.sight_radius = 3;
                    ui.recompute_fog();
                    eprintln!(
                        "[isocosm] overlay selftest: viewer {:?} at sight {}, {} visible, \
                         {} explored, {} shrouded",
                        ui.viewer,
                        ui.sight_radius,
                        ui.visible.len(),
                        ui.explored.len(),
                        ui.explored.difference(&ui.visible).count(),
                    );
                },
                OverlayArm::Focus => {
                    ui.cycle_focus_elevation();
                    eprintln!(
                        "[isocosm] overlay selftest: focus {:?} — {}",
                        ui.focus_elevation, ui.status
                    );
                },
            }
        });
    }
}

fn lay_tints(ui: &mut UiState) -> TileCoord {
    seed_sites(ui);
    ui.mode = EditMode::Select;
    ui.click_tile((8, 16));
    ui.mode = EditMode::Play;
    ui.select_token(TokenId(1));
    let step = hover_target(ui.reach.keys().copied()).unwrap_or((12, 12));
    ui.hover_tile_enter(Some(step));
    step
}

fn hover_target(reach: impl IntoIterator<Item = TileCoord>) -> Option<TileCoord> {
    reach.into_iter().max_by_key(|at| (at.0 + at.1, *at))
}

const ENCOUNTER: (i32, i32) = (15, 10);
const DOOR: (i32, i32) = (9, 9);

fn seed_sites(ui: &mut UiState) {
    let field = CampaignMap {
        id: "field".to_owned(),
        scale: MapScale::Local,
        document: ui.map.clone(),
        spawn_zones: Vec::new(),
        transitions: vec![MapTransition {
            id: "field-gate".to_owned(),
            at: MapPoint {
                col: DOOR.0 as u32,
                row: DOOR.1 as u32,
            },
            target_map: "hut".to_owned(),
            target_entry: None,
        }],
        encounter_anchors: vec![EncounterAnchor {
            id: "wolf-den".to_owned(),
            at: MapPoint {
                col: ENCOUNTER.0 as u32,
                row: ENCOUNTER.1 as u32,
            },
            tags: vec!["beast".to_owned()],
        }],
    };
    ui.campaign_maps.insert("field".to_owned(), field);
    ui.active_map = Some("field".to_owned());
}

#[cfg(test)]
mod tests {
    use std::hash::{BuildHasherDefault, DefaultHasher, Hasher};

    use super::*;

    struct Fnv(u64);

    impl Default for Fnv {
        fn default() -> Self {
            Self(0xcbf2_9ce4_8422_2325)
        }
    }

    impl Hasher for Fnv {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            for byte in bytes {
                self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }

    fn laid(map: MapDocument) -> (UiState, TileCoord) {
        let mut ui = UiState::new(map);
        let step = lay_tints(&mut ui);
        (ui, step)
    }

    #[test]
    fn the_hover_target_is_the_same_in_any_order() {
        let (ui, step) = laid(synth_map(256, 256));
        let reach: Vec<TileCoord> = ui.reach.keys().copied().collect();
        assert_eq!(
            reach.len(),
            29,
            "token 1's reach, as the headed log reports it"
        );
        let far = reach.iter().map(|at| at.0 + at.1).max().expect("a reach");
        let mut tied: Vec<_> = reach.iter().filter(|at| at.0 + at.1 == far).collect();
        tied.sort();
        assert_eq!(tied, [&(4, 5), &(5, 4)], "two tiles tie on col + row");

        let forward = reach.clone();
        let backward: Vec<_> = reach.iter().rev().copied().collect();
        let sip: HashMap<TileCoord, TileCoord, BuildHasherDefault<DefaultHasher>> =
            ui.reach.iter().map(|(at, from)| (*at, *from)).collect();
        let fnv: HashMap<TileCoord, TileCoord, BuildHasherDefault<Fnv>> =
            ui.reach.iter().map(|(at, from)| (*at, *from)).collect();
        assert_ne!(
            sip.keys().collect::<Vec<_>>(),
            fnv.keys().collect::<Vec<_>>(),
            "the two maps iterate in different orders"
        );

        let by_sum = |tiles: &[TileCoord]| tiles.iter().copied().max_by_key(|at| at.0 + at.1);
        assert_ne!(by_sum(&forward), by_sum(&backward));

        assert_eq!(step, (5, 4), "the greater column wins the tie");
        for (name, target) in [
            ("forward", hover_target(forward)),
            ("backward", hover_target(backward)),
            ("sip map", hover_target(sip.keys().copied())),
            ("fnv map", hover_target(fnv.keys().copied())),
        ] {
            assert_eq!(target, Some(step), "{name}");
        }
    }

    #[test]
    fn the_demo_hover_target_is_unchanged() {
        let (ui, step) = laid(demo_map());
        let tied = ui
            .reach
            .keys()
            .filter(|at| at.0 + at.1 == step.0 + step.1)
            .count();
        assert_eq!((step, tied), ((15, 19), 1));
    }
}
