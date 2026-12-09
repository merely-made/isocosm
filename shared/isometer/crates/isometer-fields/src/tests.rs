// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Each kernel equals its reference bit for bit over drawn windows, and
//! planes dropped mid-run and rebuilt from state carry on equal. Control:
//! one cell changed changes the output on both sides alike.

use super::*;
use isometer_space::cells::{self, HELD, OPEN, SOLID, cell_of};
use isometer_space::draw;

const WATER: u8 = 1;
const SMOKE: u8 = 2;
const WOOD: u8 = 3;
const ROCK: u8 = 4;

fn rules() -> CellRules {
    let mut r = CellRules::inert(WATER);
    r.full[usize::from(WATER)] = 1_000;
    r.full[usize::from(SMOKE)] = 60;
    r.gas[usize::from(SMOKE)] = true;
    r.ignition[usize::from(WOOD)] = Some(50);
    r.burn_heat[usize::from(WOOD)] = 30;
    r
}

fn dn(seed: u64, salt: &str, k: u64, n: u64) -> u64 {
    draw(seed, salt, &[k]) % n.max(1)
}

/// Bricks around the origin, some negative, holding held water, rock,
/// wood, water, smoke and heat.
fn drawn(seed: u64) -> Window {
    let bricks: Vec<[i64; 3]> = (0..6_i64)
        .map(|k| [(k % 3) - 1, k / 3 - 1, i64::from(k == 4)])
        .collect();
    drawn_over(seed, bricks)
}

/// `bricks` holding drawn held water, rock, wood, water, smoke and heat.
fn drawn_over(seed: u64, bricks: Vec<[i64; 3]>) -> Window {
    let mut w = Window::open(bricks);
    for c in 0..w.amount.len() {
        let k = c as u64;
        let y = cell_of(w.bricks[c / BRICK], c % BRICK)[1];
        match dn(seed, "cell", k, 12) {
            0 if y < -4 => {
                w.ground[c] = HELD;
                w.material[c] = WATER;
            },
            1 | 2 => {
                w.ground[c] = SOLID;
                w.material[c] = ROCK;
            },
            3 => {
                w.ground[c] = SOLID;
                w.material[c] = WOOD;
                w.burning[c] = u8::from(dn(seed, "lit", k, 4) == 0);
            },
            4 | 5 => {
                w.fluid[c] = WATER;
                w.amount[c] = 1 + u32::try_from(dn(seed, "water", k, 1_000)).expect("small");
            },
            6 => {
                w.fluid[c] = SMOKE;
                w.amount[c] = 1 + u32::try_from(dn(seed, "smoke", k, 60)).expect("small");
            },
            _ => {},
        }
        w.heat[c] = u8::try_from(dn(seed, "heat", k, 90)).expect("byte");
        w.emit[c] = cells::EMIT_ZERO - 40 + u16::try_from(dn(seed, "emit", k, 80)).expect("small");
    }
    w
}

fn kernels() -> Kernels {
    Kernels::new(cubecl::wgpu::WgpuDevice::default())
}

#[test]
fn each_kernel_equals_its_reference_bit_for_bit() {
    let k = kernels();
    let r = rules();
    let rp = k.rules(&r);
    let mut caught_any = 0;
    for seed in [3_u64, 11, 29] {
        let mut cpu = drawn(seed);
        let mut gpu = k.upload(&cpu);
        for t in 0..12 {
            let tick = 1_000 + t;
            let a = cells::fall(&mut cpu, &r, false);
            assert_eq!(
                k.fall(&mut gpu, &rp, false),
                a,
                "seed {seed} tick {tick}: fall"
            );
            let a = cells::fall(&mut cpu, &r, true);
            assert_eq!(
                k.fall(&mut gpu, &rp, true),
                a,
                "seed {seed} tick {tick}: rise"
            );
            let a = cells::level(&mut cpu, &r, tick);
            assert_eq!(
                k.level(&mut gpu, &rp, tick),
                a,
                "seed {seed} tick {tick}: level"
            );
            let caught = cells::spread(&mut cpu, &r, seed, tick);
            assert_eq!(
                k.spread(&mut gpu, &rp, seed, tick),
                caught,
                "seed {seed} tick {tick}: spread"
            );
            caught_any += caught.len();
            assert!(
                k.download(&gpu) == cpu,
                "seed {seed} tick {tick}: the planes differ"
            );
            // Drop every plane and rebuild it from state halfway.
            if t == 6 {
                gpu = k.upload(&cpu);
            }
        }
    }
    assert!(
        caught_any > 0,
        "nothing caught, so the draw was never compared"
    );
}

#[test]
fn a_cell_changed_changes_both_sides_alike() {
    let k = kernels();
    let r = rules();
    let rp = k.rules(&r);
    let base = drawn(7);
    let open = (0..base.amount.len())
        .find(|c| base.ground[*c] == OPEN && base.amount[*c] == 0)
        .expect("an open cell");
    let mut changed = base.clone();
    changed.fluid[open] = WATER;
    changed.amount[open] = 500;
    let run = |w: &Window| {
        let mut cpu = w.clone();
        let mut gpu = k.upload(w);
        cells::fall(&mut cpu, &r, false);
        k.fall(&mut gpu, &rp, false);
        cells::level(&mut cpu, &r, 5);
        k.level(&mut gpu, &rp, 5);
        (cpu, k.download(&gpu))
    };
    let (a_cpu, a_gpu) = run(&base);
    let (b_cpu, b_gpu) = run(&changed);
    assert!(a_cpu == a_gpu && b_cpu == b_gpu);
    assert!(a_cpu != b_cpu, "the change moved nothing");
}

#[test]
fn the_device_draw_is_the_reference_draw() {
    // The draw itself, over cells either side of zero and ticks past 2^32.
    let k = kernels();
    let r = {
        let mut r = rules();
        r.cooling = 0;
        r
    };
    let rp = k.rules(&r);
    for seed in [1_u64, u64::MAX - 3] {
        let mut w = Window::open(vec![[-1, -1, -1], [0, 0, 0]]);
        for c in 0..w.amount.len() {
            w.ground[c] = SOLID;
            w.material[c] = WOOD;
            w.heat[c] = 50;
        }
        for tick in [0_u64, 1 << 33, u64::MAX - 1] {
            let mut cpu = w.clone();
            let mut gpu = k.upload(&w);
            let a = cells::spread(&mut cpu, &r, seed, tick);
            assert_eq!(
                k.spread(&mut gpu, &rp, seed, tick),
                a,
                "seed {seed} tick {tick}"
            );
            assert!(
                !a.is_empty() && a.len() < w.amount.len(),
                "a draw at chance 32 of 256 catches some, not all"
            );
        }
    }
}

#[test]
#[ignore = "a release measurement: kernel time at the active cell cap"]
fn measure_kernel_time_at_the_active_cell_cap() {
    use std::time::{Duration, Instant};
    let cap = isometer_core::hunk::Settings::default().active_cells as usize;
    let count = (cap / BRICK).max(1);
    let side = (1..=count).find(|n| n * n * n >= count).unwrap_or(count) as i64;
    let bricks: Vec<[i64; 3]> = (0..count as i64)
        .map(|k| {
            [
                k % side - side / 2,
                (k / side) % side - side / 2,
                k / (side * side),
            ]
        })
        .collect();
    let k = kernels();
    let r = rules();
    let rp = k.rules(&r);
    let mut cpu = drawn_over(5, bricks);
    let cells = cpu.amount.len();
    let started = Instant::now();
    let mut gpu = k.upload(&cpu);
    let upload = started.elapsed();
    let ticks = 16_u64;
    let (mut on_cpu, mut on_gpu) = (Duration::ZERO, Duration::ZERO);
    for t in 0..ticks {
        let tick = 1_000 + t;
        let started = Instant::now();
        cells::fall(&mut cpu, &r, false);
        cells::fall(&mut cpu, &r, true);
        cells::level(&mut cpu, &r, tick);
        let a = cells::spread(&mut cpu, &r, 5, tick);
        on_cpu += started.elapsed();
        let started = Instant::now();
        k.fall(&mut gpu, &rp, false);
        k.fall(&mut gpu, &rp, true);
        k.level(&mut gpu, &rp, tick);
        let b = k.spread(&mut gpu, &rp, 5, tick);
        on_gpu += started.elapsed();
        assert_eq!(a, b, "tick {tick}");
    }
    assert!(k.download(&gpu) == cpu, "the planes differ");
    eprintln!(
        "H18 kernels: {cells} cells; upload {upload:?}; a tick's fall, rise, level and spread: device {:?}, CPU reference {:?}",
        on_gpu / ticks as u32,
        on_cpu / ticks as u32,
    );
}
