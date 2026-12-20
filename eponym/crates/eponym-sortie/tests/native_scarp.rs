use eponym_play::{World, WorldIntent};
use eponym_sortie::{scene, sortie::SortieEvent};

#[test]
fn native_scarp_is_the_fall_and_survives_world_replay() {
    let (_, sortie) = scene::played_through();
    let world = sortie.society.world();

    assert_eq!(
        world.intents().iter().filter(|intent| matches!(intent, WorldIntent::MaterialEdit { .. })).count(),
        1,
    );
    assert!(sortie.events.iter().any(|event| matches!(event, SortieEvent::Fell { .. })));

    let restored = World::restore(&world.save().expect("world save encodes"))
        .expect("native material edit replays");
    assert_eq!(restored.ground(), world.ground());
}
