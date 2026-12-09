// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! SHA-256 of an ignition draw's one block, on the device: the message
//! `isometer_space::draw` hashes for domain `ignite` (seed, the domain's
//! length and bytes, the cell's three coordinates and the tick, each
//! little-endian), 54 bytes padded to 64.

use cubecl::prelude::*;

/// The round constants, uploaded once.
pub(crate) const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

#[cube]
fn rotr(x: u32, n: u32) -> u32 {
    (x >> n) | (x << (32u32 - n))
}

/// The upper word of a coordinate sign-extended to 64 bits.
#[cube]
fn high(x: i32) -> u32 {
    let mut h = 0u32;
    if x < 0i32 {
        h = 0xffff_ffffu32;
    }
    h
}

/// The first byte of the draw's digest: `isometer_space::draw(seed,
/// "ignite", [x, y, z, tick]) & 0xff`.
#[cube]
pub(crate) fn ignition_byte(
    k: &[u32],
    seed_lo: u32,
    seed_hi: u32,
    x: i32,
    y: i32,
    z: i32,
    tick_lo: u32,
    tick_hi: u32,
) -> u32 {
    let mut b = Array::<u32>::new(64usize);
    for i in 0..64usize {
        b[i] = 0u32;
    }
    // Eight little-endian u32 fields at their byte offsets.
    let mut fields = Array::<u32>::new(10usize);
    fields[0] = seed_lo;
    fields[1] = seed_hi;
    fields[2] = 6u32;
    fields[3] = 0u32;
    fields[4] = u32::cast_from(x);
    fields[5] = high(x);
    fields[6] = u32::cast_from(y);
    fields[7] = high(y);
    fields[8] = u32::cast_from(z);
    fields[9] = high(z);
    for f in 0..4usize {
        for j in 0..4usize {
            b[f * 4 + j] = (fields[f] >> (j as u32 * 8u32)) & 255u32;
        }
    }
    b[16] = 0x69u32;
    b[17] = 0x67u32;
    b[18] = 0x6eu32;
    b[19] = 0x69u32;
    b[20] = 0x74u32;
    b[21] = 0x65u32;
    for f in 4..10usize {
        for j in 0..4usize {
            b[22 + (f - 4) * 4 + j] = (fields[f] >> (j as u32 * 8u32)) & 255u32;
        }
    }
    for j in 0..4usize {
        b[46 + j] = (tick_lo >> (j as u32 * 8u32)) & 255u32;
        b[50 + j] = (tick_hi >> (j as u32 * 8u32)) & 255u32;
    }
    b[54] = 0x80u32;
    // 432 bits.
    b[62] = 0x01u32;
    b[63] = 0xb0u32;
    let mut w = Array::<u32>::new(64usize);
    for j in 0..16usize {
        w[j] =
            (b[j * 4] << 24u32) | (b[j * 4 + 1] << 16u32) | (b[j * 4 + 2] << 8u32) | b[j * 4 + 3];
    }
    for j in 16..64usize {
        let s0 = rotr(w[j - 15], 7u32) ^ rotr(w[j - 15], 18u32) ^ (w[j - 15] >> 3u32);
        let s1 = rotr(w[j - 2], 17u32) ^ rotr(w[j - 2], 19u32) ^ (w[j - 2] >> 10u32);
        w[j] = w[j - 16] + s0 + w[j - 7] + s1;
    }
    let mut a = 0x6a09_e667u32;
    let mut bb = 0xbb67_ae85u32;
    let mut c = 0x3c6e_f372u32;
    let mut d = 0xa54f_f53au32;
    let mut e = 0x510e_527fu32;
    let mut f = 0x9b05_688cu32;
    let mut g = 0x1f83_d9abu32;
    let mut h = 0x5be0_cd19u32;
    for j in 0..64usize {
        let s1 = rotr(e, 6u32) ^ rotr(e, 11u32) ^ rotr(e, 25u32);
        let ch = (e & f) ^ ((e ^ 0xffff_ffffu32) & g);
        let t1 = h + s1 + ch + k[j] + w[j];
        let s0 = rotr(a, 2u32) ^ rotr(a, 13u32) ^ rotr(a, 22u32);
        let maj = (a & bb) ^ (a & c) ^ (bb & c);
        let t2 = s0 + maj;
        h = g;
        g = f;
        f = e;
        e = d + t1;
        d = c;
        c = bb;
        bb = a;
        a = t1 + t2;
    }
    ((0x6a09_e667u32 + a) >> 24u32) & 255u32
}
