// SPDX-License-Identifier: MIT OR Apache-2.0

//! Everything the command line and the environment decided, before a window
//! exists.
//!
//! Split out of `main.rs` at the 600-line ceiling when M4 of the isomere plan
//! added the product impl. The seam is the one the file already had: these are
//! the functions that run once, from `App::boot`, with no window, no runner
//! and no host in sight — the document-slug paths a dispatch resolves later,
//! the pack roots, the three command-line parsers, and the constructor that
//! reads the environment. Nothing per-frame is here; `hooks.rs` next door is
//! what that is for.

use super::*;

/// Search the bundled `core` pack, a project-local pack root, and user-selected
/// roots. Entries may be pack directories or directories containing packs.
///
/// (This doc had drifted two functions away from what it documents; the M4
/// split put it back.)
pub(crate) fn generator_pack_roots() -> Vec<std::path::PathBuf> {
    // The `core` pack ships the default beat vocabulary (strike, recoil, fall,
    // cheer...). It is a pack like any other, so a campaign overrides a beat
    // simply by declaring the same name: the app owns no choreography.
    let resources = std::env::current_exe().ok().and_then(|exe| isocosm_campaign::bundle_resources(&exe));
    let core = resources.as_ref().map_or_else(|| example_pack("core"), |dir| dir.join("core"));
    let mut roots = vec![core];
    if let Some(resources) = resources {
        roots.push(resources.join("packs"));
    }
    // `demo` and `watchtower` are fixtures: the host's tests and the watchtower
    // self-test load them, a user's table does not.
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

/// Parse original hosting, guest join or successor reopen from the command line.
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

/// Parse `--as <player>` from the command line.
pub(crate) fn parse_viewer() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--as")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// Parse `--campaign <name>` for checkpoint restore. The name shares the map
/// slug convention, so `--campaign "Demo Skirmish"` resolves its paired store.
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

/// The public, reviewable map document.
pub(crate) fn map_path(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from("maps").join(format!("{}.json", document_slug(name)))
}

/// The private GM store paired with a map. Muniment's redb backend makes the
/// slot durable; it is intentionally outside the map's shareable JSON.
pub(crate) fn campaign_path(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from("campaigns").join(format!("{}.redb", document_slug(name)))
}

/// Accepted native/session records live beside, but separately from, the
/// private GM store and the legacy public checkpoint.
pub(crate) fn family_path(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from("campaigns").join(format!("{}.family", document_slug(name)))
}

impl App {
    /// Everything the command line and the environment decided, before a window
    /// exists. The content packs are read here because the stylesheet the host
    /// is handed in `init` is the app sheet plus whatever choreography they
    /// declared.
    pub(crate) fn boot() -> Self {
        let roots = generator_pack_roots();
        let generator_catalog = GeneratorCatalog::discover(&roots);
        // Choreography is pack data: the stylesheet the packs supply is appended
        // to the app's, and the emote menu is built from whichever beats they
        // marked emotable. A table with no packs still plays a correct game; it
        // just plays it without flourishes, which is safe precisely because no
        // rule may read a beat.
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
        // Looks are pack data too (doctrine VTT 7): the core pack's are built
        // in, and every other pack's `appearance.toml` overlays them. The
        // class rules are baked again only when a pack changed them.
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
            // A fixed seed keeps a solo session reproducible and makes the headed
            // verification deterministic. A real table seeds this per session.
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
            family_request_pumps: Vec::new(),
            family_wake: None,
            family_host_net: None,
            family_guest: None,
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
            // `ISOCOSM_GEN_SEED` fixes the generator tape so `>gen` previews and
            // rerolls are reproducible (headed verification, and a table that wants
            // a deterministic session); otherwise the wall clock seeds it as before.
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

/// The core pack's looks with every other found pack's `appearance.toml`
/// laid over them in root order, and whether any was. A pack that does not
/// parse is reported and skipped, so one bad pack cannot blank the board.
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
