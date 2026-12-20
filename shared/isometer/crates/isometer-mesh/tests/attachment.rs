use isometer_core::fixtures::walker;
use isometer_core::{Attachment, BodyDocument, PartId, VolumeRef, Yaw};
use isometer_mesh::{Volume, VolumeMap, mesh_body};

fn source() -> VolumeMap {
    let mut map = VolumeMap::new();
    map.insert(VolumeRef::from_tag(1), Volume::solid([3, 3, 3], 1));
    for tag in 2..=u8::MAX {
        map.insert(VolumeRef::from_tag(tag), Volume::solid([2, 2, 2], tag));
    }
    map
}

fn weight(body: &BodyDocument) -> impl Fn(PartId) -> u64 + '_ {
    |id| {
        let h = body.part(id).map_or([0; 3], |p| p.half_extent);
        h.iter().map(|h| 2 * h.unsigned_abs() as u64 + 1).product()
    }
}

fn mass(body: &BodyDocument) -> u64 {
    let w = weight(body);
    body.living().map(|p| w(p.id)).sum()
}

fn eat(body: &mut BodyDocument, tag: u8, offset: [i32; 3], yaw: Yaw) -> PartId {
    let origin = Some(42);
    let attachment = Attachment {
        parent: body.root,
        offset,
        yaw,
    };
    body.attach(VolumeRef::from_tag(tag), [1, 1, 1], attachment, origin)
        .expect("the meal's part lands")
}

#[test]
fn eating_changes_mass_balance_collision_and_geometry() {
    let source = source();
    let mut body = walker();
    let mass_before = mass(&body);
    let centre_before = body.centre_of_mass(weight(&body));
    let collision_before = body.aabb();
    let drawn_before = mesh_body(&body, &source).unwrap();

    eat(&mut body, 40, [12, 0, 0], Yaw::Zero);
    let drawn_after = mesh_body(&body, &source).unwrap();

    assert!(mass(&body) > mass_before, "the body got heavier");
    let centre_after = body.centre_of_mass(weight(&body));
    assert!(
        centre_after[0] > centre_before[0],
        "centre of mass moved toward the new part: {centre_before:?} -> {centre_after:?}"
    );
    assert!(
        body.aabb().extent()[0] > collision_before.extent()[0],
        "the collision box grew"
    );
    assert_eq!(
        drawn_after.placement_count(),
        drawn_before.placement_count() + 1
    );
    assert!(drawn_after.drawn_quads() > drawn_before.drawn_quads());
    let (_, max_before) = drawn_before.bounds().unwrap();
    let (_, max_after) = drawn_after.bounds().unwrap();
    assert!(
        max_after[0] > max_before[0],
        "the drawn body reaches further"
    );
}

#[test]
fn an_eaten_part_still_says_whose_it_was() {
    let mut body = walker();
    let part = eat(&mut body, 40, [9, 0, 0], Yaw::Quarter);

    let mesh = mesh_body(&body, &source()).unwrap();
    let placement = mesh
        .placements
        .iter()
        .find(|p| p.part == part)
        .expect("the new part is placed");
    assert_eq!(placement.yaw, Yaw::Quarter);
    assert_eq!(
        body.part(part).unwrap().origin,
        Some(42),
        "the tag survives"
    );
}

#[test]
fn attaching_remeshes_only_what_is_new() {
    let source = source();
    let mut body = walker();
    let before = mesh_body(&body, &source).unwrap();
    let root_mesh_before = before.mesh_for(VolumeRef::from_tag(1)).cloned();

    eat(&mut body, 40, [6, 0, 0], Yaw::Zero);
    let after = mesh_body(&body, &source).unwrap();

    assert_eq!(
        after.mesh_for(VolumeRef::from_tag(1)).cloned(),
        root_mesh_before,
        "the existing body's geometry is untouched by an attachment"
    );
    assert!(after.mesh_count() >= before.mesh_count());
}

#[test]
fn a_body_grown_over_many_meals_stays_deterministic() {
    let source = source();
    let grow = || {
        let mut body = walker();
        for meal in 0..5 {
            eat(&mut body, 40 + meal as u8, [5 + 3 * meal, 0, 0], Yaw::Zero);
        }
        body
    };

    let (a, b) = (grow(), grow());
    assert_eq!(a, b);
    let (mesh_a, mesh_b) = (
        mesh_body(&a, &source).unwrap(),
        mesh_body(&b, &source).unwrap(),
    );
    assert_eq!(mesh_a.placements, mesh_b.placements);
    assert_eq!(mesh_a.drawn_quads(), mesh_b.drawn_quads());
    assert!(mesh_a.placement_count() > 1, "the fixture actually ate");
}
