use std::collections::BTreeSet;
use std::time::Instant;

use isocosm_system::ars::{self, make, records::Catalog, rules};

fn every_book() -> Catalog {
    let mut packs: Vec<_> = isocosm_campaign::bundled().unwrap().iter()
        .filter(|p| p.id() == "ars5" || p.edition().extends.as_deref() == Some("ars5")).collect();
    packs.sort_by_key(|p| (p.id() != "ars5", p.id().to_owned()));
    Catalog::configured(&packs, &BTreeSet::new(), &Default::default()).unwrap()
}

#[test]
fn the_whole_catalog_loads_quickly() {
    isocosm_campaign::bundled().unwrap();
    let start = Instant::now();
    let catalog = every_book();
    let took = start.elapsed();
    eprintln!("Ars catalog with every book loaded in {took:?}");
    let r = &catalog.records;
    assert_eq!(r.houses.len(), 12);
    assert!(r.virtues.len() > 300 && r.flaws.len() > 300);
    assert_eq!(r.templates.len(), 23);
    assert!(r.creatures.len() >= 60 && r.spells.len() >= 360);
    for technique in ["creo", "intellego", "muto", "perdo", "rego"] {
        for form in ["animal", "aquam", "auram", "corpus", "herbam", "ignem", "imaginem", "mentem", "terram", "vim"] {
            assert!(r.spells.iter().any(|s| s.technique == technique && s.form == form), "{technique} {form}");
        }
    }
    assert!(took.as_millis() < 3000, "{took:?}");
}

#[test]
fn every_template_and_creature_becomes_a_sheet() {
    let catalog = every_book();
    let r = &catalog.records;
    for template in &r.templates {
        let sheet = make::template_sheet(r, template, &template.name);
        assert_eq!(sheet.text(&ars::field("type")), Some(template.kind.as_str()), "{}", template.id);
        assert_eq!(sheet.int(&ars::field("str")), template.characteristics.get("str").copied(), "{}", template.id);
        if template.kind == "magus" {
            assert!(sheet.int(&ars::field("parma-magica")).unwrap_or(0) > 0, "{}", template.id);
            assert!(sheet.fields.keys().any(|k| k.starts_with("ars:spell:")), "{}", template.id);
        }
    }
    for creature in &r.creatures {
        let sheet = make::creature_sheet(r, creature, &creature.name);
        assert_eq!(sheet.int(&ars::field("might")), Some(creature.might), "{}", creature.id);
        assert!(!creature.characteristics.is_empty(), "{}", creature.id);
    }
}

#[test]
fn stress_dice_double_and_botch_and_load_becomes_burden() {
    let mut rng = isocosm_core::Rng::new(7);
    let dice: Vec<_> = (0..2000).map(|_| rules::stress_die(&mut rng, 3)).collect();
    assert!(dice.iter().any(|d| d.botch && d.value == 0));
    assert!(dice.iter().any(|d| d.faces[0] == 1 && d.value >= 4 && d.value % 2 == 0));
    assert!(dice.iter().all(|d| !d.botch || d.faces[0] == 10));
    assert_eq!([0, 1, 2, 3, 6, 10, 55].map(rules::burden), [0, 1, 1, 2, 3, 4, 10]);
}
