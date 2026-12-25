use super::*;

pub(crate) fn generator_pack_roots() -> Vec<std::path::PathBuf> {
    let resources = std::env::current_exe().ok().and_then(|exe| isocosm_campaign::bundle_resources(&exe));
    let core = resources.as_ref().map_or_else(|| example_pack("core"), |dir| dir.join("core"));
    let mut roots = vec![core];
    if let Some(resources) = resources {
        roots.push(resources.join("packs"));
    }
    if cfg!(test) || std::env::var_os("ISOCOSM_WATCHTOWER_SELFTEST").is_some() {
        roots.extend(["demo", "watchtower"].map(example_pack));
    }
    let local = std::path::PathBuf::from("packs");
    if local.is_dir() {
        roots.push(local);
    }
    if let Some(paths) = std::env::var_os("ISOCOSM_PACK_DIRS") {
        roots.extend(std::env::split_paths(&paths));
    }
    roots
}

fn example_pack(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../isocosm-system/examples/packs")
        .join(name)
}

pub(crate) fn parse_net_intent() -> Option<NetIntent> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--host") {
        Some(NetIntent::Host)
    } else if let Some(i) = args.iter().position(|a| a == "--resume-handoff") {
        args.get(i + 1).map(|path| NetIntent::ResumeHandoff(path.clone()))
    } else if let Some(i) = args.iter().position(|a| a == "--join") {
        args.get(i + 1).map(|t| NetIntent::Join(t.clone()))
    } else {
        None
    }
}

pub(crate) fn parse_viewer() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--as")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

pub(crate) fn parse_campaign() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--campaign")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

pub(crate) fn document_slug(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

pub(crate) fn map_path(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from("maps").join(format!("{}.json", document_slug(name)))
}

pub(crate) fn campaign_path(name: &str) -> std::path::PathBuf {
    campaign_folder().join(format!("{}.redb", document_slug(name)))
}

pub(crate) fn family_path(name: &str) -> std::path::PathBuf {
    let folder = campaign_folder();
    let kept = folder.join(format!("{}.family", isocosm_core::table_files::file_stem(name)));
    let earlier = folder.join(format!("{}.family", document_slug(name)));
    match !kept.exists() && earlier.exists() {
        true => earlier,
        false => kept,
    }
}

pub(crate) fn campaign_folder() -> std::path::PathBuf {
    let here = std::path::PathBuf::from("campaigns");
    if here.is_dir() || cfg!(test) {
        return here;
    }
    crate::terrain_preferences::app_folder("Isocosm", "isocosm")
        .map_or(here, |folder| folder.join("campaigns"))
}

impl App {
    pub(crate) fn boot() -> Self {
        let roots = generator_pack_roots();
        let generator_catalog = GeneratorCatalog::discover(&roots);
        let (pack_beats, beat_diagnostics) = generator_catalog.choreography();
        for diagnostic in &beat_diagnostics {
            eprintln!("[isocosm] choreography: {diagnostic}");
        }
        let mut sheet = isomere::host::game_window_sheet(board_css());
        sheet.push_str(
            ".cambium-window { background:#14161d; color:#e6e8ed; }
             .cambium-window-body > .app { height:100%; min-height:0; }",
        );
        for beat in &pack_beats {
            sheet.push('\n');
            sheet.push_str(&beat.css);
        }
        let (pack_appearance, overlaid) = pack_appearance(&roots);
        if overlaid {
            sheet.push('\n');
            sheet.push_str(&isocosm_views::class_css(&pack_appearance));
        }
        let pack_emotes: Vec<(String, String)> = pack_beats
            .iter()
            .filter_map(|b| b.emote.clone().map(|label| (b.name.clone(), label)))
            .collect();
        Self {
            campaign: CampaignStore::new(),
            journal: Vec::new(),
            history: Journal::new(),
            history_origin: None,
            source_history_len: None,
            source_history_attached: false,
            last_overmap_swatch: None,
            atlas_label_cache: HashMap::new(),
            overmap_frame_at: None,
            last_storylet_inputs: None,
            action_rng: Rng::new(0x15D_0BE),
            own_requests: 0,
            beat_until: None,
            sheet,
            native_choreography: Vec::new(),
            last_viewport: (0.0, 0.0),
            scene_board: None,
            family_scenes: Default::default(),
            profile: std::env::var_os("ISOCOSM_PROFILE").is_some(),
            net_intent: parse_net_intent(),
            net_is_host: false,
            viewer_arg: parse_viewer(),
            campaign_arg: parse_campaign(),
            net: None,
            family_table: None,
            table_board_sequence: None,
            family_request_pumps: Vec::new(),
            family_wake: None,
            family_host_net: None,
            family_guest: None,
            sharing: Default::default(),
            last_net_version: 0,
            net_selftest: std::env::var_os("ISOCOSM_NET_SELFTEST").is_some(),
            travel_selftest: std::env::var_os("ISOCOSM_TRAVEL_SELFTEST").is_some(),
            travel_fired: false,
            cmd_selftest: std::env::var_os("ISOCOSM_CMD_SELFTEST").is_some(),
            cmd_fired: false,
            watchtower_selftest: std::env::var_os("ISOCOSM_WATCHTOWER_SELFTEST").is_some(),
            watchtower_fired: false,
            convince_selftest: std::env::var_os("ISOCOSM_CONVINCE_SELFTEST").is_some(),
            convince_fired: false,
            storylet_selftest: std::env::var_os("ISOCOSM_STORYLET_SELFTEST").is_some(),
            storylet_fired: false,
            overmap_selftest: std::env::var_os("ISOCOSM_OVERMAP_SELFTEST").is_some(),
            overmap_fired: false,
            overmap_source_time_selftest: std::env::var_os("ISOCOSM_OVERMAP_SOURCE_TIME_SELFTEST")
                .is_some(),
            compendium_selftest: std::env::var_os("ISOCOSM_COMPENDIUM_SELFTEST").is_some(),
            compendium_fired: false,
            whisper_selftest: std::env::var_os("ISOCOSM_WHISPER_SELFTEST").is_some(),
            whisper_fired: false,
            turns_selftest: std::env::var_os("ISOCOSM_TURNS_SELFTEST").is_some(),
            select_selftest: std::env::var_os("ISOCOSM_SELECT_SELFTEST").is_some(),
            select_fired: false,
            overlay_selftest: std::env::var("ISOCOSM_OVERLAY_SELFTEST")
                .ok()
                .map(|value| crate::selftest::OverlayArm::of(&value)),
            overlay_fired: false,
            turns_fired: false,
            terrain_receipt: crate::selftest::TerrainReceipt::from_env(),
            family_selftest: selftest::FamilySelftest::from_env(),
            magic_selftest: selftest::MagicSelftest::from_env(),
            region_selftest: selftest::RegionSelftest::from_env(),
            look_selftest: selftest::LookSelftest::from_env(),
            pathfinder_selftest: selftest::PathfinderSelftest::from_env(),
            ars_selftest: selftest::ArsSelftest::from_env(),
            combat_selftest: std::env::var_os("ISOCOSM_COMBAT_SELFTEST").is_some(),
            combat_swings: 4,
            last_swing: None,
            combat_emoted: false,
            travel_emitted: Vec::new(),
            started: None,
            selftest_fired: false,
            system: None,
            last_sheet_open: None,
            generation_tape: EntropyTape::from_seed(
                std::env::var("ISOCOSM_GEN_SEED")
                    .ok()
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or_else(|| {
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|duration| duration.as_nanos() as u64)
                            .unwrap_or(1)
                    }),
            ),
            generation_ordinal: 0,
            generator_catalog,
            last_generator_selection: None,
            pack_emotes,
            pack_appearance: std::rc::Rc::new(pack_appearance),
        }
    }
}

fn pack_appearance(roots: &[std::path::PathBuf]) -> (isocosm_views::appearance::Library, bool) {
    let mut library = isocosm_views::appearance::Library::core();
    let core = roots.first().and_then(|path| path.canonicalize().ok());
    let mut overlaid = false;
    let mut packs = Vec::new();
    for root in roots {
        if root.join("appearance.toml").is_file() {
            packs.push(root.clone());
        } else if let Ok(entries) = std::fs::read_dir(root) {
            let mut children: Vec<_> = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.join("appearance.toml").is_file())
                .collect();
            children.sort();
            packs.extend(children);
        }
    }
    for pack in packs {
        if pack.canonicalize().ok() == core {
            continue;
        }
        let path = pack.join("appearance.toml");
        let read = |file: &str| {
            std::fs::read(pack.join(file)).map_err(|error| format!("{file}: {error}"))
        };
        let result = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| library.overlay(&text, &read));
        match result {
            Ok(()) => overlaid = true,
            Err(error) => eprintln!("[isocosm] appearance {}: {error}", path.display()),
        }
    }
    (library, overlaid)
}
