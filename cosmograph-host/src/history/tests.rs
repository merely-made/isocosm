use super::*;
use crate::fixtures::fixture;
use cosmograph::Command;

fn capture(world: &World, ticks: u64, tag: u8) -> WorldSave {
    world.advance(ticks).unwrap();
    world.command(Command::Join).unwrap();
    world.put_section("opaque", vec![tag]).unwrap();
    world.save().unwrap()
}

#[test]
fn order_is_binding_and_a_future_is_optional() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("scouts.session");
    let store = History::beside(&file).unwrap();
    let world = fixture().world;
    let first = capture(&world, 1, 1);
    let root = store.record(None, "departure", [first.clone()]).unwrap();
    let second = capture(&world, 2, 2);
    let route = store.record(Some(&root), "forage", [second.clone()]).unwrap();
    store.publish(&route, &file).unwrap();
    assert!(store.publish(&root, &file).is_err());
    let route = Bookmark::read(&file).unwrap();
    assert_eq!(store.export(&route).unwrap(), second);
    let third = capture(&world, 2, 3);
    let future = store.record(Some(&route), "winter", [third]).unwrap();
    let mut wrong = future.clone();
    wrong.path.swap(0, 1);
    assert!(store.export(&wrong).is_err());
    let wrong = Bookmark::new(wrong.path);
    assert!(store.resume(&wrong, Execution::Grouped).is_err());
    let skipped = Bookmark::new(vec![future.path[0].clone(), future.path[2].clone()]);
    assert!(store.export(&skipped).is_err());
    let mut gone = future.path.clone();
    gone[2].blob = Hash::of(b"absent");
    let missing = Bookmark::new(gone);
    assert!(store.resume(&missing, Execution::Grouped).is_err());
    let resume = store
        .resume(&missing.through(2).unwrap(), Execution::Grouped)
        .unwrap();
    assert_eq!(resume.save().unwrap(), second);
    assert_eq!(store.export(&root).unwrap(), first);
    let elsewhere = tempfile::tempdir().unwrap();
    let other = History::beside(&elsewhere.path().join("moved.session")).unwrap();
    assert!(
        other
            .export(&route)
            .unwrap_err()
            .contains("missing history object")
    );
}

#[test]
fn split_revisit_replace_and_remove_keep_the_original_future() {
    let dir = tempfile::tempdir().unwrap();
    let history = History::open(dir.path(), Retention::default()).unwrap();
    let world = fixture().world;
    let opening = capture(&world, 1, 1);
    let middle = capture(&world, 1, 2);
    let end = capture(&world, 1, 3);
    let book = history
        .record(None, "expedition", [opening.clone(), middle.clone(), end.clone()])
        .unwrap();
    let fork = history.at(&book, 0, 0).unwrap();
    let other = history.resume(&fork, Execution::Grouped).unwrap();
    let new = capture(&other, 4, 4);
    let change = history.record(Some(&fork), "other road", [new.clone()]).unwrap();
    assert!(
        history
            .record(Some(&change), "wrong branch", [middle.clone()])
            .is_err()
    );
    assert!(history.split(&book, 0, 9, "past last").is_err());
    assert!(history.split(&book, 0, 2, "empty").is_err());
    let split = history.split(&book, 0, 0, "return").unwrap();
    let split = history.split(&split, 1, 0, "home").unwrap();
    assert_eq!(history.describe(&split).unwrap().len(), 3);
    let replaced = history.replace(&split, 1, &change).unwrap();
    assert_eq!(history.describe(&replaced).unwrap().len(), 2);
    assert!(history.describe(&replaced).unwrap()[1].replaced);
    assert_eq!(history.export(&replaced).unwrap(), new);
    assert_eq!(
        history.export(&history.remove(&split, 1).unwrap()).unwrap(),
        opening
    );
    assert_eq!(history.export(&split.through(2).unwrap()).unwrap(), middle);
    let order = history.arrange(&split, &[0, 2, 1]).unwrap();
    assert_eq!(history.export(&order).unwrap(), middle);
    assert!(history.arrange(&split, &[0, 1, 1]).is_err());
    assert!(history.arrange(&split, &[0, 8]).is_err());
    for path in [book, split] {
        assert_eq!(history.export(&path).unwrap(), end);
    }
}

#[test]
fn the_working_tail_is_bounded_and_the_archive_replays() {
    let dir = tempfile::tempdir().unwrap();
    let world = fixture().world;
    let first = capture(&world, 1, 1);
    capture(&world, 2, 2);
    let save = capture(&world, 1, 3);
    for (ticks, records, expected) in [(1, 100, 2), (100, 1, 1), (0, 0, 0)] {
        let store = History::open(dir.path(), Retention { ticks, records }).unwrap();
        let book = store.record(None, "at camp", [save.clone()]).unwrap();
        let link = store.links(&book).unwrap().pop().unwrap();
        let mut image: Image = store.get(&link.points[0].image).unwrap();
        assert_eq!(image.world.native.entries.len(), expected);
        let portable = store.export(&book).unwrap();
        assert_eq!(portable, save);
        let replay = Session::replay_save(portable.native, Execution::Grouped).unwrap();
        assert_eq!(replay.sim.state_hash(), save.native.state_hash);
        assert!(replay.entries.starts_with(&first.native.entries));
        image.pages[0].blob = Hash::of(b"missing archive");
        let mut damaged = link.clone();
        damaged.points[0].image = store.put(&image).unwrap();
        let broken = store.append(Vec::new(), damaged).unwrap();
        assert!(store.resume(&broken, Execution::Individuals).is_err());
        assert_eq!(store.export(&book).unwrap(), save);
    }
}

#[test]
fn adoption_of_different_time_rules_needs_an_explicit_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let store = History::beside(&dir.path().join("play")).unwrap();
    let first = fixture().world;
    let save = capture(&first, 1, 1);
    let book = store.record(None, "first", [save.clone()]).unwrap();
    let mut changed = Session::load(save.native.clone(), Execution::Grouped).unwrap();
    changed.life_history = cosmograph::history::LifeHistory::Ticks;
    let second = WorldSave {
        native: changed.save(),
        ..save
    };
    assert!(
        store
            .record(Some(&book), "different clock", [second.clone()])
            .is_err()
    );
    let other = store.record(None, "new clock", [second.clone()]).unwrap();
    let path = store.replace(&book, 0, &other).unwrap();
    assert_eq!(store.export(&path).unwrap(), second);
    assert_ne!(store.export(&book).unwrap(), second);
}
