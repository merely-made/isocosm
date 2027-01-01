use super::*;
use crate::family_table::FamilyTable;
use isocosm_core::table_files::file_stem;
use isocosm_native::founding::{Blank, Land, PackSet, Quickstart};
use isocosm_views::{SavedCampaign, StartRequest, StartScreen};
use std::path::{Path, PathBuf};

const PLAYED: &str = isocosm_core::table_files::WORLD_FILE;
const EARLIER: &str = isocosm_core::table_files::EARLIER_WORLD_FILE;
pub(crate) const AWAY: &str = "put away";

pub(crate) fn saved_campaigns(folder: &Path) -> Vec<SavedCampaign> {
    let mut found = campaigns_in(folder, false);
    found.extend(campaigns_in(&folder.join(AWAY), true));
    found
}

pub(crate) fn campaigns_in(folder: &Path, away: bool) -> Vec<SavedCampaign> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<(std::time::SystemTime, SavedCampaign)> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|kind| kind == PLAYED || kind == EARLIER)
        })
        .filter_map(|entry| {
            let path = entry.path();
            let changed = entry.metadata().ok()?.modified().ok()?;
            let saved = SavedCampaign {
                name: campaign_name(&path),
                saved: since(changed),
                file: path.to_str()?.to_owned(),
                away,
                shared: None,
            };
            Some((changed, saved))
        })
        .collect();
    found.sort_by_key(|(changed, _)| std::cmp::Reverse(*changed));
    found.into_iter().map(|(_, saved)| saved).collect()
}

fn belongs(folder: &Path, request: &StartRequest) -> bool {
    let path = match request {
        StartRequest::Open(file)
        | StartRequest::Rename { file, .. }
        | StartRequest::PutAway(file)
        | StartRequest::BringBack(file)
        | StartRequest::KeepEverywhere(file) => Path::new(file),
        _ => return true,
    };
    let parent = path.parent();
    (parent == Some(folder) || parent == Some(folder.join(AWAY).as_path()))
        && path
            .extension()
            .is_some_and(|ext| ext == PLAYED || ext == EARLIER)
        && !path.is_symlink()
}

fn moved(folder: &Path, request: &StartRequest) -> Option<Result<String, String>> {
    let placed = |file: &str, to: PathBuf, said: String| {
        crate::exchange::move_campaign(Path::new(file), &to).map(|()| said)
    };
    let named = |file: &str| Path::new(file).file_name().unwrap_or_default().to_owned();
    let called = |file: &str| campaign_name(Path::new(file));
    Some(match request {
        StartRequest::Rename { file, name } => {
            let kept = file_stem(name);
            let to = folder.join(format!("{kept}.{PLAYED}"));
            placed(file, to, format!("Renamed to {kept}."))
        },
        StartRequest::PutAway(file) => {
            let to = folder.join(AWAY).join(named(file));
            placed(
                file,
                to,
                format!("{} is put away. Nothing was deleted.", called(file)),
            )
        },
        StartRequest::BringBack(file) => placed(
            file,
            folder.join(named(file)),
            format!("{} is back.", called(file)),
        ),
        _ => return None,
    })
}

pub(crate) fn campaign_name(file: &Path) -> String {
    let stem = file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let earlier = stem.contains('_') && !stem.chars().any(|c| c.is_uppercase() || c == ' ');
    match earlier {
        true => spoken(stem),
        false => stem.to_owned(),
    }
}

fn spoken(slug: &str) -> String {
    let words = slug.split('_').filter(|word| !word.is_empty()).map(|word| {
        let mut letters = word.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        first.chain(letters).collect::<String>()
    });
    words.collect::<Vec<_>>().join(" ")
}

pub(crate) fn since(changed: std::time::SystemTime) -> String {
    let minutes = changed.elapsed().map_or(0, |away| away.as_secs() / 60);
    match minutes {
        0 => "Played just now".into(),
        1..=59 => format!("Played {minutes} min ago"),
        60..=1439 => format!("Played {} h ago", minutes / 60),
        _ => format!("Played {} days ago", minutes / 1440),
    }
}

fn editions() -> Vec<(String, String)> {
    match isocosm_campaign::bundled() {
        Ok(packs) => packs
            .iter()
            .filter(|pack| pack.edition().system.is_some() && pack.edition().extends.is_none())
            .map(|pack| (pack.id().to_owned(), pack.manifest().name.clone()))
            .collect(),
        Err(error) => {
            eprintln!("[isocosm] rules editions: {error}");
            Vec::new()
        },
    }
}

fn books(edition: &str) -> Result<PackSet, String> {
    if edition == isocosm_system::ars::SYSTEM {
        isocosm_native::ruleset::ars::every_book()
    } else {
        PackSet::bundled(edition)
    }
}

impl App {
    pub(crate) fn open_named(&mut self, ui: &mut UiState, name: &str) {
        let Ok(folder) = self.devices.folder() else {
            self.offer_start(ui);
            ui.status = "Choose a campaign Mere first.".into();
            return;
        };
        let kept = folder.join(format!("{}.{PLAYED}", file_stem(name)));
        let earlier = kept.with_extension(isocosm_core::table_files::EARLIER_WORLD_FILE);
        let file = if kept.exists() { kept } else { earlier };
        let opened = if file.exists() {
            crate::exchange::adopted(&file)
                .and_then(|file| FamilyTable::open(&file))
                .and_then(|mut table| Ok((table.projections()?, table)))
        } else {
            Err("there is no campaign of that name".to_owned())
        };
        match opened {
            Ok((projections, table)) => {
                self.family_table = Some(table);
                ui.net_mode = NetMode::Remote;
                ui.name_campaign(campaign_name(&file));
                ui.set_vtt_projections(projections);
            },
            Err(error) => {
                self.offer_start(ui);
                ui.status = format!("{name} did not open: {error}");
            },
        }
    }

    pub(crate) fn offer_start(&self, ui: &mut UiState) {
        let lands = Land::ALL.map(|land| land.label().to_owned()).to_vec();
        let worlds = Quickstart::carried()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let start = StartScreen::offering(self.devices.saved(), editions(), lands);
        let mut start = start.with_worlds(worlds);
        self.devices.tell(&mut start);
        ui.start = Some(start);
        ui.status.clear();
    }

    pub(crate) fn pump_start(&mut self, ctx: &mut Ctx<'_>) -> bool {
        if ctx.runner.state().leave_requested {
            self.close_table();
            self.devices.follow(None);
            ctx.runner.update(|ui| {
                ui.leave_requested = false;
                ui.name_campaign(String::new());
                ui.set_vtt_projections(Vec::new());
                ui.net_mode = NetMode::Local;
                self.offer_start(ui);
            });
            return true;
        }
        if ctx.runner.state().start.is_none() {
            return false;
        }
        let mut request = None;
        if ctx
            .runner
            .state()
            .start
            .as_ref()
            .is_some_and(|start| start.request.is_some())
        {
            ctx.runner.update(|ui| {
                request = ui.start.as_mut().and_then(|start| start.request.take());
            });
        }
        if request.is_none() {
            return true;
        }
        if let Some(StartRequest::Join) = request {
            self.begin_joining(ctx);
            return true;
        }
        let folder = match self.devices.folder() {
            Ok(folder) => folder,
            Err(error) => {
                ctx.runner.update(|ui| ui.status = error);
                return true;
            },
        };
        if request
            .as_ref()
            .is_some_and(|asked| !belongs(&folder, asked))
        {
            ctx.runner
                .update(|ui| ui.status = "The campaign is outside this shelf.".into());
            return true;
        }
        if let Some(done) = request.as_ref().and_then(|asked| moved(&folder, asked)) {
            ctx.runner.update(|ui| {
                ui.status = done.unwrap_or_else(|problem| format!("Not possible: {problem}."));
                if let Some(start) = &mut ui.start {
                    start.campaigns = self.devices.saved();
                    self.devices.tell(start);
                }
            });
            return true;
        }
        if let Some(done) = request
            .as_ref()
            .and_then(|asked| self.devices.answer(asked))
        {
            ctx.runner.update(|ui| {
                ui.status = done.unwrap_or_else(|problem| format!("Not possible: {problem}."));
            });
            return true;
        }
        let mut called = String::new();
        let mut kept = None;
        let opened = match request {
            Some(StartRequest::Open(file)) => {
                called = campaign_name(Path::new(&file));
                crate::exchange::adopted(Path::new(&file)).and_then(|file| {
                    self.devices.follow(Some(&file));
                    FamilyTable::open(&file)
                })
            },
            Some(StartRequest::Create {
                living,
                name,
                edition,
                land,
                regions,
                everywhere,
            }) => {
                called.clone_from(&name);
                let path = folder.join(format!("{}.{PLAYED}", file_stem(&name)));
                kept = everywhere.then(|| path.clone());
                let seed = self.generation_tape.draw();
                let made = land.checked_sub(Land::ALL.len());
                let made = made.and_then(|index| Quickstart::carried().into_iter().nth(index));
                books(&edition).and_then(|edition| match made {
                    Some((_, pack)) => {
                        let world = Quickstart {
                            name,
                            seed,
                            edition,
                            pack,
                        };
                        FamilyTable::found(&path, || {
                            use isocosm_native::native::{Appearances, GameBindings};
                            let mut table = world.found()?;
                            let section = table
                                .sections
                                .get(isocosm_native::MODE)
                                .ok_or("missing table bindings")?;
                            let game = GameBindings::decode(section)?;
                            let mut looks = Appearances::read(&table.session)?;
                            for recipe in game.characters().values() {
                                if looks.of(recipe.entity).is_some() {
                                    continue;
                                }
                                let look =
                                    self.pack_appearance.founder_clothes(seed ^ recipe.entity);
                                looks.set(&mut table.session, recipe.entity, table.host, &look)?;
                            }
                            Ok(table)
                        })
                    },
                    None => {
                        let land = Land::ALL[land % Land::ALL.len()];
                        FamilyTable::create(
                            &Blank {
                                living,
                                seed,
                                edition,
                                regions,
                                land,
                                name,
                            },
                            &path,
                        )
                    },
                })
            },
            Some(_) | None => return true,
        };
        let kept = kept.filter(|_| opened.is_ok());
        let refused = kept.and_then(|path| self.devices.keep(&path).err());
        let shown = opened.and_then(|mut table| Ok((table.projections()?, table)));
        ctx.runner.update(|ui| match shown {
            Ok((projections, table)) => {
                self.family_table = Some(table);
                ui.start = None;
                ui.net_mode = NetMode::Remote;
                ui.name_campaign(called);
                ui.set_vtt_projections(projections);
                ui.status = refused.unwrap_or_default();
            },
            Err(error) => ui.status = format!("That campaign did not open: {error}"),
        });
        true
    }

    fn close_table(&mut self) {
        self.family_request_pumps.clear();
        self.family_host_net = None;
        self.family_table = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deferred_campaign_request_must_still_belong_to_the_active_shelf() {
        let root = Path::new("campaigns");
        let request = StartRequest::Open(format!("campaigns/one.{PLAYED}"));
        assert!(belongs(root, &request));
        assert!(!belongs(&root.join("meres/another"), &request));
        let from_another =
            StartRequest::KeepEverywhere(format!("campaigns/meres/another/one.{PLAYED}"));
        assert!(!belongs(root, &from_another));
    }

    #[test]
    fn every_size_and_land_the_start_screen_offers_makes_a_campaign_with_ground() {
        let folder =
            std::env::temp_dir().join(format!("isocosm-start-sizes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let sizes = isocosm_views::START_SIZES.map(|(_, regions)| (regions, Land::Flat));
        let lands = Land::ALL.map(|land| (isocosm_views::START_SIZES[0].1, land));
        for (index, (regions, land)) in sizes.into_iter().chain(lands).enumerate() {
            let name = format!("Vale {index}");
            let edition = isocosm_native::founding::PackSet::bundled("5e-srd").unwrap();
            let blank = Blank {
                living: false,
                name: name.clone(),
                seed: 7,
                edition,
                regions,
                land,
            };
            let ledger = folder.join(format!("vale-{index}.cosm"));
            let mut table = FamilyTable::create(&blank, &ledger)
                .unwrap_or_else(|error| panic!("{regions:?} {land:?}: {error}"));
            let shown = table.projections().unwrap();
            assert!(
                shown
                    .iter()
                    .any(|view| view.id == "vtt:map" && !view.cards.is_empty())
            );
            let sheets = shown.iter().find(|view| view.id == "vtt:sheets").unwrap();
            assert!(sheets.cards.iter().any(|card| card.id == "dice"));
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn a_campaign_is_renamed_put_away_and_brought_back_whole() {
        let folder =
            std::env::temp_dir().join(format!("isocosm-start-moves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let make = |name: &str| {
            let edition = PackSet::bundled("5e-srd").unwrap();
            let regions = isocosm_views::START_SIZES[0].1;
            let blank = Blank {
                living: false,
                name: name.into(),
                seed: 7,
                edition,
                regions,
                land: Land::Flat,
            };
            let ledger = folder.join(format!("{}.{PLAYED}", file_stem(name)));
            FamilyTable::create(&blank, &ledger).unwrap()
        };
        let names = |away| {
            let folder = if away {
                folder.join(AWAY)
            } else {
                folder.clone()
            };
            let mut names: Vec<_> = campaigns_in(&folder, away)
                .into_iter()
                .map(|held| held.name)
                .collect();
            names.sort();
            names
        };
        let at = |name: &str| folder.join(name).to_str().unwrap().to_owned();
        let open = make("Vale");
        drop(make("Marsh"));
        let rename = |name: &str| StartRequest::Rename {
            file: at("Vale.cosm"),
            name: name.into(),
        };
        assert!(
            moved(&folder, &rename("Harrow Vale"))
                .unwrap()
                .unwrap_err()
                .contains("open")
        );
        drop(open);
        assert!(
            moved(&folder, &rename("Marsh"))
                .unwrap()
                .unwrap_err()
                .contains("already")
        );
        std::fs::write(folder.join("Vale.cosm.history"), b"kept").unwrap();
        moved(&folder, &rename("Harrow's Vale")).unwrap().unwrap();
        assert_eq!(names(false), ["Harrow's Vale", "Marsh"]);
        moved(&folder, &StartRequest::PutAway(at("Harrow's Vale.cosm")))
            .unwrap()
            .unwrap();
        assert_eq!(
            (names(false), names(true)),
            (vec!["Marsh".into()], vec!["Harrow's Vale".into()])
        );
        let away = format!("{AWAY}/Harrow's Vale.cosm");
        moved(&folder, &StartRequest::BringBack(at(&away)))
            .unwrap()
            .unwrap();
        assert_eq!(
            std::fs::read(folder.join("Harrow's Vale.cosm.history")).unwrap(),
            b"kept"
        );
        std::fs::remove_file(folder.join("Harrow's Vale.cosm.history")).unwrap();
        assert_eq!(
            campaign_name(Path::new("goblin_s_road.cosm")),
            "Goblin S Road"
        );
        let ledger = folder.join("Harrow's Vale.cosm");
        let mut table = FamilyTable::open(&ledger).unwrap();
        assert!(!table.projections().unwrap().is_empty());
        drop(table);
        assert!(moved(&folder, &StartRequest::Join).is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_earlier_campaign_file_is_renamed_when_it_is_opened() {
        let folder =
            std::env::temp_dir().join(format!("isocosm-start-earlier-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let edition = PackSet::bundled("5e-srd").unwrap();
        let regions = isocosm_views::START_SIZES[0].1;
        let blank = Blank {
            living: false,
            name: "Vale".into(),
            seed: 7,
            edition,
            regions,
            land: Land::Flat,
        };
        let earlier = folder.join(format!("Vale.{EARLIER}"));
        drop(FamilyTable::create(&blank, &earlier).unwrap());
        std::fs::write(folder.join(format!("Vale.{EARLIER}.history")), b"kept").unwrap();
        assert_eq!(campaigns_in(&folder, false)[0].name, "Vale");

        let kept = crate::exchange::adopted(&earlier).unwrap();
        assert_eq!(kept, folder.join(format!("Vale.{PLAYED}")));
        assert!(!earlier.exists());
        let history = folder.join(format!("Vale.{PLAYED}.history"));
        assert_eq!(std::fs::read(&history).unwrap(), b"kept");
        std::fs::remove_file(history).unwrap();
        assert_eq!(crate::exchange::adopted(&kept).unwrap(), kept);
        let mut table = FamilyTable::open(&kept).unwrap();
        assert!(!table.projections().unwrap().is_empty());
        drop(table);

        std::fs::write(&earlier, b"another").unwrap();
        assert!(
            crate::exchange::adopted(&earlier)
                .unwrap_err()
                .contains("already")
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
