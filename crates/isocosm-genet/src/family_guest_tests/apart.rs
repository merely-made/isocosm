use super::*;
use crate::family_table::host_net::HostNet;
use isocosm_core::table_files::{Area, BRING, Bring, FILE_VALUE, FileNotice, SAVE, Save};
use isocosm_core::table_map::{MAP_VALUE, TableMap, corner};
use isocosm_native::founding::{Blank, Land, PackSet};
use isonetry::family_network::{AdmittedRequestPump, reach::any_loopback};

struct Sitting {
    table: FamilyTable,
    host: HostNet,
    guest: FamilyGuest,
    pumps: Vec<AdmittedRequestPump>,
    seen: Vec<VttProjectionView>,
    notes: Vec<String>,
}

impl Sitting {
    fn until(
        &mut self,
        what: &str,
        done: impl Fn(&FamilyTable, &[VttProjectionView], &[String]) -> bool,
    ) {
        let latest = Instant::now() + Duration::from_secs(300);
        let mut deadline = Instant::now() + Duration::from_secs(90);
        let mut heard = self.notes.len();
        loop {
            let (new, _) = self.host.tick(&mut self.table, Arc::new(|| {}));
            self.pumps.extend(new);
            self.pumps
                .retain(|pump| match self.table.pump_admitted_requests(pump, 64) {
                    Ok(_) => true,
                    Err(error) if error.contains("bridge is closed") => false,
                    Err(error) => panic!("{error}"),
                });
            let turn = self.guest.tick();
            self.notes.extend(turn.status);
            if let Some(views) = turn.projections {
                self.seen = views;
            }
            if done(&self.table, &self.seen, &self.notes) {
                return;
            }
            if self.notes.len() > heard {
                heard = self.notes.len();
                deadline = (Instant::now() + Duration::from_secs(90)).min(latest);
            }
            assert!(
                Instant::now() < deadline,
                "{what}: guest heard {:?}, table at {}",
                self.notes,
                self.table.sequence()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn gm(&mut self, intent: &str) {
        let views = self.table.projections().unwrap();
        assert_eq!(
            self.table.invoke(request(&views, intent)).unwrap(),
            IntentResult::Accepted
        );
    }
}

fn said(notes: &[String], words: &str) -> bool {
    notes.iter().any(|note| note.starts_with(words))
}

fn full_refetch_bytes(folder: &std::path::Path) -> usize {
    let saved = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.to_string_lossy().ends_with(".seen.json"))
        .expect("the guest saved what it saw");
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(saved).unwrap()).unwrap();
    let snapshots: usize = saved["snapshots"]
        .as_object()
        .unwrap()
        .values()
        .map(|snapshot| snapshot.to_string().len())
        .sum();
    let cards: usize = saved["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card[1].as_str().unwrap().len())
        .sum();
    snapshots + cards
}

fn sit_down(seed: u8, folder: &std::path::Path, host_reach: Reach, guest_reach: Reach) -> Sitting {
    let table = crate::bench::bench_family_table();
    sit_at(table, seed, folder, host_reach, guest_reach)
}

fn sit_at(
    mut table: FamilyTable,
    seed: u8,
    folder: &std::path::Path,
    host_reach: Reach,
    guest_reach: Reach,
) -> Sitting {
    let owner = Arc::new(InMemoryProvider::from_seed([seed; 32]));
    let player = Arc::new(InMemoryProvider::from_seed([seed + 1; 32]));
    let host = table
        .host_peers(
            owner,
            folder.to_path_buf(),
            None,
            host_reach,
            Arc::new(|| {}),
        )
        .unwrap();
    let (guest, _) = FamilyGuest::start(
        player,
        folder.to_path_buf(),
        guest_reach,
        false,
        Arc::new(|| {}),
    )
    .unwrap();
    Sitting {
        table,
        host,
        guest,
        pumps: Vec::new(),
        seen: Vec::new(),
        notes: Vec::new(),
    }
}

fn play_over(seed: u8, host_reach: Reach, guest_reach: Reach) {
    let folder = handoff();
    let mut sitting = sit_down(seed, &folder, host_reach, guest_reach);
    sitting.until("the map was not shown", |_, views, _| {
        views.iter().any(|view| view.id == isocosm_native::MAP)
    });
    sitting.gm("vtt.seats-configure");
    sitting.until("no seat was offered", |_, views, _| {
        has_action(views, "vtt.seat-claim")
    });
    std::thread::sleep(Duration::from_secs(1));
    let before_bytes = sitting.guest.bytes_moved();
    let before = sitting.table.sequence();
    let claim = request(&sitting.seen, "vtt.seat-claim");
    sitting.guest.invoke(claim);
    sitting.until("the action was not taken", |table, views, _| {
        table.sequence() == before + 1 && has_action(views, "vtt.seat-withdraw")
    });
    let moved = sitting.guest.bytes_moved() - before_bytes;
    let whole = full_refetch_bytes(&folder) as u64;
    println!("a small edit moved {moved} bytes; fetching everything again is at least {whole}");
    assert!(moved < whole);

    sitting.gm("vtt.seat-consent");
    sitting.until("the granted GM view did not open", |_, views, _| {
        has_action(views, "vtt.seat-release") && has_action(views, "vtt.roster-toggle")
    });
    let release = request(&sitting.seen, "vtt.seat-release");
    sitting.guest.invoke(release);
    sitting.until("the withdrawn GM view did not close", |_, views, _| {
        !has_action(views, "vtt.seat-release") && !has_action(views, "vtt.roster-toggle")
    });
    let Sitting {
        host, guest, table, ..
    } = sitting;
    guest.close();
    host.close();
    drop(table);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_table_on_this_network_shows_the_map_takes_an_action_and_follows_the_gm_seat() {
    play_over(101, Reach::ThisNetwork, Reach::ThisNetwork);
}

#[test]
fn a_table_over_a_reticulum_link_shows_the_map_and_takes_an_action() {
    play_over(
        111,
        Reach::Reticulum {
            listen: Some(any_loopback()),
            connect: Vec::new(),
        },
        Reach::Reticulum {
            listen: None,
            connect: Vec::new(),
        },
    );
}

#[test]
fn acts_made_apart_are_kept_withdrawn_or_sent_when_the_host_returns() {
    let folder = handoff();
    let mut sitting = sit_down(121, &folder, Reach::ThisNetwork, Reach::ThisNetwork);
    sitting.gm("vtt.seats-configure");
    sitting.until("no seat was offered", |_, views, _| {
        has_action(views, "vtt.seat-claim")
    });
    let Sitting {
        mut table,
        host,
        guest,
        ..
    } = sitting;
    host.close();
    let owner = Arc::new(InMemoryProvider::from_seed([121; 32]));
    let mut guest = guest;
    let mut seen = Vec::new();
    let wait = |guest: &mut FamilyGuest,
                seen: &mut Vec<VttProjectionView>,
                done: &dyn Fn(&[VttProjectionView]) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(40);
        while !done(seen) {
            if let Some(views) = guest.tick().projections {
                *seen = views;
            }
            assert!(Instant::now() < deadline, "guest showed {seen:?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    wait(&mut guest, &mut seen, &|views| {
        views.iter().any(|view| view.label.ends_with("(last seen)"))
    });
    let claim = request(&seen, "vtt.seat-claim");
    guest.invoke(claim.clone());
    wait(&mut guest, &mut seen, &|views| {
        has_action(views, "waiting.withdraw")
    });
    let withdraw = request(&seen, "waiting.withdraw");
    guest.invoke(withdraw);
    wait(&mut guest, &mut seen, &|views| {
        !has_action(views, "waiting.withdraw")
    });
    guest.invoke(claim);
    wait(&mut guest, &mut seen, &|views| {
        has_action(views, "waiting.withdraw")
    });
    guest.close();

    let player = Arc::new(InMemoryProvider::from_seed([122; 32]));
    let (mut guest, _) = FamilyGuest::start(
        player,
        folder.clone(),
        Reach::ThisNetwork,
        false,
        Arc::new(|| {}),
    )
    .unwrap();
    let mut seen = Vec::new();
    wait(&mut guest, &mut seen, &|views| {
        has_action(views, "waiting.withdraw") && has_action(views, "vtt.seat-claim")
    });
    let before = table.sequence();
    let host = table
        .host_peers(
            owner,
            folder.clone(),
            None,
            Reach::ThisNetwork,
            Arc::new(|| {}),
        )
        .unwrap();
    let mut sitting = Sitting {
        table,
        host,
        guest,
        pumps: Vec::new(),
        seen,
        notes: Vec::new(),
    };
    sitting.until("the waiting act was not sent", |table, views, notes| {
        table.sequence() == before + 1
            && said(notes, "Accepted:")
            && !has_action(views, "waiting.withdraw")
    });
    let Sitting {
        host, guest, table, ..
    } = sitting;
    guest.close();
    host.close();
    drop(table);
    std::fs::remove_dir_all(folder).unwrap();
}

fn yeses(table: &FamilyTable) -> Vec<usize> {
    let game = table.vtt_section().unwrap();
    let game = isocosm_native::native::GameBindings::decode(&game).unwrap();
    game.seats().unwrap().claims.values().map(|claim| claim.yeses.len()).collect()
}

#[test]
fn a_yes_pressed_while_apart_does_not_answer_a_later_claim() {
    let folder = handoff();
    let mut sitting = sit_down(131, &folder, Reach::ThisNetwork, Reach::ThisNetwork);
    sitting.gm("vtt.seats-configure");
    sitting.until("no seat was offered", |_, views, _| {
        has_action(views, "vtt.seat-claim")
    });
    sitting.gm("vtt.seat-release");
    sitting.gm("vtt.seat-claim");
    sitting.until("no yes was asked for", |_, views, _| {
        has_action(views, "vtt.seat-consent")
    });
    let Sitting {
        mut table,
        host,
        mut guest,
        mut seen,
        ..
    } = sitting;
    host.close();
    let deadline = Instant::now() + Duration::from_secs(60);
    while !seen.iter().any(|view| view.label.ends_with("(last seen)")) {
        if let Some(views) = guest.tick().projections {
            seen = views;
        }
        assert!(Instant::now() < deadline, "guest showed {seen:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
    guest.invoke(request(&seen, "vtt.seat-consent"));
    let mut heard = Vec::new();
    while !said(&heard, "Giving your answer needs a live connection") {
        heard.extend(guest.tick().status);
        assert!(Instant::now() < deadline, "guest heard {heard:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
    guest.close();
    for intent in ["vtt.seat-withdraw", "vtt.seat-claim"] {
        let views = table.projections().unwrap();
        assert_eq!(
            table.invoke(request(&views, intent)).unwrap(),
            IntentResult::Accepted
        );
    }

    let player = Arc::new(InMemoryProvider::from_seed([132; 32]));
    let (guest, _) = FamilyGuest::start(
        player,
        folder.clone(),
        Reach::ThisNetwork,
        false,
        Arc::new(|| {}),
    )
    .unwrap();
    let owner = Arc::new(InMemoryProvider::from_seed([131; 32]));
    let host = table
        .host_peers(
            owner,
            folder.clone(),
            None,
            Reach::ThisNetwork,
            Arc::new(|| {}),
        )
        .unwrap();
    let mut sitting = Sitting {
        table,
        host,
        guest,
        pumps: Vec::new(),
        seen: Vec::new(),
        notes: Vec::new(),
    };
    sitting.until("the new claim was not shown", |_, views, _| {
        has_action(views, "vtt.seat-consent")
            && !views.iter().any(|view| view.label.ends_with("(last seen)"))
    });
    let settled = Instant::now() + Duration::from_secs(3);
    sitting.until("the table did not settle", |_, _, _| Instant::now() > settled);
    assert_eq!(yeses(&sitting.table), [0]);
    let Sitting {
        host, guest, table, ..
    } = sitting;
    guest.close();
    host.close();
    drop(table);
    std::fs::remove_dir_all(folder).unwrap();
}

fn noise(side: u8) -> Vec<u8> {
    let mut cells = Vec::new();
    let mut held = 7_u32;
    for x in 0..side {
        for y in 0..side {
            for z in 0..side {
                held = held.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if held >> 31 == 0 {
                    cells.extend([x, y, z, 1 + (held >> 24) as u8 % 90]);
                }
            }
        }
    }
    let chunk = |id: &[u8; 4], own: &[u8], inner: &[u8]| {
        let [a, b] = [own.len(), inner.len()].map(|len| (len as u32).to_le_bytes());
        [&id[..], &a[..], &b[..], own, inner].concat()
    };
    let size = [u32::from(side).to_le_bytes(); 3].concat();
    let count = (cells.len() as u32 / 4).to_le_bytes();
    let models = [
        chunk(b"SIZE", &size, &[]),
        chunk(b"XYZI", &[&count[..], &cells].concat(), &[]),
    ];
    [&b"VOX "[..], &150_u32.to_le_bytes(), &chunk(b"MAIN", &[], &models.concat())].concat()
}

fn notice(views: &[VttProjectionView]) -> Option<FileNotice> {
    let values = views.iter().flat_map(|view| &view.cards).flat_map(|card| &card.values);
    let mut held = values.filter(|value| value.label == FILE_VALUE);
    serde_json::from_str(&held.next()?.value).ok()
}

#[test]
fn large_files_cross_a_link_both_ways() {
    let folder = handoff();
    let blank = Blank {
        living: false,
        name: "Vale".into(),
        seed: 3,
        edition: PackSet::bundled("5e-srd").unwrap(),
        regions: [2, 2],
        land: Land::Flat,
    };
    let table = FamilyTable::create(&blank, &folder.join("vale.cosm")).unwrap();
    let mut sitting = sit_at(table, 141, &folder, Reach::ThisNetwork, Reach::ThisNetwork);
    sitting.until("no seat was offered", |_, views, _| has_action(views, "vtt.seat-claim"));
    let claim = request(&sitting.seen, "vtt.seat-claim");
    sitting.guest.invoke(claim);
    sitting.until("the seat was not claimed", |_, views, _| {
        has_action(views, "vtt.seat-withdraw")
    });
    sitting.gm("vtt.seat-consent");
    sitting.until("the granted GM view did not open", |_, views, _| {
        has_action(views, "vtt.seat-release") && has_action(views, BRING)
    });

    let sends = |sitting: &Sitting, action: &str, payload: Vec<u8>| {
        sitting.guest.invoke(VttActionRequest { payload, ..request(&sitting.seen, action) });
    };
    let bring = |data: String, site: Option<u64>, at: Option<[i64; 3]>| {
        let name = "Noise.vox".into();
        serde_json::to_vec(&Bring { name, data, site, at, ..Bring::default() }).unwrap()
    };
    sends(&sitting, BRING, bring("A".repeat(3_000_000), None, None));
    sitting.until("an impossible file was not refused", |_, _, notes| {
        said(notes, "That is too large to send")
    });
    sends(&sitting, BRING, bring("A".repeat(1_500_000), None, None));
    sitting.until("a damaged file was not refused by the host", |_, _, notes| {
        said(notes, "Not possible")
    });

    let values = sitting.seen.iter().flat_map(|view| &view.cards).flat_map(|card| &card.values);
    let map = values.clone().find(|value| value.label == MAP_VALUE).unwrap();
    let map: TableMap = serde_json::from_str(&map.value).unwrap();
    let side = 32;
    let at = [map.min[0] + 24, map.ceiling, map.min[1] + 24];
    let file = isocosm_core::table_files::pack(&noise(side));
    sends(&sitting, BRING, bring(file, Some(map.site), Some(at)));
    sitting.until("the ground was not placed", |_, views, _| {
        matches!(notice(views), Some(FileNotice::Done { .. }))
    });
    let min = corner(at, [u32::from(side); 3]);
    let area = Area { site: map.site, min, max: min.map(|v| v + i64::from(side)) };
    sends(&sitting, SAVE, serde_json::to_vec(&Save::Map { area }).unwrap());
    sitting.until("the file did not arrive", |_, views, _| {
        matches!(notice(views), Some(FileNotice::Ready { .. }))
    });
    let Some(FileNotice::Ready { data, .. }) = notice(&sitting.seen) else { unreachable!() };
    assert!(data.len() > 300_000, "only {} bytes came back", data.len());
    assert!(!said(&sitting.notes, "That did not work"), "{:?}", sitting.notes);
    let Sitting { host, guest, table, .. } = sitting;
    guest.close();
    host.close();
    drop(table);
    std::fs::remove_dir_all(folder).unwrap();
}
