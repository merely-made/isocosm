use std::{fs, path::PathBuf};

use isometer_core::{Attachment, BodyDocument, PartId, PartOrigin, VolumeRef, Yaw};
use isometer_mesh::{BodyProfile, Volume, VolumeMap};

fn main() {
    let (body, volumes) = grown();
    let origin = |id: PartId| match id.0 {
        1 => PartOrigin {
            from_species: Some(42),
            from_part: Some(1),
            epoch: 3,
        },
        2 => PartOrigin {
            from_species: Some(11),
            from_part: Some(0),
            epoch: 7,
        },
        _ => PartOrigin::default(),
    };
    let profile =
        BodyProfile::of(&body, &volumes, 7, origin).expect("the fixture body is placeable");
    let bytes = profile.to_bytes().expect("a profile is always encodable");

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    fs::create_dir_all(&path).expect("the fixture directory is writable");
    let file = path.join("critter.body");
    fs::write(&file, &bytes).expect("the fixture is writable");

    println!("wrote {} ({} bytes)", file.display(), bytes.len());
    println!(
        "  species {}, {} parts ({} incorporated), grid {:?} at {:?}",
        profile.species,
        profile.parts.len(),
        profile.parts.iter().filter(|p| p.is_incorporated()).count(),
        profile.size,
        profile.origin,
    );
}

fn grown() -> (BodyDocument, VolumeMap) {
    let mut body = BodyDocument::new(VolumeRef::from_tag(1), [2, 3, 2]);

    body.attach(
        VolumeRef::from_tag(2),
        [1, 1, 3],
        Attachment {
            parent: body.root,
            offset: [3, 0, 0],
            yaw: Yaw::Zero,
        },
        Some(1),
    )
    .expect("the limb attaches");

    body.attach(
        VolumeRef::from_tag(3),
        [2, 1, 1],
        Attachment {
            parent: body.root,
            offset: [0, 4, 0],
            yaw: Yaw::Quarter,
        },
        Some(1),
    )
    .expect("the plate attaches");

    let mut volumes = VolumeMap::default();
    volumes.insert(VolumeRef::from_tag(1), Volume::solid([5, 7, 5], 1));
    volumes.insert(VolumeRef::from_tag(2), Volume::solid([3, 3, 7], 2));
    volumes.insert(VolumeRef::from_tag(3), Volume::solid([5, 3, 3], 3));
    (body, volumes)
}
