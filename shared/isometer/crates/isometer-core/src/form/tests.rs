// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::ground::AIR;
use std::collections::BTreeSet;

/// Every name a block answers to.
const SHAPES: [&str; 16] = [
    "lump", "rod", "sheet", "point", "branch", "joint", "tube", "shell", "snout", "jaw", "ear",
    "horn", "wing", "fin", "crest", "pincer",
];

/// Every gene a block reads, with the range it clamps to.
const GENES: [(&str, i32, i32); 36] = [
    ("form:blend", 256, 8192),
    ("form:girth", 1024, 4096),
    ("form:taper", -3584, 3584),
    ("form:belly", 0, 2048),
    ("form:lobes", 0, 6),
    ("form:lobe", 1024, 3072),
    ("form:bend", -4096, 4096),
    ("form:knob", 0, 4096),
    ("form:width", 1024, 4096),
    ("form:thickness", 512, 4096),
    ("form:rib", 0, 4096),
    ("form:bead", 1024, 4096),
    ("form:lens", 0, 4096),
    ("form:forks", 2, 4),
    ("form:spread", 0, 4096),
    ("form:wall", 512, 4096),
    ("form:open", 0, 1),
    ("form:snout.length", 1024, 4096),
    ("form:snout.droop", -2048, 2048),
    ("form:jaw.gape", 0, 4096),
    ("form:jaw.teeth", 0, 8),
    ("form:ear.width", 1024, 4096),
    ("form:ear.point", -4096, 4096),
    ("form:ear.fold", -4096, 4096),
    ("form:horn.segments", 2, 6),
    ("form:horn.curl", -4096, 4096),
    ("form:wing.fingers", 2, 5),
    ("form:wing.sweep", -2048, 2048),
    ("form:fin.sweep", -4096, 4096),
    ("form:crest.spikes", 1, 8),
    ("form:pincer.close", 0, 4096),
    ("form:fin.rays", 0, 6),
    ("form:crest.height", 1024, 4096),
    ("form:crest.lean", -2048, 2048),
    ("form:crest.web", 0, 1),
    ("form:pincer.hook", 0, 4096),
];

fn draw(seed: u64, k: u64, n: u64) -> u64 {
    let mut h = Sha256::new();
    h.update(b"form.tests");
    h.update(seed.to_le_bytes());
    h.update(k.to_le_bytes());
    u64::from_le_bytes(h.finalize()[..8].try_into().unwrap()) % n
}

/// Drawn half-extents, 1 to `most` voxels an axis.
fn half(seed: u64, most: u64) -> [i32; 3] {
    [0, 1, 2].map(|a| 1 + draw(seed, 10 + a, most) as i32)
}

/// A drawn value for every gene, inside its range.
fn genes(seed: u64) -> Vec<(String, i32)> {
    GENES
        .iter()
        .enumerate()
        .map(|(i, (key, lo, hi))| {
            let span = (hi - lo + 1) as u64;
            (
                (*key).to_string(),
                lo + draw(seed, 100 + i as u64, span) as i32,
            )
        })
        .collect()
}

/// The raw fill's solid count, before the largest component is kept.
fn raw(part: &FormPart, half: [i32; 3]) -> usize {
    let size = half.map(|h| 2 * h as u32);
    let set: Vec<(Prim, u8)> = part.prims.iter().map(|(p, _, _)| (*p, 1)).collect();
    hunk::fill(size, &[set], part.blend).solid().count()
}

#[test]
fn every_block_at_its_defaults_fills_one_connected_solid_holding_its_joint_ball() {
    for shape in SHAPES {
        for seed in 0..10 {
            let half = half(seed, 7);
            let part = express(Role::Mass, shape, half, &[], seed);
            assert!(!part.prims.is_empty(), "{shape}");
            let cells = solid(&part, half);
            assert!(!cells.is_empty(), "{shape} {half:?}");
            // Nothing was dropped: the block is connected as written.
            assert_eq!(
                cells.len(),
                raw(&part, half),
                "{shape} {half:?} seed {seed}"
            );
            if matches!(shape, "tube" | "shell") {
                continue;
            }
            // Every voxel centre inside the joint ball is solid.
            let held: BTreeSet<[u32; 3]> = cells.iter().map(|(v, _, _)| *v).collect();
            let j = i64::from(*half.iter().min().unwrap()) * MOTION_SCALE;
            let c = half.map(|h| i64::from(h) * MOTION_SCALE);
            for x in 0..2 * half[0] as u32 {
                for y in 0..2 * half[1] as u32 {
                    for z in 0..2 * half[2] as u32 {
                        let p = [x, y, z].map(|v| i64::from(v) * MOTION_SCALE + MOTION_SCALE / 2);
                        let d2: i128 = (0..3).map(|k| i128::from(p[k] - c[k]).pow(2)).sum();
                        if d2 <= i128::from(j).pow(2) {
                            assert!(held.contains(&[x, y, z]), "{shape} {half:?} at {x},{y},{z}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn drawn_genes_keep_every_block_one_solid_inside_its_box_in_any_primitive_order() {
    for (i, shape) in SHAPES.iter().enumerate() {
        for seed in 0..6 {
            let seed = seed * 16 + i as u64;
            let half = half(seed, 6);
            let part = express(Role::Limb, shape, half, &genes(seed), seed);
            let cells = solid(&part, half);
            assert!(!cells.is_empty(), "{shape} {half:?} seed {seed}");
            for (v, slot, domain) in &cells {
                assert!((0..3).all(|k| v[k] < 2 * half[k] as u32));
                assert!((MATERIAL_BODY..=MATERIAL_EDGE).contains(slot));
                assert!(*domain <= DOMAIN_TRIM);
            }
            let mut turned = part.clone();
            turned.prims.reverse();
            assert!(solid(&turned, half) == cells, "{shape} seed {seed}");
            // As content under a world's material it is canonical.
            let filled = content(&part, half, &|_, _| 5);
            assert!(filled.check(64).is_ok());
            assert_eq!(filled.solid().count(), cells.len());
            assert!(filled.solid().all(|(_, m)| m == 5));
        }
    }
}

#[test]
fn an_unknown_name_reads_as_the_roles_block_and_a_prefix_is_dropped() {
    let half = [5, 3, 2];
    for (role, name) in [
        (Role::Mass, "lump"),
        (Role::Limb, "rod"),
        (Role::Plate, "sheet"),
        (Role::Sensor, "point"),
    ] {
        let named = express(Role::Mass, name, half, &[], 3);
        assert_eq!(express(role, "", half, &[], 3), named);
        assert_eq!(express(role, "part-shape:unheard-of", half, &[], 3), named);
        assert_eq!(
            express(Role::Sensor, &format!("part-shape:{name}"), half, &[], 3),
            named
        );
    }
}

/// Each gene moves the voxels of the block that reads it; a key no block
/// reads moves nothing, and the last of a repeated key is the one read.
#[test]
fn a_gene_moves_the_block_that_reads_it_and_no_other_key_does() {
    let half = [8, 6, 5];
    let cases: [(&str, &str, i32); 35] = [
        ("lump", "form:blend", 8192),
        ("lump", "form:girth", 2048),
        ("rod", "form:taper", -3000),
        ("lump", "form:belly", 2048),
        ("lump", "form:lobes", 4),
        ("rod", "form:bend", 4096),
        ("rod", "form:knob", 4096),
        ("sheet", "form:width", 1024),
        ("sheet", "form:thickness", 1024),
        ("sheet", "form:rib", 4096),
        ("point", "form:bead", 1024),
        ("point", "form:lens", 4096),
        ("branch", "form:forks", 4),
        ("branch", "form:spread", 4096),
        ("tube", "form:wall", 4096),
        ("shell", "form:open", 1),
        ("snout", "form:snout.length", 1024),
        ("snout", "form:snout.droop", 2048),
        ("jaw", "form:jaw.gape", 4096),
        ("jaw", "form:jaw.teeth", 6),
        ("ear", "form:ear.width", 1024),
        ("ear", "form:ear.point", 4096),
        ("ear", "form:ear.fold", 4096),
        ("horn", "form:horn.segments", 6),
        ("horn", "form:horn.curl", -4096),
        ("wing", "form:wing.fingers", 5),
        ("wing", "form:wing.sweep", 2048),
        ("fin", "form:fin.sweep", -4096),
        ("fin", "form:fin.rays", 5),
        ("crest", "form:crest.spikes", 7),
        ("pincer", "form:pincer.close", 4096),
        ("crest", "form:crest.height", 1024),
        ("crest", "form:crest.lean", 2048),
        ("crest", "form:crest.web", 1),
        ("pincer", "form:pincer.hook", 4096),
    ];
    for (shape, key, value) in cases {
        let plain = express(Role::Mass, shape, half, &[], 1);
        let gene = vec![(key.to_string(), value)];
        let moved = express(Role::Mass, shape, half, &gene, 1);
        assert!(solid(&moved, half) != solid(&plain, half), "{shape} {key}");
        // Control: a key the grammar does not read.
        let other = vec![("form:unread".to_string(), value)];
        assert_eq!(
            express(Role::Mass, shape, half, &other, 1),
            plain,
            "{shape}"
        );
        // The last of a repeated key wins.
        let twice = vec![(key.to_string(), 1), (key.to_string(), value)];
        assert_eq!(
            express(Role::Mass, shape, half, &twice, 1),
            moved,
            "{shape} {key}"
        );
    }
    // A lobe's size is read once there are lobes.
    let sized = |lobe: i32| {
        let g = vec![
            ("form:lobes".to_string(), 3),
            ("form:lobe".to_string(), lobe),
        ];
        solid(&express(Role::Mass, "lump", half, &g, 1), half)
    };
    assert!(sized(1024) != sized(3072));
    // A lobed lump's swells take the feature domain, and the seed places
    // them: two seeds differ where one seed agrees with itself.
    let lobed = vec![
        ("form:lobes".to_string(), 5),
        ("form:girth".to_string(), 3072),
    ];
    let a = solid(&express(Role::Mass, "lump", half, &lobed, 1), half);
    assert!(a.iter().any(|(_, _, d)| *d == DOMAIN_FEATURE));
    let differs = (2..10).any(|s| solid(&express(Role::Mass, "lump", half, &lobed, s), half) != a);
    assert!(differs, "no seed moved a lobe");
    assert!(solid(&express(Role::Mass, "lump", half, &lobed, 1), half) == a);
}

#[test]
fn a_tube_and_a_shell_are_hollow_where_their_box_leaves_room() {
    let half = [10, 6, 6];
    let held = |shape: &str, genes: &[(String, i32)]| -> BTreeSet<[u32; 3]> {
        solid(&express(Role::Mass, shape, half, genes, 0), half)
            .into_iter()
            .map(|(v, _, _)| v)
            .collect()
    };
    let tube = held("tube", &[]);
    // The bore runs the whole long axis, and the wall closes around it.
    for x in 0..20 {
        assert!(!tube.contains(&[x, 6, 6]), "bore at {x}");
    }
    for x in 2..18 {
        assert!(
            tube.contains(&[x, 0, 6]) && tube.contains(&[x, 11, 5]),
            "wall at {x}"
        );
        assert!(
            tube.contains(&[x, 6, 0]) && tube.contains(&[x, 5, 11]),
            "wall at {x}"
        );
    }
    let shell = held("shell", &[]);
    assert!(!shell.contains(&[10, 6, 6]) && !shell.contains(&[9, 5, 5]));
    for x in 0..20 {
        // Closed: a walk along the long axis from the centre meets the wall
        // both ways.
        if !(2..18).contains(&x) {
            assert!(
                shell.contains(&[x, 6, 6]) || shell.contains(&[x, 5, 5]),
                "cap at {x}"
            );
        }
    }
    let cup = held("shell", &[("form:open".to_string(), 1)]);
    assert!(cup.iter().all(|v| v[0] < 12), "the far half is left off");
    assert!(cup.len() < shell.len());
    // A tube too slim for a bore fills.
    let slim = solid(&express(Role::Mass, "tube", [4, 1, 1], &[], 0), [4, 1, 1]);
    assert_eq!(slim.len(), 8 * 2 * 2);
}

#[test]
fn a_plates_distance_is_its_triangles_less_half_its_thickness() {
    let s = MOTION_SCALE;
    for seed in 0..40 {
        let pt = |k: u64| [0, 1, 2].map(|a| draw(seed, k * 3 + a, 12 * s as u64) as i64);
        let (t, thick) = ([pt(1), pt(2), pt(3)], draw(seed, 50, 3 * s as u64) as i64);
        let plate = Prim::Plate { p: t, thick };
        let p = pt(4);
        // Brute force: the nearest of a fine barycentric lattice.
        let n = 96i64;
        let mut least = f64::MAX;
        for i in 0..=n {
            for j in 0..=n - i {
                let q = [0, 1, 2]
                    .map(|k| (t[0][k] * (n - i - j) + t[1][k] * i + t[2][k] * j) as f64 / n as f64);
                let d = (0..3)
                    .map(|k| (p[k] as f64 - q[k]).powi(2))
                    .sum::<f64>()
                    .sqrt();
                least = least.min(d);
            }
        }
        let want = least - (thick / 2) as f64;
        let got = plate.distance(p) as f64;
        // The lattice's spacing bounds its error: a longest edge over n.
        let slack = 21.0 * s as f64 / n as f64 + 2.0;
        assert!(
            got <= want + 2.0 && got >= want - slack,
            "seed {seed}: {got} against {want}"
        );
        // On the triangle the distance is half the thickness, inside.
        for corner in t {
            assert_eq!(plate.distance(corner), -(thick / 2));
        }
        // A triangle with no area reads as its edge.
        let flat = Prim::Plate {
            p: [t[0], t[1], t[1]],
            thick,
        };
        let edge = Prim::Cone {
            a: t[0],
            b: t[1],
            ra: thick / 2,
            rb: thick / 2,
        };
        assert!(
            (flat.distance(p) - edge.distance(p)).abs() <= 2,
            "seed {seed}"
        );
    }
}

#[test]
fn an_address_is_shared_exactly_by_parts_whose_scoped_genes_agree() {
    let half = [4, 2, 2];
    let g = vec![
        ("form:girth".to_string(), 3000),
        ("form:taper".to_string(), 500),
    ];
    let a = address(Role::Limb, "part-shape:rod", half, &g, 9);
    let mut swapped = g.clone();
    swapped.reverse();
    assert_eq!(address(Role::Limb, "rod", half, &swapped, 9), a);
    let overridden = vec![
        ("form:girth".to_string(), 1),
        ("form:taper".to_string(), 500),
        ("form:girth".to_string(), 3000),
    ];
    assert_eq!(address(Role::Limb, "rod", half, &overridden, 9), a);
    let mut other = g.clone();
    other[0].1 += 1;
    for changed in [
        address(Role::Mass, "rod", half, &g, 9),
        address(Role::Limb, "horn", half, &g, 9),
        address(Role::Limb, "rod", [4, 2, 3], &g, 9),
        address(Role::Limb, "rod", half, &other, 9),
        address(Role::Limb, "rod", half, &g[..1], 9),
        address(Role::Limb, "rod", half, &g, 10),
    ] {
        assert_ne!(changed, a);
    }
}

/// Every target fills the same voxels: each block over drawn boxes and
/// drawn genes hashes to one pinned digest, and one gene's change moves it.
#[test]
fn drawn_forms_hash_to_the_pinned_digest_on_every_target() {
    /// Pinned 2026-12-10 at `FORM_GRAMMAR_V2`.
    const PINNED: &str = "6d1de50c1110a8c8543829b48e86e5c6b7289624e065a6acf949dcdd83f12821";
    let run = |bump: i32| {
        let mut h = Sha256::new();
        for (i, shape) in SHAPES.iter().enumerate() {
            for seed in 0..4 {
                let seed = 1000 + seed * 16 + i as u64;
                let half = half(seed, 6);
                let mut g = genes(seed);
                g[1].1 -= bump;
                let part = express(Role::Plate, shape, half, &g, seed);
                h.update(
                    content(&part, half, &|slot, domain| slot - 239 + 8 * domain)
                        .volume_ref()
                        .0,
                );
            }
        }
        h.finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let digest = run(0);
    assert_eq!(digest, PINNED, "the form grammar moved: bump its version");
    assert_ne!(run(700), digest);
    assert_ne!(AIR, 1);
}

#[test]
#[ignore = "prints each block's silhouettes for a reading by eye"]
fn show_blocks() {
    let half = [10, 6, 3];
    for shape in SHAPES {
        let part = express(Role::Mass, shape, half, &[], 1);
        let cells = solid(&part, half);
        println!(
            "{shape}: {} prims, {} voxels",
            part.prims.len(),
            cells.len()
        );
        // Looking down the thin axis (z): x across, y up.
        for y in (0..12u32).rev() {
            let row: String = (0..20u32)
                .map(|x| {
                    let hit = cells
                        .iter()
                        .filter(|(v, _, _)| v[0] == x && v[1] == y)
                        .map(|(_, s, d)| (*d, *s))
                        .max();
                    match hit {
                        None => '.',
                        Some((DOMAIN_CORE, _)) => '#',
                        Some((DOMAIN_FEATURE, _)) => 'o',
                        Some(_) => '+',
                    }
                })
                .collect();
            println!("  {row}");
        }
    }
}

#[test]
#[ignore = "a measurement for the hunks plan's Findings: run in release"]
fn measure_fill_time_at_the_size_cap() {
    for half in [[4, 4, 4], [16, 16, 16], [32, 32, 32]] {
        for shape in ["lump", "wing", "tube", "shell"] {
            let part = express(Role::Mass, shape, half, &[], 1);
            let start = std::time::Instant::now();
            let filled = content(&part, half, &|_, _| 5);
            println!(
                "{shape} at {} a side: {} primitives, {} voxels, {:?}",
                2 * half[0],
                part.prims.len(),
                filled.solid().count(),
                start.elapsed()
            );
        }
    }
}
