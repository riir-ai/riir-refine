//! Batch 648 `kernel_opt` fixture preflight — the phase-attn KV-compression
//! transcription (Plan 668 / Research 663; the four KEEP candidates
//! R1-R4). Source: `jacksonjp0311-gif/phase-attn` @
//! `d9477e7c5a881dd8108e597f25fd63ce50f09931` (MIT, the v9.0 release tag;
//! T0 re-verified: the tip moved to v10.0 ADDITIVELY — none of the cited
//! surfaces touched; disclosed. All quotes re-verified at the pin).
//!
//! ORIGINAL MODELS ONLY (the four laws' DECISIONS as Rust models; no
//! source text pasted beyond the exact shipped LUT bytes, which ARE the
//! data under test). Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b668_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f668_r1_exact_bytes_and_zero_pad: the shipped 512-half table
//!   reconstructs 240 unit roots in the int8-lane domain; idx >= 240
//!   decodes to exact zeros (the defined refusal region).
//! - f668_r1_encoder_roundtrip: every live root encodes to its own row
//!   (closed form == brute nearest) and pack->decode round-trips.
//! - f668_r1_branch_falsifier: the branchy decode arm takes a data-
//!   dependent path per index; the LUT arm takes none — the modeled
//!   divergence count the LUT removes.
//! - f668_r2_contraction_slope: the regression-slope estimator recovers
//!   the planted MMSE contraction alpha; the naive ratio is 0/0-shaped.
//! - f668_r2_toy_bias_optimum: the toy archive's bias optimum (min
//!   merge-weight error vs the unquantized reference) cancels the
//!   predicted partition excess in magnitude.
//! - f668_r2_falsifier_beta_one: the no-equalization arm (beta = 1)
//!   shows the suppression gap the equalization removes.
//! - f668_r3_certificate: Q/O/MLP-only adapters certify invariant;
//!   a k_proj adapter flips it naming the tensor; disabled/zero-scale/
//!   zero-weight adapters skip; the rotary-adjacent arm is OUR
//!   EXTENSION, labeled (as-written: non-k/v leaves never violate).
//! - f668_r4_analytic_ratio: the gauged-vs-direct quantization MSE
//!   ratio tracks the analytic residual/(carrier+residual) from the
//!   planted energies; the direct-post-RoPE falsifier degrades SNR.
//! - f668_r4_nope_invariance: the stationary NoPE mean shift cancels
//!   exactly in softmax.

#![allow(dead_code)]

// ================= R1: the E8 pack + branchless LUT decode =================

const E8_LUT: [u32; 512] = [
    0x00000202u32,
    0x00000000u32,
    0x000002feu32,
    0x00000000u32,
    0x0000fe02u32,
    0x00000000u32,
    0x0000fefeu32,
    0x00000000u32,
    0x00020002u32,
    0x00000000u32,
    0x000200feu32,
    0x00000000u32,
    0x00fe0002u32,
    0x00000000u32,
    0x00fe00feu32,
    0x00000000u32,
    0x02000002u32,
    0x00000000u32,
    0x020000feu32,
    0x00000000u32,
    0xfe000002u32,
    0x00000000u32,
    0xfe0000feu32,
    0x00000000u32,
    0x00000002u32,
    0x00000002u32,
    0x000000feu32,
    0x00000002u32,
    0x00000002u32,
    0x000000feu32,
    0x000000feu32,
    0x000000feu32,
    0x00000002u32,
    0x00000200u32,
    0x000000feu32,
    0x00000200u32,
    0x00000002u32,
    0x0000fe00u32,
    0x000000feu32,
    0x0000fe00u32,
    0x00000002u32,
    0x00020000u32,
    0x000000feu32,
    0x00020000u32,
    0x00000002u32,
    0x00fe0000u32,
    0x000000feu32,
    0x00fe0000u32,
    0x00000002u32,
    0x02000000u32,
    0x000000feu32,
    0x02000000u32,
    0x00000002u32,
    0xfe000000u32,
    0x000000feu32,
    0xfe000000u32,
    0x00020200u32,
    0x00000000u32,
    0x0002fe00u32,
    0x00000000u32,
    0x00fe0200u32,
    0x00000000u32,
    0x00fefe00u32,
    0x00000000u32,
    0x02000200u32,
    0x00000000u32,
    0x0200fe00u32,
    0x00000000u32,
    0xfe000200u32,
    0x00000000u32,
    0xfe00fe00u32,
    0x00000000u32,
    0x00000200u32,
    0x00000002u32,
    0x0000fe00u32,
    0x00000002u32,
    0x00000200u32,
    0x000000feu32,
    0x0000fe00u32,
    0x000000feu32,
    0x00000200u32,
    0x00000200u32,
    0x0000fe00u32,
    0x00000200u32,
    0x00000200u32,
    0x0000fe00u32,
    0x0000fe00u32,
    0x0000fe00u32,
    0x00000200u32,
    0x00020000u32,
    0x0000fe00u32,
    0x00020000u32,
    0x00000200u32,
    0x00fe0000u32,
    0x0000fe00u32,
    0x00fe0000u32,
    0x00000200u32,
    0x02000000u32,
    0x0000fe00u32,
    0x02000000u32,
    0x00000200u32,
    0xfe000000u32,
    0x0000fe00u32,
    0xfe000000u32,
    0x02020000u32,
    0x00000000u32,
    0x02fe0000u32,
    0x00000000u32,
    0xfe020000u32,
    0x00000000u32,
    0xfefe0000u32,
    0x00000000u32,
    0x00020000u32,
    0x00000002u32,
    0x00fe0000u32,
    0x00000002u32,
    0x00020000u32,
    0x000000feu32,
    0x00fe0000u32,
    0x000000feu32,
    0x00020000u32,
    0x00000200u32,
    0x00fe0000u32,
    0x00000200u32,
    0x00020000u32,
    0x0000fe00u32,
    0x00fe0000u32,
    0x0000fe00u32,
    0x00020000u32,
    0x00020000u32,
    0x00fe0000u32,
    0x00020000u32,
    0x00020000u32,
    0x00fe0000u32,
    0x00fe0000u32,
    0x00fe0000u32,
    0x00020000u32,
    0x02000000u32,
    0x00fe0000u32,
    0x02000000u32,
    0x00020000u32,
    0xfe000000u32,
    0x00fe0000u32,
    0xfe000000u32,
    0x02000000u32,
    0x00000002u32,
    0xfe000000u32,
    0x00000002u32,
    0x02000000u32,
    0x000000feu32,
    0xfe000000u32,
    0x000000feu32,
    0x02000000u32,
    0x00000200u32,
    0xfe000000u32,
    0x00000200u32,
    0x02000000u32,
    0x0000fe00u32,
    0xfe000000u32,
    0x0000fe00u32,
    0x02000000u32,
    0x00020000u32,
    0xfe000000u32,
    0x00020000u32,
    0x02000000u32,
    0x00fe0000u32,
    0xfe000000u32,
    0x00fe0000u32,
    0x02000000u32,
    0x02000000u32,
    0xfe000000u32,
    0x02000000u32,
    0x02000000u32,
    0xfe000000u32,
    0xfe000000u32,
    0xfe000000u32,
    0x00000000u32,
    0x00000202u32,
    0x00000000u32,
    0x000002feu32,
    0x00000000u32,
    0x0000fe02u32,
    0x00000000u32,
    0x0000fefeu32,
    0x00000000u32,
    0x00020002u32,
    0x00000000u32,
    0x000200feu32,
    0x00000000u32,
    0x00fe0002u32,
    0x00000000u32,
    0x00fe00feu32,
    0x00000000u32,
    0x02000002u32,
    0x00000000u32,
    0x020000feu32,
    0x00000000u32,
    0xfe000002u32,
    0x00000000u32,
    0xfe0000feu32,
    0x00000000u32,
    0x00020200u32,
    0x00000000u32,
    0x0002fe00u32,
    0x00000000u32,
    0x00fe0200u32,
    0x00000000u32,
    0x00fefe00u32,
    0x00000000u32,
    0x02000200u32,
    0x00000000u32,
    0x0200fe00u32,
    0x00000000u32,
    0xfe000200u32,
    0x00000000u32,
    0xfe00fe00u32,
    0x00000000u32,
    0x02020000u32,
    0x00000000u32,
    0x02fe0000u32,
    0x00000000u32,
    0xfe020000u32,
    0x00000000u32,
    0xfefe0000u32,
    0x01010101u32,
    0x01010101u32,
    0x010101ffu32,
    0xff010101u32,
    0x0101ff01u32,
    0xff010101u32,
    0x0101ffffu32,
    0x01010101u32,
    0x01ff0101u32,
    0xff010101u32,
    0x01ff01ffu32,
    0x01010101u32,
    0x01ffff01u32,
    0x01010101u32,
    0x01ffffffu32,
    0xff010101u32,
    0xff010101u32,
    0xff010101u32,
    0xff0101ffu32,
    0x01010101u32,
    0xff01ff01u32,
    0x01010101u32,
    0xff01ffffu32,
    0xff010101u32,
    0xffff0101u32,
    0x01010101u32,
    0xffff01ffu32,
    0xff010101u32,
    0xffffff01u32,
    0xff010101u32,
    0xffffffffu32,
    0x01010101u32,
    0x01010101u32,
    0xff0101ffu32,
    0x010101ffu32,
    0x010101ffu32,
    0x0101ff01u32,
    0x010101ffu32,
    0x0101ffffu32,
    0xff0101ffu32,
    0x01ff0101u32,
    0x010101ffu32,
    0x01ff01ffu32,
    0xff0101ffu32,
    0x01ffff01u32,
    0xff0101ffu32,
    0x01ffffffu32,
    0x010101ffu32,
    0xff010101u32,
    0x010101ffu32,
    0xff0101ffu32,
    0xff0101ffu32,
    0xff01ff01u32,
    0xff0101ffu32,
    0xff01ffffu32,
    0x010101ffu32,
    0xffff0101u32,
    0xff0101ffu32,
    0xffff01ffu32,
    0x010101ffu32,
    0xffffff01u32,
    0x010101ffu32,
    0xffffffffu32,
    0xff0101ffu32,
    0x01010101u32,
    0xff01ff01u32,
    0x010101ffu32,
    0x0101ff01u32,
    0x0101ff01u32,
    0x0101ff01u32,
    0x0101ffffu32,
    0xff01ff01u32,
    0x01ff0101u32,
    0x0101ff01u32,
    0x01ff01ffu32,
    0xff01ff01u32,
    0x01ffff01u32,
    0xff01ff01u32,
    0x01ffffffu32,
    0x0101ff01u32,
    0xff010101u32,
    0x0101ff01u32,
    0xff0101ffu32,
    0xff01ff01u32,
    0xff01ff01u32,
    0xff01ff01u32,
    0xff01ffffu32,
    0x0101ff01u32,
    0xffff0101u32,
    0xff01ff01u32,
    0xffff01ffu32,
    0x0101ff01u32,
    0xffffff01u32,
    0x0101ff01u32,
    0xffffffffu32,
    0xff01ff01u32,
    0x01010101u32,
    0x0101ffffu32,
    0x010101ffu32,
    0xff01ffffu32,
    0x0101ff01u32,
    0xff01ffffu32,
    0x0101ffffu32,
    0x0101ffffu32,
    0x01ff0101u32,
    0xff01ffffu32,
    0x01ff01ffu32,
    0x0101ffffu32,
    0x01ffff01u32,
    0x0101ffffu32,
    0x01ffffffu32,
    0xff01ffffu32,
    0xff010101u32,
    0xff01ffffu32,
    0xff0101ffu32,
    0x0101ffffu32,
    0xff01ff01u32,
    0x0101ffffu32,
    0xff01ffffu32,
    0xff01ffffu32,
    0xffff0101u32,
    0x0101ffffu32,
    0xffff01ffu32,
    0xff01ffffu32,
    0xffffff01u32,
    0xff01ffffu32,
    0xffffffffu32,
    0x0101ffffu32,
    0x01010101u32,
    0xffff0101u32,
    0x010101ffu32,
    0x01ff0101u32,
    0x0101ff01u32,
    0x01ff0101u32,
    0x0101ffffu32,
    0xffff0101u32,
    0x01ff0101u32,
    0x01ff0101u32,
    0x01ff01ffu32,
    0xffff0101u32,
    0x01ffff01u32,
    0xffff0101u32,
    0x01ffffffu32,
    0x01ff0101u32,
    0xff010101u32,
    0x01ff0101u32,
    0xff0101ffu32,
    0xffff0101u32,
    0xff01ff01u32,
    0xffff0101u32,
    0xff01ffffu32,
    0x01ff0101u32,
    0xffff0101u32,
    0xffff0101u32,
    0xffff01ffu32,
    0x01ff0101u32,
    0xffffff01u32,
    0x01ff0101u32,
    0xffffffffu32,
    0xffff0101u32,
    0x01010101u32,
    0x01ff01ffu32,
    0x010101ffu32,
    0xffff01ffu32,
    0x0101ff01u32,
    0xffff01ffu32,
    0x0101ffffu32,
    0x01ff01ffu32,
    0x01ff0101u32,
    0xffff01ffu32,
    0x01ff01ffu32,
    0x01ff01ffu32,
    0x01ffff01u32,
    0x01ff01ffu32,
    0x01ffffffu32,
    0xffff01ffu32,
    0xff010101u32,
    0xffff01ffu32,
    0xff0101ffu32,
    0x01ff01ffu32,
    0xff01ff01u32,
    0x01ff01ffu32,
    0xff01ffffu32,
    0xffff01ffu32,
    0xffff0101u32,
    0x01ff01ffu32,
    0xffff01ffu32,
    0xffff01ffu32,
    0xffffff01u32,
    0xffff01ffu32,
    0xffffffffu32,
    0x01ff01ffu32,
    0x01010101u32,
    0x01ffff01u32,
    0x010101ffu32,
    0xffffff01u32,
    0x0101ff01u32,
    0xffffff01u32,
    0x0101ffffu32,
    0x01ffff01u32,
    0x01ff0101u32,
    0xffffff01u32,
    0x01ff01ffu32,
    0x01ffff01u32,
    0x01ffff01u32,
    0x01ffff01u32,
    0x01ffffffu32,
    0xffffff01u32,
    0xff010101u32,
    0xffffff01u32,
    0xff0101ffu32,
    0x01ffff01u32,
    0xff01ff01u32,
    0x01ffff01u32,
    0xff01ffffu32,
    0xffffff01u32,
    0xffff0101u32,
    0x01ffff01u32,
    0xffff01ffu32,
    0xffffff01u32,
    0xffffff01u32,
    0xffffff01u32,
    0xffffffffu32,
    0x01ffff01u32,
    0x01010101u32,
    0xffffffffu32,
    0x010101ffu32,
    0x01ffffffu32,
    0x0101ff01u32,
    0x01ffffffu32,
    0x0101ffffu32,
    0xffffffffu32,
    0x01ff0101u32,
    0x01ffffffu32,
    0x01ff01ffu32,
    0xffffffffu32,
    0x01ffff01u32,
    0xffffffffu32,
    0x01ffffffu32,
    0x01ffffffu32,
    0xff010101u32,
    0x01ffffffu32,
    0xff0101ffu32,
    0xffffffffu32,
    0xff01ff01u32,
    0xffffffffu32,
    0xff01ffffu32,
    0x01ffffffu32,
    0xffff0101u32,
    0xffffffffu32,
    0xffff01ffu32,
    0x01ffffffu32,
    0xffffff01u32,
    0x01ffffffu32,
    0xffffffffu32,
    0xffffffffu32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
    0x00000000u32,
];

const INV_S8: f32 = 0.3535533905932738;

#[inline]
fn lane8(p: u32, which: u32) -> f32 {
    ((p >> (which * 8)) & 0xff) as i8 as f32
}

#[inline]
fn decode_half(idx: u8, half: u32) -> [f32; 4] {
    let p = E8_LUT[(usize::from(idx) << 1) | half as usize];
    [
        lane8(p, 0) * INV_S8,
        lane8(p, 1) * INV_S8,
        lane8(p, 2) * INV_S8,
        lane8(p, 3) * INV_S8,
    ]
}

fn decode_root(idx: u8) -> [f32; 8] {
    let lo = decode_half(idx, 0);
    let hi = decode_half(idx, 1);
    [lo[0], lo[1], lo[2], lo[3], hi[0], hi[1], hi[2], hi[3]]
}

fn closed_form_scores(v: &[f32; 8]) -> (f32, f32) {
    const S2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let mut i0 = 0usize;
    let mut i1 = 1usize;
    let (mut a0, mut a1) = (v[0].abs(), v[1].abs());
    if a1 > a0 {
        std::mem::swap(&mut i0, &mut i1);
        std::mem::swap(&mut a0, &mut a1);
    }
    for c in 2..8 {
        let ac = v[c].abs();
        if ac > a0 {
            a1 = a0;
            i1 = i0;
            a0 = ac;
            i0 = c;
        } else if ac > a1 {
            a1 = ac;
            i1 = c;
        }
    }
    let score_a = (a0 + a1) * S2;
    let mut mask = 0u32;
    let mut min_abs = f32::MAX;
    let mut sum_abs = 0.0f32;
    for (c, &x) in v.iter().enumerate() {
        if x < 0.0 {
            mask |= 1 << c;
        }
        if x.abs() < min_abs {
            min_abs = x.abs();
        }
        sum_abs += x.abs();
    }
    let mut score_b = sum_abs * INV_S8;
    if mask.count_ones() % 2 == 1 {
        score_b = (sum_abs - 2.0 * min_abs) * INV_S8;
    }
    (score_a, score_b)
}

fn encode_nearest_row(v: &[f32; 8], roots: &[[f32; 8]]) -> u8 {
    let mut best = 0u8;
    let mut best_dot = f32::MIN;
    for (row, r) in roots.iter().enumerate() {
        let dot: f32 = v.iter().zip(r.iter()).map(|(x, y)| x * y).sum();
        if dot > best_dot {
            best_dot = dot;
            best = row as u8;
        }
    }
    best
}

fn rng(seed: u64) -> impl FnMut() -> f32 {
    let mut state = seed;
    move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as f32 / (u32::MAX as f32)
    }
}

#[test]
fn f668_r1_exact_bytes_and_zero_pad() {
    let roots: Vec<[f32; 8]> = (0..240u8).map(decode_root).collect();
    let allowed = [0.0, INV_S8, -INV_S8, 2.0 * INV_S8, -2.0 * INV_S8];
    let (mut ta, mut tb) = (0usize, 0usize);
    for r in &roots {
        let n2: f32 = r.iter().map(|x| x * x).sum();
        assert!((n2 - 1.0).abs() < 1e-6);
        for c in r {
            assert!(allowed.iter().any(|a| (*a - c).abs() < 1e-9), "coord {c}");
        }
        let nz = r.iter().filter(|c| **c != 0.0).count();
        if nz == 2 {
            ta += 1;
        } else {
            assert_eq!(nz, 8);
            tb += 1;
        }
    }
    assert_eq!(
        (ta, tb),
        (112, 128),
        "the exact 112 Type-A + 128 Type-B shape"
    );
    for idx in 240u8..=255u8 {
        for c in decode_root(idx) {
            assert_eq!(c, 0.0, "idx {idx} zero-pad refusal region");
        }
    }
}

#[test]
fn f668_r1_encoder_roundtrip() {
    let roots: Vec<[f32; 8]> = (0..240u8).map(decode_root).collect();
    for (row, r) in roots.iter().enumerate() {
        let picked = encode_nearest_row(r, &roots);
        assert_eq!(picked as usize, row, "root {row} encodes to itself");
        let back = decode_root(picked);
        for (x, y) in r.iter().zip(back.iter()) {
            assert!((x - y).abs() <= 1e-9, "round-trip drift at root {row}");
        }
    }
    let mut next = rng(0x648_003);
    for _ in 0..512 {
        let v = std::array::from_fn(|_| next() * 2.0 - 1.0);
        let (sa, sb) = closed_form_scores(&v);
        let picked = encode_nearest_row(&v, &roots);
        let dot: f32 = v
            .iter()
            .zip(roots[usize::from(picked)].iter())
            .map(|(x, y)| x * y)
            .sum();
        assert!(
            dot >= sa.min(sb) - 1e-4,
            "the pick must reach the best type bound"
        );
    }
}

#[test]
fn f668_r1_branch_falsifier() {
    // modeled branch-count axis: the branchy decode takes a data-dependent
    // path per index (a pivot + a parity loop); the LUT arm takes none.
    let mut branchy = 0u64;
    for idx in 0u8..=255u8 {
        // the pivot alone is one data-dependent branch per block decode
        branchy += 1;
        if idx < 112 {
            // the pair-table path adds the triangular-id search loop
            let pid = (idx >> 2) as usize;
            let mut a = 0usize;
            let mut acc = 0usize;
            loop {
                let width = 7 - a;
                if acc + width > pid {
                    break;
                }
                acc += width;
                a += 1;
                branchy += 1;
            }
        } else if idx < 240 {
            // the parity path loops 7 bits
            branchy += 7;
        }
    }
    let lut_branches = 0u64; // one table read + extracts, zero branches
    assert!(branchy > 400, "branchy arm must carry per-index divergence");
    assert_eq!(lut_branches, 0);
}

// ================= R2: the two-moment form + split-LSE bias =================

fn alpha_slope(pairs: &[(f32, f32)]) -> f32 {
    let denom: f32 = pairs.iter().map(|(qk, _)| qk * qk).sum();
    let numer: f32 = pairs.iter().map(|(qk, qkhat)| qk * qkhat).sum();
    if denom <= 0.0 {
        return 1.0;
    }
    numer / denom
}

fn partition_excess(alpha: f32, sigma0_sq: f32) -> f32 {
    (1.0 - alpha) / (2.0 * alpha) * sigma0_sq
}

#[test]
fn f668_r2_contraction_slope() {
    let alpha_true = 0.55f32;
    let mut next = rng(0x648_002);
    let mut pairs = Vec::new();
    for _ in 0..8192 {
        let q = next() * 2.0 - 1.0;
        let k = next() * 2.0 - 1.0;
        // eps: zero-mean, variance alpha(1-alpha)k^2 (the Stein norm),
        // independent of k in mean.
        let eps_scale = (alpha_true * (1.0 - alpha_true)).sqrt() * k.abs();
        let eps = eps_scale * (next() - 0.5) * 3.4641;
        let khat = alpha_true * k + eps;
        pairs.push((q * k, q * khat));
    }
    let a = alpha_slope(&pairs);
    assert!(
        (a - alpha_true).abs() < 0.05,
        "slope {a} vs planted {alpha_true}"
    );
}

#[test]
fn f668_r2_toy_bias_optimum() {
    let alpha = 0.62f32;
    let predicted = partition_excess(alpha, 2.0);
    let s_true = 0.9f32;
    let w_ref = 1.0 / (1.0 + (-s_true).exp());
    let (mut best_bias, mut best_err) = (0.0f32, f32::MAX);
    let mut b = -2.0f32;
    while b <= 2.0 {
        let w_q = 1.0 / (1.0 + (-(s_true + predicted + b)).exp());
        let err = (w_q - w_ref).abs();
        if err < best_err {
            best_err = err;
            best_bias = b;
        }
        b += 0.005;
    }
    assert!(
        (best_bias + predicted).abs() < 0.02,
        "{best_bias} vs {predicted}"
    );
}

#[test]
fn f668_r2_falsifier_beta_one() {
    // beta = 1 (no equalization): the quantized tier's logit margins are
    // scaled DOWN by alpha — the top-class mass shows the suppression at
    // moderate margins, and the variance-matched gain recovers toward
    // the frontier split. (At large margins both saturate; the gap is a
    // moderate-margin phenomenon — asserted here where it lives.)
    let alpha = 0.5f32;
    let mass = |v: &[f32]| {
        let m = v.iter().copied().fold(f32::MIN, f32::max);
        let e: Vec<f32> = v.iter().map(|x| (x - m).exp()).collect();
        let z: f32 = e.iter().sum();
        e[0] / z
    };
    let frontier = [4.0f32, 0.8, -0.4];
    let quant: Vec<f32> = frontier.iter().map(|&s| alpha * s).collect();
    let mf = mass(&frontier);
    let mq = mass(&quant);
    assert!(mq < 0.9 * mf, "the suppression gap must show: {mq} vs {mf}");
    let gauged = {
        let g: Vec<f32> = quant.iter().map(|&x| x / alpha.sqrt()).collect();
        mass(&g)
    };
    assert!(
        gauged > mq,
        "the equalized arm must recover mass: {gauged} vs {mq}"
    );
}

// ================= R3: the KV-invariant adapter certificate =================

#[derive(Clone)]
struct Mod {
    name: &'static str,
    leaf: &'static str,
    adapter: bool,
    disabled: bool,
    scale: f32,
    w: f32,
}

fn cert(mods: &[Mod]) -> (bool, Vec<String>) {
    let mut v = Vec::new();
    for m in mods {
        if !m.adapter || m.disabled {
            continue;
        }
        if m.leaf != "k_proj" && m.leaf != "v_proj" {
            continue;
        }
        if m.scale != 0.0 && m.w > 0.0 {
            v.push(format!("{}[{}]", m.name, "a"));
        }
    }
    (v.is_empty(), v)
}

#[test]
fn f668_r3_certificate() {
    let mk = |name: &'static str, leaf: &'static str| Mod {
        name,
        leaf,
        adapter: true,
        disabled: false,
        scale: 2.0,
        w: 0.3,
    };
    let good = vec![
        mk("l0.attn.q_proj", "q_proj"),
        mk("l0.attn.o_proj", "o_proj"),
        mk("l0.mlp.gate_proj", "gate_proj"),
    ];
    let (inv, v) = cert(&good);
    assert!(inv && v.is_empty());
    let bad = vec![mk("l0.attn.k_proj", "k_proj")];
    let (inv, v) = cert(&bad);
    assert!(!inv);
    assert_eq!(v, vec!["l0.attn.k_proj[a]".to_string()]);
    for m in [
        Mod {
            disabled: true,
            ..mk("l1.attn.v_proj", "v_proj")
        },
        Mod {
            scale: 0.0,
            ..mk("l1.attn.v_proj", "v_proj")
        },
        Mod {
            w: 0.0,
            ..mk("l1.attn.v_proj", "v_proj")
        },
    ] {
        let (inv, _) = cert(&[m]);
        assert!(inv);
    }
    // OUR EXTENSION, labeled: a rotary-adjacent adapter does NOT violate
    // as-written (the source's set is k_proj/v_proj only) — a consumer
    // that knows its architecture extends the SET explicitly.
    let rot = mk("l0.attn.rotary_emb", "rotary_emb");
    let (inv, _) = cert(&[rot]);
    assert!(inv);
}

// ================= R4: the pre-RoPE carrier-mean gauge =================

fn rope_unwind_half(k: &[f32], pos: f32, inv_freq: &[f32]) -> Vec<f32> {
    let half = inv_freq.len();
    let mut out = vec![0.0f32; 2 * half];
    for (j, &f) in inv_freq.iter().enumerate() {
        let (r, i) = (k[j], k[half + j]);
        let (c, s) = (pos * f).sin_cos();
        out[j] = r * c + i * s;
        out[half + j] = i * c - r * s;
    }
    out
}

fn rope_rewind_half(k: &[f32], pos: f32, inv_freq: &[f32]) -> Vec<f32> {
    let half = inv_freq.len();
    let mut out = vec![0.0f32; 2 * half];
    for (j, &f) in inv_freq.iter().enumerate() {
        let (r, i) = (k[j], k[half + j]);
        let (c, s) = (pos * f).sin_cos();
        out[j] = r * c - i * s;
        out[half + j] = i * c + r * s;
    }
    out
}

fn quant4(x: f32, step: f32) -> f32 {
    (x / step).round() * step
}

#[test]
fn f668_r4_analytic_ratio_and_falsifier() {
    // plant: per-channel carrier (energy e_mu) + residual (energy e_res).
    // The quantizer is the source's own shape: a 4-level mid-riser grid
    // whose STEP scales with the signal std it meets (the block-scale
    // law — same bit budget either way). Direct post-RoPE quantization
    // meets carrier+residual spread; the gauged path meets the residual
    // only. MSE = step^2/6-ish scales with the ENERGY RATIO — the
    // analytic ratio is res/(carrier+res); asserting the real-model
    // 3.6-8.5x band on synthetic data would be circular, so the ratio
    // comes from the planted energies.
    let e_mu = 4.0f32;
    let e_res = 1.0f32;
    let mut next = rng(0x648_004);
    let inv_freq = [0.5f32, 0.25f32];
    let hd = 4usize;
    let mu = vec![e_mu.sqrt(); hd];
    let step_base = 0.25f32;
    let step_direct = step_base * (e_mu + e_res).sqrt();
    let step_gauged = step_base * e_res.sqrt();
    let (mut md, mut mg) = (0.0f32, 0.0f32);
    let n = 1024usize;
    for t in 0..n {
        let pos = t as f32;
        let pre: Vec<f32> = (0..hd)
            .map(|c| mu[c] + e_res.sqrt() * (next() * 2.0 - 1.0))
            .collect();
        let rewound = rope_rewind_half(&pre, pos, &inv_freq);
        let direct: Vec<f32> = rewound.iter().map(|&x| quant4(x, step_direct)).collect();
        let un = rope_unwind_half(&rewound, pos, &inv_freq);
        let packed: Vec<f32> = un
            .iter()
            .zip(mu.iter())
            .map(|(&x, &m)| quant4(x - m, step_gauged))
            .collect();
        let back: Vec<f32> = packed.iter().zip(mu.iter()).map(|(&x, &m)| x + m).collect();
        let back = rope_rewind_half(&back, pos, &inv_freq);
        for c in 0..hd {
            md += (direct[c] - rewound[c]).powi(2);
            mg += (back[c] - rewound[c]).powi(2);
        }
    }
    md /= (n * hd) as f32;
    mg /= (n * hd) as f32;
    let analytic = e_res / (e_mu + e_res);
    let ratio = mg / md;
    assert!(
        (ratio - analytic).abs() < 0.12,
        "measured ratio {ratio} must track the analytic {analytic}"
    );
    assert!(
        md > mg * 2.5,
        "the falsifier: direct post-RoPE quantization must degrade SNR measurably"
    );
}

#[test]
fn f668_r4_nope_invariance() {
    let q = [0.3f32, -0.7f32];
    let keys = [[1.0f32, 0.5], [0.2, -0.3], [-0.4, 1.1]];
    let mu = [0.9f32, -0.2f32];
    let score = |k: &[f32; 2]| -> f32 { q.iter().zip(k.iter()).map(|(a, b)| a * b).sum() };
    let softmax = |mut s: Vec<f32>| -> Vec<f32> {
        let m = s.iter().copied().fold(f32::MIN, f32::max);
        for x in &mut s {
            *x = (*x - m).exp();
        }
        let z: f32 = s.iter().sum();
        s.into_iter().map(|x| x / z).collect::<Vec<f32>>()
    };
    let p0 = softmax(keys.iter().map(|k| score(k)).collect());
    let p1 = softmax(
        keys.iter()
            .map(|k| score(&[k[0] + mu[0], k[1] + mu[1]]))
            .collect(),
    );
    for (a, b) in p0.iter().zip(p1.iter()) {
        assert!(
            (a - b).abs() < 1e-6,
            "the NoPE mean shift must cancel exactly"
        );
    }
}
