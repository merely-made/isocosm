use super::*;

fn no_files(path: &str) -> Result<Vec<u8>, String> {
    Err(format!("no file {path}"))
}

fn item(template: &str, hand: &str) -> ItemLook {
    ItemLook {
        template: template.to_owned(),
        hand: hand.to_owned(),
        seed: 7,
        ..ItemLook::default()
    }
}

fn look(slot: &str, layer: &str, index: u8, colour: Rgb) -> Look {
    let mut look = Look::default();
    look.layers.insert(slot.to_owned(), layer.to_owned());
    look.palette.insert(index, colour);
    look
}

#[test]
fn every_sprite_a_save_can_hold_is_a_core_class() {
    let library = Library::core();
    for sprite in ["knight", "hero", "scavenger", "traveler", "goblin", "orc", "skeleton", "wolf"] {
        let resolved = library.resolve(sprite, None, &[]).unwrap();
        assert!(resolved.voxels.filled() > 0, "{sprite} draws something");
    }
    assert!(library.resolve("no-such-class", None, &[]).is_err());
}

#[test]
fn a_reskin_reaches_what_the_token_did_not_override() {
    let mut library = Library::core();
    let own = look("hair", "hair:long", 0, [1, 2, 3]);
    let before = library.resolve("hero", Some(&own), &[]).unwrap();

    let reskin = r##"
        [palettes.default]
        colours = ["#000000", "#00ff00"]
        [layers."body:base"]
        fills = [[0, 10, 0, 24, 0, 8, 1]]
    "##;
    library.overlay(reskin, &no_files).unwrap();
    let after = library.resolve("hero", Some(&own), &[]).unwrap();

    assert_ne!(before.key, after.key);
    assert_eq!(after.palette.color(1), [0, 255, 0]);
    assert_eq!(after.voxels.filled(), 10 * 24 * 8, "the reskin's body fills the frame");
    assert_eq!(after.palette.color(0), [1, 2, 3]);
    assert_eq!(library.slot_layer("hero", Some(&own), "hair"), Some("hair:long"));
}

#[test]
fn an_equipped_item_draws_its_bound_layer_over_the_class() {
    let library = Library::core();
    let bare = library.resolve("hero", None, &[]).unwrap();
    let armed = library.resolve("hero", None, &[item("srd5e:longsword", "main")]).unwrap();
    assert!(armed.voxels.filled() > bare.voxels.filled());
    assert_ne!(bare.key, armed.key);
    let plain = library.resolve("hero", None, &[item("srd5e:torch", "main")]).unwrap();
    assert_eq!(plain.key, bare.key);
}

#[test]
fn a_missing_layer_is_an_error_not_a_hatless_token() {
    let library = Library::core();
    let own = look("hair", "hair:none-declared", 0, [0, 0, 0]);
    assert!(library.resolve("hero", Some(&own), &[]).is_err());
    let bald = look("hair", "", 0, [0, 0, 0]);
    assert!(library.resolve("hero", Some(&bald), &[]).is_ok());
}

#[test]
fn a_layer_can_come_from_a_toml_file_or_a_vox() {
    let mut library = Library::core();
    let pack = r#"
        [layers."hair:short"]
        file = "hair.toml"
    "#;
    let read = |path: &str| match path {
        "hair.toml" => Ok(b"fills = [[0, 1, 0, 1, 0, 1, 4]]".to_vec()),
        other => Err(format!("no file {other}")),
    };
    library.overlay(pack, &read).unwrap();
    let bare = library.resolve("hero", Some(&look("hair", "", 0, [9, 9, 9])), &[]).unwrap();
    let filed = library.resolve("hero", Some(&look("hair", "hair:short", 0, [9, 9, 9])), &[]).unwrap();
    assert_eq!(filed.voxels.filled(), bare.voxels.filled() + 8, "one pack cell at double resolution");
    assert_eq!(filed.voxels.get(4, 0, 4), Some(4));

    let not_vox = r#"
        [layers."hair:short"]
        file = "hair.vox"
    "#;
    let garbage = |_: &str| Ok(b"not a vox".to_vec());
    assert!(library.overlay(not_vox, &garbage).is_err());
}

#[test]
fn the_core_packs_vox_layer_loads_and_draws() {
    let library = Library::core();
    let hooded = library.resolve("hero", Some(&look("hair", "hair:hood", 0, [9, 9, 9])), &[]).unwrap();
    let bare = library.resolve("hero", Some(&look("hair", "", 0, [9, 9, 9])), &[]).unwrap();
    assert!(hooded.voxels.filled() > bare.voxels.filled() + 40, "the hood's cloth is drawn");
    assert!(hooded.voxels.iter().any(|(_, _, _, index)| index == 9));
}

#[test]
fn material_make_and_condition_each_change_an_items_look() {
    let library = Library::core();
    let base = item("pf2e:longsword", "main");
    let plain = library.resolve_item(&base).unwrap();
    for (what, varied) in [
        ("material", ItemLook { material: Some("bronze".into()), ..base.clone() }),
        ("make", ItemLook { grade: Some("fine".into()), ..base.clone() }),
        ("condition", ItemLook { condition: Some("worn".into()), ..base.clone() }),
    ] {
        let look = library.resolve_item(&varied).unwrap();
        assert_ne!(look.key, plain.key, "{what} changes the look");
        assert_eq!(look.voxels.filled() > 0, true);
    }
    let unknown = ItemLook { material: Some("no-such-metal".into()), ..base.clone() };
    assert_eq!(library.resolve_item(&unknown).unwrap().key, plain.key);
}

#[test]
fn campaign_summa_appearance_bakes_only_from_the_exact_disclosed_pack() {
    let library = Library::core();
    let bakes = Bakes::default();
    let params = isometer_mesh::bake::BakeParams::default();
    let summa = item("ars5:summa", "other");
    let pack = isocosm_campaign::bundled_pack("ars5-covenants").unwrap();
    let pin = pack.pin();

    assert!(bakes.item_uri(&library, &summa, &params).is_none());
    let uri = bakes.campaign_item_uri(&library, &pin, &summa, &params).unwrap();
    assert!(uri.starts_with("data:image/png;base64,iVBOR"));
    assert_eq!(bakes.campaign_item_uri(&library, &pin, &summa, &params), Some(uri));
    assert!(bakes.item_uri(&library, &summa, &params).is_none(), "rendering leaves the global library alone");

    let stale = isocosm_campaign::PackPin { hash: "0".repeat(64), ..pin.clone() };
    assert!(bakes.campaign_item_uri(&library, &stale, &summa, &params).is_none());
    let stale = isocosm_campaign::PackPin { version: "0".into(), ..pin };
    assert!(bakes.campaign_item_uri(&library, &stale, &summa, &params).is_none());
}

#[test]
fn a_weapon_in_the_off_hand_is_mirrored_and_armour_wears_over_the_body() {
    let library = Library::core();
    let main = library.resolve_item(&item("pf2e:longsword", "main")).unwrap();
    let off = library.resolve_item(&item("pf2e:longsword", "off")).unwrap();
    let max_x = |r: &Resolved| r.voxels.iter().map(|(x, ..)| x).max().unwrap();
    assert!(max_x(&main) > max_x(&off), "the off hand is the other side");
    let bare = library.resolve("hero", None, &[]).unwrap();
    let armoured = library.resolve("hero", None, &[item("pf2e:chain-mail", "body")]).unwrap();
    assert!(armoured.voxels.filled() > bare.voxels.filled());
}

#[test]
fn every_core_class_carries_the_baseline_style() {
    let library = Library::core();
    assert!(library.classes().count() > 0);
    for class in library.classes() {
        assert_eq!(library.style(class), Style::default(), "{class}");
    }
}

#[test]
fn a_class_tag_resolves_and_an_unknown_tag_is_refused() {
    let film = isometer_core::BodyDisplay::NeutralGamma22;
    let mut library = Library::core();
    library
        .overlay(
            "[styles.film]\ndisplay = \"neutral\"\n\
             [classes.wolf]\npalette = \"wolf\"\nstyle = \"film\"\n\
             [classes.moth]\npalette = \"default\"\n",
            &no_files,
        )
        .unwrap();
    assert_eq!(library.style("wolf").display, film);
    assert_eq!(library.style("moth"), Style::default());
    assert_eq!(library.style("griffin"), Style::default());

    let before = library.fingerprint();
    let unknown = library.overlay("[classes.orc]\npalette = \"default\"\nstyle = \"fog\"\n", &no_files);
    assert!(unknown.unwrap_err().contains("undeclared style \"fog\""));
    assert_eq!(library.fingerprint(), before);
    assert_eq!(library.style("orc"), Style::default());
    assert!(library.overlay("[styles.sepia]\ndisplay = \"sepia\"\n", &no_files).is_err());
}

#[test]
fn a_designed_person_is_drawn_in_what_they_chose_and_parts_no_pack_has_are_left_out() {
    let library = Library::core();
    let tags = vec!["look:knight".to_owned()];
    let plain = library.person(&tags, None);
    assert_eq!((plain.sprite.as_str(), &plain.appearance), ("knight", &None));
    let mut chosen = Look::default();
    chosen.layers.insert("hair".into(), "hair:hood".into());
    chosen.layers.insert("tail".into(), "hair:hood".into());
    chosen.layers.insert("body".into(), "body:nothing".into());
    chosen.palette.insert(0, [1, 2, 3]);
    let worn = library.person(&tags, Some(&chosen));
    let kept = worn.appearance.clone().unwrap();
    assert_eq!(kept.layers.keys().collect::<Vec<_>>(), ["hair"]);
    let drawn = |look: &LookInput| library.resolve(&look.sprite, look.appearance.as_ref(), &[]).unwrap().key;
    assert_ne!(drawn(&plain), drawn(&worn));
    assert_eq!(library.person(&["look:nobody".to_owned()], None).sprite, LOOKS[0]);
    assert_eq!(library.looks()[..LOOKS.len()], LOOKS);
    assert!(library.looks().iter().all(|look| !look.starts_with(PROP_CLASS)));
}

#[test]
fn all_core_cuts_reach_the_floor_and_use_real_dyes() {
    let library = Library::core();
    for sprite in LOOKS {
        for name in library.choices("hair") {
            let own = look("hair", name, 1, [13, 41, 22]);
            let made = library.resolve(sprite, Some(&own), &[]).unwrap();
            assert!(made.voxels.iter().any(|(_, y, _, _)| y == 0));
            assert!(made.voxels.iter().all(|(_, _, _, p)| usize::from(p) < made.palette.0.len()), "{sprite}, {name}");
        }
    }
    let person = library.resolve("hero", None, &[]).unwrap();
    let wolf = library.resolve("wolf", None, &[]).unwrap();
    assert_ne!(person.voxels.dz, wolf.voxels.dz);
    let feet = |v: &Voxels| v.iter().filter(|&(_,y,_,_)| y==0).map(|(_,_,z,_)| z).collect::<std::collections::BTreeSet<_>>();
    assert!(feet(&wolf.voxels).len()>feet(&person.voxels).len());
}

#[test]
fn a_suggestion_is_not_a_saved_choice() {
    let library = Library::core();
    let mut person = isocosm_core::table_map::MapPerson {
        suggested_frame: Some("frame:stocky".into()),
        ..Default::default()
    };
    let mut draft = LookDraft::person(&library, &person);
    assert_eq!(draft.input().appearance.unwrap().layers["frame"], "frame:stocky");
    draft.set_layer(&library, "hair", "hair:cap");
    assert!(!draft.chosen().unwrap().layers.contains_key("frame"));
    draft.set_layer(&library, "frame", "frame:slight");
    person.appearance = draft.chosen();
    let mut edited = LookDraft::person(&library, &person);
    assert_eq!(edited.input().appearance.unwrap().layers["frame"], "frame:slight");
    edited.set_layer(&library, "frame", "");
    assert_eq!(edited.input().appearance.unwrap().layers["frame"], "frame:stocky");
    assert_eq!(edited.chosen().unwrap().layers["hair"], "hair:cap");
    person.tags.push("look:wolf".into());
    person.appearance = None;
    let picked = LookDraft::person(&library, &person).input();
    assert_eq!(picked.sprite, "wolf");
    assert_eq!(picked.appearance, None);
}

#[test]
fn founders_wear_editable_reproducible_clothes() {
    let library = Library::core();
    let mut distinct = std::collections::BTreeSet::new();
    for seed in 1..=12 {
        let look = library.founder_clothes(seed);
        assert_eq!(look, library.founder_clothes(seed));
        assert!(!look.palette.contains_key(&0));
        let input = library.person(&[], Some(&look));
        let resolved = library.resolve(&input.sprite, input.appearance.as_ref(), &[]).unwrap();
        distinct.insert(resolved.key);
    }
    assert!(distinct.len() > 1);
}
