// SPDX-License-Identifier: MPL-2.0
use super::*;
use mesocosm_runtime::{Runtime, continuation::LoopPhase};
use std::collections::BTreeSet;

#[test]
fn same_projection_lives_away_from_view_and_reopens_at_selected_site() {
    let dir = tempfile::tempdir().unwrap();
    for seed in [9, 104] {
        let draft = Panel::starter(seed);
        let mut projection = Panel::new(draft.clone()).unwrap();
        let mut reference = Panel::generate(&draft).unwrap();
        let at_site = |s: &Session, site| {
            s.sim
                .state()
                .population
                .groups
                .iter()
                .filter(|(_, g)| g.entity.resident_site() == Some(site))
                .map(|(id, g)| (*id, g.clone()))
                .collect::<Vec<_>>()
        };
        let away=reference.sim.state().population.groups.values()
            .find_map(|g|g.entity.body.as_ref().and_then(|_|g.entity.resident_site()).filter(|&id|id!=1))
            .expect("a founded body outside the watched site");
        let original = at_site(&reference, away);
        projection.site = 1;
        let start = reference.sim.genesis().started;
        let day = draft.daily.as_ref().unwrap().day;
        let end = start + day;
        projection.seek(end).unwrap();
        reference.advance(day).unwrap();
        assert_ne!(at_site(&reference, away), original);
        assert_eq!(at_site(&projection.session, away), at_site(&reference, away));
        assert_eq!(
            projection.session.sim.state_hash(),
            reference.sim.state_hash()
        );
        let transfers = projection.transfers.clone();
        projection.seek(start + day / 3).unwrap();
        projection.seek(end).unwrap();
        assert_eq!(projection.transfers, transfers);
        assert_eq!(
            projection.session.sim.state_hash(),
            reference.sim.state_hash()
        );

        let folder = Panel::save(&projection.session, dir.path()).unwrap();
        let entry = folder.join("world.cosm");
        let saved = native(&entry);
        let runtime = Runtime::enter_founding_at(&saved, 4, None, Some(1)).unwrap();
        assert_eq!(runtime.current_loop_phase(), Some(LoopPhase::Watching));
        assert_eq!(runtime.view().sites, BTreeSet::from([1]));
        assert_eq!(runtime.tick(), end);
        assert_eq!(runtime.save().entries.len(), reference.entries.len() + 1);
        let reopened = Runtime::resume_game_with_mode(runtime.save_game(), 4, None).unwrap();
        assert_eq!(reopened.view(), runtime.view());
        assert_eq!(reopened.sim().state_hash(), runtime.sim().state_hash());

        projection.path = TextInput::new(entry.to_string_lossy());
        projection.reopen().unwrap();
        assert_eq!(projection.transfers, transfers);
        assert_eq!(
            projection.session.sim.state_hash(),
            reference.sim.state_hash()
        );
        let archived: Founding =
            toml::from_str(&std::fs::read_to_string(folder.join("founding.toml")).unwrap())
                .unwrap();
        assert_eq!(archived, draft);
    }
}

#[test]
fn independent_body_maps_are_authored_imported_and_expressed() {
    let dir = tempfile::tempdir().unwrap();
    let authored:Founding=toml::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../shared/cosmograph/examples/optional-gland.toml"))).unwrap();
    let mut p=Panel::new(Founding {seed:12,..authored}).unwrap();
    let initial = p.session.sim.state_hash();
    let first = p.map().unwrap().clone();
    p.run = 1;
    p.bind("kind:frond".into());
    p.repeat(true);
    p.cohort = field(1);
    p.population = field(48);
    p.seed = field(104);
    p.project().unwrap();
    assert_ne!(p.session.sim.state_hash(), initial);
    assert_eq!(p.session.sim.genesis().seed, 104);
    assert_eq!(
        p.session
            .sim
            .genesis()
            .founding
            .as_ref()
            .unwrap()
            .cohort_size,
        1
    );
    assert_eq!(p.map().unwrap().regions["region:gland"], "kind:frond");
    let new_map = p.map().unwrap().clone();
    assert_ne!(new_map, first);
    let folder = Panel::save(&p.session, dir.path()).unwrap();
    p.lineage = "lineage:2".into();
    p.path = TextInput::new(folder.join("lineage-0.toml").to_string_lossy());
    p.load_map().unwrap();
    assert_eq!(p.map().unwrap(), &new_map);
    let i = p.map_mut().branch_from(0).unwrap();
    assert_eq!(p.map().unwrap().grammar.seed[i].parent, Some(0));
    p.project().unwrap();
    let sim = &p.session.sim;
    assert!(
        sim.state()
            .population
            .groups
            .values()
            .any(|g| g.entity.lineage == "lineage:2" && g.entity.body.is_some())
    );
    assert_eq!(sim.genesis().founding.as_ref().unwrap().body_maps.len(), 2);
    let hash = sim.state_hash();
    p.cohort = field(0);
    assert!(p.project().is_err());
    assert_eq!(p.session.sim.state_hash(), hash);
}

#[test]
fn comparing_edits_keeps_the_original_at_the_displayed_tick() {
    let base = tempfile::tempdir().unwrap();
    let mut panel = Panel::new(Panel::starter(104)).unwrap();
    let start = panel.session.sim.genesis().started;
    panel.seek(start + 12).unwrap();
    panel.site = 1;
    let unchanged = panel.session.clone();
    panel.repeat(true);
    panel.compare_edit().unwrap();
    let edited_hash = panel.session.sim.state_hash();
    assert_ne!(unchanged.sim.state_hash(), edited_hash);
    assert_eq!(
        panel.original.as_ref().unwrap().sim.state_hash(),
        unchanged.sim.state_hash()
    );
    assert_eq!(panel.site, 1);
    panel.seek(start).unwrap();
    panel.seek(start + 12).unwrap();
    assert_eq!(
        panel.original.as_ref().unwrap().sim.state_hash(),
        unchanged.sim.state_hash()
    );
    assert_eq!(panel.session.sim.state_hash(), edited_hash);

    panel.next_preset();
    panel.compare_edit().unwrap();
    assert_ne!(panel.session.sim.state_hash(), edited_hash);
    let mut reference = unchanged.clone();
    reference.advance(6).unwrap();
    panel.seek(start + 18).unwrap();
    assert_eq!(
        panel.original.as_ref().unwrap().sim.state_hash(),
        reference.sim.state_hash()
    );
    let mut edited = Panel::generate(&panel.recipe().unwrap()).unwrap();
    edited.advance(18).unwrap();
    assert_eq!(panel.session.sim.state_hash(), edited.sim.state_hash());
    for world in [panel.original.as_ref().unwrap(), &panel.session] {
        let dir = Panel::save(world, base.path()).unwrap();
        let bytes = native(&dir.join("world.cosm"));
        let saved = Session::load_json(&bytes, Execution::Grouped).unwrap();
        assert_eq!(saved.sim.state_hash(), world.sim.state_hash());
        let entered = Runtime::enter_founding_at(&bytes, 4, None, Some(panel.site)).unwrap();
        assert_eq!(entered.tick(), start + 18);
        assert_eq!(entered.view().sites, BTreeSet::from([1]));
    }
    panel.cohort = field(0);
    assert!(panel.compare_edit().is_err());
    assert_eq!(
        panel.original.as_ref().unwrap().sim.state_hash(),
        reference.sim.state_hash()
    );
    assert_eq!(panel.session.sim.state_hash(), edited.sim.state_hash());
}

#[test]
fn watched_site_pages_the_whole_ground_and_keeps_representatives_on_it() {
    let mut draft = Panel::starter(9);
    let Some(cosmograph::map::Layout::Grid(ref mut grid)) = draft.map else { unreachable!() };
    grid.side = 512;
    let mut panel = Panel::new(draft).unwrap();
    panel.seek(panel.session.sim.genesis().started + 12).unwrap();
    let mut representatives = BTreeMap::new();
    for group in panel.session.sim.state().population.groups.values() {
        let body = &group.entity;
        if body.alive && body.body.is_some() && let Some(site) = body.resident_site() {
            *representatives.entry(site).or_insert(0usize) += 1;
        }
    }
    let (&site, _) = representatives.iter().max_by_key(|(_, n)| *n).expect("populated site");
    let saved = serde_json::to_vec(&panel.session.save()).unwrap();
    let runtime = Runtime::enter_founding_at(&saved, 4, None, Some(site)).unwrap();
    let sim = runtime.sim();
    let before = sim.state_hash();
    let scene = mesocosm_genet::played::scene::watched_site(&sim, site, None, &runtime.view()).unwrap();
    assert!(scene.window.is_paged());
    assert_eq!((scene.window.min, scene.window.max), ([0; 2], [512; 2]));
    assert!(scene.ground.keys().next().is_none());
    assert!(scene.bodies.len() > 1);
    let mut footprints = Vec::new();
    for body in &scene.bodies {
        let bounds = body.document.aabb();
        let [x, _, z] = body.at;
        let rect = [x + bounds.min[0], z + bounds.min[2], x + bounds.max[0], z + bounds.max[2]];
        assert!(rect[0] >= -256 && rect[1] >= -256 && rect[2] <= 256 && rect[3] <= 256);
        assert!(footprints.iter().all(|r: &[i32; 4]| rect[2] <= r[0] || r[2] <= rect[0]
            || rect[3] <= r[1] || r[3] <= rect[1]));
        footprints.push(rect);
    }
    assert_eq!(sim.state_hash(), before);
}

#[test]
fn the_page_and_play_use_the_same_starter() {
    use mesocosm_genet::app::{self as startup, HostConfig};
    let mut page = Panel::new(Panel::starter(1)).unwrap();
    for seed in [1, 32, 65] {
        page.seed = field(seed);
        page.project().unwrap();
        let config = HostConfig { seed, play: true, ..Default::default() };
        let play = startup::play_founding(&config, seed).unwrap();
        assert_eq!(play.genesis.rules.epoch_ticks, cosmograph::rules::year_ticks(play.genesis.rules.tick_microseconds()));
        let g = page.session.sim.genesis();
        assert_eq!(cosmograph::digest(&play.genesis), cosmograph::digest(g), "seed {seed}");
        assert!(g.rules.directing.as_ref().unwrap().regard.is_some());
        assert!(!g.rules.processes.contains_key(cosmograph::harm::hazard::ID));
        assert!(g.rules.site_hazards.is_none());
        assert!(g.rules.processes.contains_key(cosmograph::harm::rest::ID));
    }
}

#[test]
fn play_or_explain_and_reopen_the_played_world() {
    let mut opened = Vec::new();
    for seed in 1..=24 {
        let mut draft = Panel::starter(seed);
        draft.daily = None;
        draft.real_time = false;
        let page = Panel::new(draft).unwrap();
        if let Some(why) = page.entry.range.as_ref().err() {
            assert!(why.contains("stand") || why.contains("food"), "seed {seed}: {why}");
            eprintln!("seed {seed}: {why}");
            continue;
        }
        let runtime = page.entry.enter(10)
            .unwrap_or_else(|why| panic!("seed {seed}: {why}"));
        assert!(runtime.critter().is_some());
        eprintln!("seed {seed}: played");
        if opened.is_empty() {
            reopen_play(page, runtime);
        }
        opened.push(seed);
    }
    assert!(!opened.is_empty());
}

#[test]
fn the_founding_tiers_and_lifespans_can_be_selected_or_removed() {
    use mesocosm_genet::app::{self as startup, HostConfig};
    let mut page = Panel::new(Panel::starter(7)).unwrap();
    page.draft.daily = Some(Default::default());
    page.rings = cambium::TextInput::new("1:15, 3:60");
    page.draft.real_time = true;
    let mut config = HostConfig {
        daily: Some(true), real_time: Some(true),
        rings: Some(HostConfig::parse_rings("1:15, 3:60").unwrap()),
        ..Default::default()
    };
    let draft = page.recipe().unwrap();
    let via_cli = startup::play_founding(&config, 7).unwrap();
    assert_eq!(draft.daily.as_ref().unwrap().rings.len(), 2);
    assert_eq!(via_cli.genesis.rules.daily, draft.daily);
    assert!(draft.real_time && via_cli.genesis.founding.as_ref().unwrap().real_time);
    page.draft.daily = None;
    page.draft.real_time = false;
    page.draft.stock_death = None;
    config.daily = Some(false);
    config.real_time = Some(false);
    config.stock_death = None;
    assert!(startup::play_founding(&config, 7).is_err());
    config.rings = None;
    let via_cli = startup::play_founding(&config, 7).unwrap();
    let draft = page.recipe().unwrap();
    let projected = Panel::generate(&draft).unwrap();
    for g in [projected.sim.genesis(), &via_cli.genesis] {
        assert!(g.rules.daily.is_none());
        assert!(!g.founding.as_ref().unwrap().real_time);
        assert!(g.rules.hosting.as_ref().is_none_or(|h| h.die.is_none()));
    }
}

fn reopen_play(page: Panel, runtime: Runtime) {
    let folder = tempfile::tempdir().unwrap();
    let dir = Panel::save(&page.session, folder.path()).unwrap();
    let path = dir.join("played.cosm");
    let hash = runtime.sim().state_hash();
    let actor = runtime.critter();
    let roster = runtime.deployment();
    mesocosm_genet::played::write_world_trace(&path, &runtime).unwrap();
    drop(runtime);
    drop(page);
    let mut reopened = mesocosm_genet::played::resume(&path, 10).unwrap();
    assert_eq!(reopened.sim().state_hash(), hash);
    assert_eq!(reopened.critter(), actor);
    assert_eq!(reopened.deployment(), roster);
    if actor.is_none() {
        use cosmograph_overlay::{ParticipantHandle, Tick};
        use mesocosm_runtime::continuation::{self, LoopAction, LoopAnswer, LoopInput};
        let reading = reopened.loop_reading().unwrap();
        let offer = &reading.starts[0];
        let action = LoopAnswer::Start { lineage: offer.lineage.clone(), site: offer.site };
        let input = LoopInput { kind: continuation::KIND.into(), version: continuation::VERSION,
            participant: ParticipantHandle(reopened.interim().participant), tick: Tick(reopened.tick()),
            expected: reading.cut, action: LoopAction::Answer(action) };
        reopened.submit_loop_input(&input).unwrap();
        let id = reopened.critter().unwrap();
        assert_eq!(reopened.deployment(), [id].into());
        assert_eq!(reopened.played().unwrap().resident_site(), Some(offer.site));
        assert!(reopened.spatial().members.contains_key(&id));
        assert_eq!(reopened.founding_site(), None);
        reopened = Runtime::resume_world(reopened.save_world().unwrap(), 10, None).unwrap();
        assert_eq!(reopened.deployment(), [id].into());
        assert!(reopened.spatial().members.contains_key(&id));
    }
    let before = reopened.tick();
    reopened.step(1);
    assert!(reopened.tick() > before, "{:?}", reopened.fault());
    mesocosm_genet::played::write_world_trace(&path, &reopened).unwrap();
    drop(reopened);
    let (recorded, replayed) = mesocosm_genet::played::replay(&path).unwrap();
    assert_eq!(recorded, replayed);
}

#[test]
fn a_daily_projection_can_be_played_saved_reopened_and_replayed() {
    for seed in [1, 3, 6] {
        let draft = Panel::starter(seed);
        assert!(draft.daily.is_some() && draft.real_time);
        let page = Panel::new(draft).unwrap();
        let start = page.entry.range.as_ref().unwrap();
        if seed == 1 {
            assert_eq!(start.homes.len(), 59);
            assert_eq!(start.homes.values().map(|h| h.residents).sum::<u64>(), 91);
            assert_eq!(start.homes.values().map(|h| h.placed.len()).sum::<usize>(), 84);
            assert_eq!(start.quick, Some(110));
        }
        if seed == 6 { assert_ne!(start.quick, Some(100)); }
        let runtime = page.entry.enter(10).unwrap();
        assert_eq!(runtime.critter(), start.quick);
        assert!(runtime.spatial().members.contains_key(&runtime.critter().unwrap()));
        if seed == 1 { assert!(runtime.local_food().is_empty()); }
        reopen_play(page, runtime);
    }
}

#[test]
fn a_home_selection_survives_entry_but_not_reprojection() {
    let mut page = Panel::new(Panel::starter(1)).unwrap();
    let entry = &page.entry;
    let range = entry.range.as_ref().unwrap();
    let (&site, home) = range.homes.iter().find(|(site, home)|
        **site != page.site && home.placed.len() > 1).unwrap();
    let chosen = *home.placed.last().unwrap();
    let count = home.residents;
    let hash = page.session.sim.state_hash();
    let second = *home.placed.first().unwrap();
    page.select_site(site);
    assert!(page.entry.enter(10).is_err());
    page.entry.toggle(chosen);
    page.entry.toggle(second);
    let runtime = page.entry.enter(10).unwrap();
    assert_eq!(runtime.critter(), Some(chosen));
    assert_eq!(runtime.deployment(), [chosen, second].into());
    assert_eq!(runtime.sim().played(runtime.save_game().spatial.continuation.unwrap().participant), [chosen]);
    assert_eq!(runtime.played().unwrap().resident_site(), Some(site));
    assert_eq!(page.session.sim.state_hash(), hash);
    let line = &page.entry.range.as_ref().unwrap().lineage;
    assert_eq!(cosmograph::directing::readings::starts::homes(&runtime.sim(), line)[&site].residents, count);
    page.entry.member = Some(u64::MAX);
    assert!(page.entry.enter(10).is_err());
    page.project().unwrap();
    assert_eq!(page.entry.member, None);
    assert_eq!(page.entry.site, None);
    reopen_play(page, runtime);
}

#[test]
fn an_unplaced_home_can_be_watched_without_borrowing_sight_or_creatures() {
    let mut page = Panel::new(Panel::starter(1)).unwrap();
    let start = page.entry.range.as_ref().unwrap();
    let line = start.lineage.clone();
    let site = *start.homes.iter().find(|(_, h)| h.placed.is_empty()).unwrap().0;
    page.select_site(site);
    let runtime = page.entry.enter(10).unwrap();
    assert_eq!(runtime.founding_site(), Some(site));
    assert!(runtime.deployment().is_empty() && runtime.critter().is_none());
    assert!(runtime.view().things.keys().all(|id| runtime.sim().state().population.get(*id).unwrap().lineage == line));
    let offers = runtime.loop_reading().unwrap();
    assert!(!offers.starts.is_empty());
    assert!(offers.starts.iter().all(|s| s.lineage == line && s.site != site && !s.journey));
    reopen_play(page, runtime);
}

fn native(path: &Path) -> Vec<u8> {
    let bytes = std::fs::read(path).unwrap();
    let save = cosmograph_host::save::WorldSave::decode(&bytes).unwrap();
    serde_json::to_vec(&save.native).unwrap()
}
