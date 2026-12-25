use super::*;
use crate::family_table::host_net::successor_request_file;

#[test]
fn willing_replica_reuses_its_carrier_and_live_and_offline_players_rejoin() {
    let root = super::handoff();
    let old_dir = root.join("host");
    let live_dir = root.join("live");
    let offline_dir = root.join("offline");
    for folder in [&old_dir, &live_dir, &offline_dir] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let path = root.join("old.family");
    let successor_path = root.join("new.family");
    let (mut table, _) = crate::campaign_store::bench_family_table_at(
        isocosm_native::founding::default_edition(),
        None,
        Some(&path),
    );
    let owner = Arc::new(InMemoryProvider::from_seed([81; 32]));
    let successor = Arc::new(InMemoryProvider::from_seed([82; 32]));
    let live = Arc::new(InMemoryProvider::from_seed([83; 32]));
    let offline = Arc::new(InMemoryProvider::from_seed([84; 32]));
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(|| {});
    let (mut willing, contact) = FamilyGuest::start_with_transfer(
        successor,
        old_dir.clone(),
        Reach::ThisNetwork,
        true,
        Some(successor_path.clone()),
        wake.clone(),
    )
    .unwrap();
    let contact: Contact = read_json(&contact).unwrap();
    let mut old = table
        .host_peers(
            owner,
            old_dir.clone(),
            Some(contact.clone()),
            Reach::ThisNetwork,
            wake.clone(),
        )
        .unwrap();
    let (mut online, online_contact) = FamilyGuest::start(
        live,
        live_dir.clone(),
        Reach::ThisNetwork,
        false,
        wake.clone(),
    )
    .unwrap();
    let (away, away_contact) = FamilyGuest::start(
        offline.clone(),
        offline_dir.clone(),
        Reach::ThisNetwork,
        false,
        wake.clone(),
    )
    .unwrap();
    for file in [&online_contact, &away_contact] {
        std::fs::copy(file, old_dir.join(file.file_name().unwrap())).unwrap();
    }
    let mut old_pumps = Vec::new();
    let mut views = Vec::new();
    let request_path = old_dir.join(successor_request_file(&contact));
    turns(
        &mut table,
        &mut old,
        &mut willing,
        &mut old_pumps,
        &mut views,
        |table, _, _| table.invitation_count() == 3 && request_path.exists(),
    );
    for (folder, file) in [(&live_dir, &online_contact), (&offline_dir, &away_contact)] {
        let name = file
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace(".contact.json", ".invitation.json");
        std::fs::copy(old_dir.join(&name), folder.join(&name)).unwrap();
        std::fs::copy(old_dir.join(CARD_FILE), folder.join(CARD_FILE)).unwrap();
    }
    drop(views);
    away.close();
    let mut online_views = Vec::new();
    turns(
        &mut table,
        &mut old,
        &mut online,
        &mut old_pumps,
        &mut online_views,
        |_, _, views| !views.is_empty(),
    );
    let gm = table.projections().unwrap();
    assert_eq!(
        table.invoke(request(&gm, "vtt.seats-configure")).unwrap(),
        IntentResult::Accepted
    );
    let before = table.sequence();
    old.request_transfer(&contact).unwrap();
    turns(
        &mut table,
        &mut old,
        &mut willing,
        &mut old_pumps,
        &mut Vec::new(),
        |_, guest, _| guest.ready_to_host(),
    );
    let prior: redirect::SuccessorCards = read_json(&old_dir.join(redirect::FILE)).unwrap();
    let card = &prior.last().unwrap().route.successor;
    assert_eq!(card.owner.peer(), willing.local_peer());
    assert_eq!(table.sequence(), before + 1);
    let (mut next, mut host) = willing.become_host(wake.clone()).unwrap();
    assert_eq!(next.sequence(), table.sequence());
    assert_eq!(next.world_save().unwrap(), table.world_save().unwrap());
    assert!(successor_path.is_file());
    assert_eq!(read_json::<Card>(&old_dir.join(CARD_FILE)).unwrap(), *card);

    turns(
        &mut table,
        &mut old,
        &mut online,
        &mut old_pumps,
        &mut online_views,
        |_, _, _| live_dir.join(redirect::FILE).exists(),
    );
    let route: redirect::SuccessorCards = read_json(&live_dir.join(redirect::FILE)).unwrap();
    assert_eq!(route.last(), prior.last());
    let mut next_pumps = Vec::new();
    online_views.clear();
    turns(
        &mut next,
        &mut host,
        &mut online,
        &mut next_pumps,
        &mut online_views,
        |_, _, views| !views.is_empty(),
    );
    assert!(online.replica().is_none());

    std::fs::copy(
        old_dir.join(redirect::FILE),
        offline_dir.join(redirect::FILE),
    )
    .unwrap();
    let (mut returning, _) =
        FamilyGuest::start(offline, offline_dir, Reach::ThisNetwork, false, wake).unwrap();
    let mut returned_views = Vec::new();
    turns(
        &mut next,
        &mut host,
        &mut returning,
        &mut next_pumps,
        &mut returned_views,
        |_, _, views| has_action(views, "vtt.seat-claim"),
    );
    let request = request(&returned_views, "vtt.seat-claim");
    returning.invoke(request);
    turns(
        &mut next,
        &mut host,
        &mut returning,
        &mut next_pumps,
        &mut returned_views,
        |table, _, _| table.sequence() > before + 1,
    );
    assert_eq!(table.sequence(), before + 1);
    assert!(returning.replica().is_none());

    let newcomer = Arc::new(InMemoryProvider::from_seed([85; 32]));
    let (mut newcomer, newcomer_contact) = FamilyGuest::start(
        newcomer,
        old_dir.clone(),
        Reach::ThisNetwork,
        false,
        Arc::new(|| {}),
    )
    .unwrap();
    assert!(newcomer_contact.exists());
    let mut newcomer_views = Vec::new();
    turns(
        &mut next,
        &mut host,
        &mut newcomer,
        &mut next_pumps,
        &mut newcomer_views,
        |_, _, views| !views.is_empty(),
    );
    newcomer.close();
    returning.close();
    online.close();
    host.close();
    old.close();
    drop(next);
    drop(table);
    std::fs::remove_dir_all(root).unwrap();
}
