use std::{fs, path::PathBuf};

use cosmograph::asserted::HistoryLine;
use isocosm_campaign::Arrival;

fn main() {
    let bytes = include_bytes!("../tests/campaign_fixtures/played.chronicle");
    let mut arrival = Arrival::read(bytes).expect("the fixture is a valid chronicle");

    let mut character = arrival.character("mire-01", "Mire of the Ford");
    character.faction = Some("the-vale".into());
    character.place = Some("the-ford".into());

    for event in [
        history("h1", "joined-a-faction", 40, "took the Vale's colours"),
        history(
            "h2",
            "held-the-ford",
            52,
            "held the ford through the winter",
        ),
        history("h4", "was-sung-about", 77, "the Vale still sings about it"),
    ] {
        arrival.record(&event);
    }

    arrival.record_loss(1, 61);

    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("campaign");
    fs::create_dir_all(&out).expect("the fixture directory is writable");
    let file = out.join("returned.chronicle");
    let written = arrival.to_bytes().expect("a chronicle is always encodable");
    fs::write(&file, &written).expect("the fixture is writable");

    println!(
        "wrote {} ({} bytes) - {} as {}, faction {:?}, {} deeds",
        file.display(),
        written.len(),
        character.key,
        character.name,
        character.faction,
        arrival.chronicle().deeds.len(),
    );
}

fn history(id: &str, kind: &str, time: i64, text: &str) -> HistoryLine {
    HistoryLine {
        key: id.into(),
        time,
        kind: kind.into(),
        text: text.into(),
        participants: vec!["the-vale".into()],
        place: Some("the-ford".into()),
        tags: ["war".into()].into(),
    }
}
