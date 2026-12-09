//! The catalog is whole (hunks plan H14): every record of both bundled
//! packs is classified once, as editing no matter or with its effects,
//! and every effect of every record, under each of its options,
//! instantiates on a board.

use super::*;
use crate::active_effects::Definitions;
use isocosm_core::lattice::Square;

fn pack(id: &str) -> &'static isocosm_campaign::EditionPack {
    isocosm_campaign::bundled_pack(id).expect("bundled")
}

fn effects(into: &mut BTreeSet<String>, id: &str) {
    for e in Definitions::from_packs([pack(id)])
        .expect("effects")
        .0
        .keys()
    {
        assert!(into.insert(format!("effects/{e}")));
    }
}

/// Every record of the 5e pack: spells, monster actions, items, effects.
fn ids_5e() -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for s in crate::srd_spells() {
        assert!(ids.insert(format!("spells/{}", s.key)));
    }
    for m in crate::srd_bestiary() {
        for a in &m.actions {
            assert!(
                ids.insert(format!("monsters/{}/{}", m.key, a.name)),
                "{} repeats {}",
                m.key,
                a.name
            );
        }
    }
    for i in crate::srd_items() {
        assert!(ids.insert(format!("items/{}", i.key)));
    }
    effects(&mut ids, "5e-srd");
    ids
}

/// Every record of the PF2e pack: creation records, items, effects.
fn ids_pf2e() -> BTreeSet<String> {
    let r = crate::pf2e::records::builtin();
    let mut ids = BTreeSet::new();
    let kinds: [(&str, Vec<&String>); 6] = [
        ("ancestry", r.ancestries.keys().collect()),
        ("heritage", r.heritages.keys().collect()),
        ("background", r.backgrounds.keys().collect()),
        ("class", r.classes.keys().collect()),
        ("feat", r.feats.keys().collect()),
        ("item", r.items.keys().collect()),
    ];
    for (kind, keys) in kinds {
        for k in keys {
            assert!(ids.insert(format!("{kind}/{k}")));
        }
    }
    effects(&mut ids, crate::pf2e::records::PACK);
    ids
}

fn whole(world: &WorldRecords, ids: &BTreeSet<String>) {
    let unread: Vec<&String> = ids.iter().filter(|i| !world.classified(i)).collect();
    assert!(unread.is_empty(), "{}: unread {unread:?}", world.pack);
    let unknown: Vec<&String> = world
        .none
        .iter()
        .chain(world.records.keys())
        .filter(|i| !ids.contains(*i))
        .collect();
    assert!(
        unknown.is_empty(),
        "{}: classifies no such record {unknown:?}",
        world.pack
    );
    assert_eq!(world.none.len() + world.records.len(), ids.len());
}

#[test]
fn every_record_of_both_packs_is_classified_once() {
    let five = WorldRecords::bundled("5e-srd").expect("5e world records");
    let ids = ids_5e();
    assert_eq!(
        ids.len(),
        1400,
        "the 5e pack's record count moved; read the new ones"
    );
    whole(&five, &ids);
    let pf2 = WorldRecords::bundled(crate::pf2e::records::PACK).expect("pf2e world records");
    let ids = ids_pf2e();
    assert_eq!(
        ids.len(),
        241,
        "the PF2e pack's record count moved; read the new ones"
    );
    whole(&pf2, &ids);
    // The classification read the catalog, not a default: both lists hold.
    assert!(five.records.len() >= 60 && pf2.records.len() >= 2);
}

/// Every pack material name a fill, pour or drain uses, mapped to a world
/// key and a voxel id.
pub(super) fn materials(world: &WorldRecords) -> BTreeMap<String, (String, u8)> {
    let mut named = BTreeSet::new();
    for r in world.records.values() {
        for e in &r.effects {
            match &e.template {
                Template::Fill { material, .. }
                | Template::Pour { material, .. }
                | Template::Drain { material, .. } => {
                    named.insert(material.clone());
                },
                _ => {},
            }
        }
    }
    named
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            (
                m.clone(),
                (format!("world:{m}"), 10 + u8::try_from(i).expect("few")),
            )
        })
        .collect()
}

/// A seeded draw below `n` (splitmix64).
pub(super) fn draw(seed: u64, salt: u64, n: u64) -> u64 {
    let mut z = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(salt.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) % n.max(1)
}

pub(super) fn aim(seed: u64) -> Aim {
    let at = |col: i32, row: i32| Spot {
        square: Square { col, row },
        floor: 40,
    };
    let d = |salt: u64| i32::try_from(draw(seed, salt, 5)).expect("small") - 2;
    Aim {
        from: at(0, 0),
        to: at(4 + d(1), 3 + d(2)),
        points: (0..10)
            .map(|k| at(6 + k, 6 + d(3 + u64::try_from(k).expect("small"))))
            .collect(),
        drawn: Some(Shape::Box {
            min: [40, 40, 40],
            max: [48, 44, 48],
        }),
        option: None,
    }
}

pub(super) fn clock() -> Clock {
    Clock {
        tick: 1_000,
        tick_microseconds: 100_000,
        next_sun: None,
        next_daily_preparation: None,
    }
}

#[test]
fn every_effect_instantiates_under_each_option() {
    for (pack, edition) in [
        ("5e-srd", Edition::Srd5e),
        (crate::pf2e::records::PACK, Edition::Pf2e),
    ] {
        let world = WorldRecords::bundled(pack).expect("world records");
        let materials = materials(&world);
        for seed in 0..4 {
            let ctx = Instancing {
                edition,
                lattice: Lattice {
                    origin: [0, 0, 0],
                    cells_per_square: 8 + 8 * u32::try_from(seed % 2).expect("small"),
                },
                clock: clock(),
                materials: &materials,
                units_per_cell: 1_000,
            };
            for id in world.records.keys() {
                let options = world.options(id);
                let runs: Vec<Option<String>> = if options.is_empty() {
                    vec![None]
                } else {
                    options.into_iter().map(Some).collect()
                };
                for option in runs {
                    let aim = Aim {
                        option: option.clone(),
                        ..aim(seed)
                    };
                    let out = world
                        .emit(
                            &Emission {
                                record: id.clone(),
                                damage: 12,
                            },
                            &aim,
                            &ctx,
                        )
                        .unwrap_or_else(|e| panic!("{id} {option:?}: {e}"));
                    assert!(!out.is_empty(), "{id} {option:?}");
                    for e in &out {
                        if let WorldEffect::Edit {
                            expires: Some(t), ..
                        }
                        | WorldEffect::Emit {
                            expires: Some(t), ..
                        } = e
                        {
                            assert!(*t > ctx.clock.tick, "{id}: an effect expires as it lands");
                        }
                    }
                }
            }
            // A record edits nothing listed as none emits nothing.
            let none = world.none.iter().next().expect("some");
            assert!(
                world
                    .emit(
                        &Emission {
                            record: none.clone(),
                            damage: 3
                        },
                        &aim(seed),
                        &ctx
                    )
                    .expect("none")
                    .is_empty()
            );
        }
    }
}
