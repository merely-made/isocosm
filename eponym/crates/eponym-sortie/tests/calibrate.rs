use eponym_sortie::scene;
use eponym_sortie::sortie::SortieEvent;
use eponym_sortie::settled::AUD;

#[test]
#[ignore = "calibration probe, run by hand"]
fn survey_the_marches() {
    for offset in [
        [40, 8],
        [40, -8],
        [-40, 8],
        [-40, -8],
        [8, 40],
        [8, -40],
        [-8, 40],
        [-8, -40],
        [32, 32],
        [32, -32],
        [-32, 32],
        [-32, -32],
        [48, 0],
        [-48, 0],
        [0, 48],
        [0, -48],
    ] {
        let Some((_, sortie)) = scene::surveyed(offset, &scene::WAY_OFFSETS) else {
            println!("offset {offset:?}: no standing site");
            continue;
        };
        let fell = sortie
            .events
            .iter()
            .any(|event| matches!(event, SortieEvent::Fell { who, .. } if *who == AUD));
        let tagged = sortie
            .events
            .iter()
            .any(|event| matches!(event, SortieEvent::TaggedIn { .. }));
        println!(
            "offset {offset:?}: done={} fell={} tagged={} ticks={} wounds={}",
            sortie.done(),
            fell,
            tagged,
            sortie.tick().0 - scene::DEPART.0,
            sortie.wounds.len(),
        );
    }
}
