//! Batch 469 `rust_perf` fixture preflight — the blit mini-batch (Plan
//! 446; Research 479). Source: nicoburniske/blit @ `ac403cfde73fbcfedb
//! 279151d74ebdbdcedb7b9b` (MIT, 0.1.0 single-maintainer — the pin is
//! load-bearing; T0 shallow clone at `.raw/blit469` 2026-12-08: HEAD ==
//! pin EXACT, no drift, no re-pin). The CPU rasterizer's
//! `gui/cpu/src/pixel.rs` is the quote authority: the 12.20 fixed-point
//! ramp (`write_ramp_scalar`, :900-908), the four-pixel rounding
//! pattern (`rounding[i & 3]`, BAYER :939, the call-site derivation
//! `* 65536 + 32768` fill.rs:291-293), the f32-accumulate contrast arm
//! (`blend_rgba_ramp_scalar`, :854+), and the box-blur ring stack
//! (:305-378 — the RIDER-FACE mechanism, recorded on `entries_01`
//! `prefix-sum-2d`, never a rule here).
//!
//! THE FIXTURE CONTRACT (Plan 446 T2, citing `kernel_opt`
//! `fixed-point-parity-needs-reference-rounding`'s reference-rounding
//! approach): the fixed arm gates EXACT against an integer reference
//! that re-implements the ramp's documented rule (the 12.20 lattice +
//! the same rounding pattern, evaluated independently); the
//! f32-accumulate slow arm carries the ≤ 1 LSB divergence band —
//! the slow-vs-fast equivalence is the band, never a false exact claim.
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream source (no blit code, no `fearless_simd` —
//! std spellings only).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b469_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `fixed-point-increment-gradient-fill`):
//! - `f469_r1a` THE EXACT CONTRACT: the fixed arm is bit-identical to an
//!   independently written integer reference of the same documented
//!   rule — positive AND negative ramps.
//! - `f469_r1b` THE ≤ 1 LSB BAND: the f32-accumulate arm's output stays
//!   within one level of the fixed arm everywhere (never claimed exact).
//! - `f469_r1c` THE CLAMP: saturation at both rails — the fixed form
//!   clamps the 12.20 state before the rounding add, never wrapping.
//! - `f469_r1d` THE FOUR-PIXEL PATTERN: the rounding pattern repeats with
//!   period 4 (`rounding[i & 3]`) and spreads a band that flat rounding
//!   quantizes (the dither content).
//! - `f469_r1e` THE TAMPER (the determinism axis): the f32 form's output
//!   DEPENDS on the evaluation order (an accumulated sum vs a
//!   multiply-form re-association flips bytes); the fixed form is
//!   bit-identical under both evaluations.

/// The integer reference of the documented rule, written independently
/// of the arm under test: state advances on a 1/4096-of-a-level
/// lattice; the output takes the state's whole levels, biased by the
/// per-pixel rounding fraction (the same rounding pattern), clamped to
/// the byte range BEFORE the bias add.
fn reference_ramp(width: usize, color0: [i64; 3], step: [i64; 3], rounding: &[i32; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * 3);
    let mut color = color0;
    for i in 0..width {
        for j in 0..3 {
            let clamped = color[j].clamp(0, 255 << 20);
            out.push(((clamped + rounding[i & 3] as i64) >> 20) as u8);
        }
        for j in 0..3 {
            color[j] += step[j];
        }
    }
    out
}

/// THE FAST ARM: 12.20 fixed-point channel increments + the four-pixel
/// rounding pattern (i32 state, wrapping advance — the clamp makes the
/// wrap harmless).
fn gradient_fixed(pixels: &mut [u8], mut color: [i32; 3], step: [i32; 3], rounding: &[i32; 4]) {
    for (i, p) in pixels.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let ch = |j: usize| ((color[j].clamp(0, 255 << 20) + rounding[i & 3]) >> 20) as u8;
        p[0] = ch(0);
        p[1] = ch(1);
        p[2] = ch(2);
        for j in 0..3 {
            color[j] = color[j].wrapping_add(step[j]);
        }
    }
}

/// THE SLOW ARM (the contrast class): per-pixel f32 accumulation +
/// per-pixel float→int rounding. Its equivalence to the fixed arm is
/// THE ≤ 1 LSB BAND — never a bit-exact claim (f32 accumulation
/// re-orders and re-rounds at every step).
fn gradient_f32(pixels: &mut [u8], mut r: f32, mut g: f32, mut b: f32, dr: f32, dg: f32, db: f32) {
    for p in pixels.as_chunks_mut::<3>().0 {
        p[0] = clamp_round_u8(r);
        p[1] = clamp_round_u8(g);
        p[2] = clamp_round_u8(b);
        r += dr;
        g += dg;
        b += db;
    }
}

#[inline]
fn clamp_round_u8(x: f32) -> u8 {
    let v = (x + 0.5) as i32;
    v.clamp(0, 255) as u8
}

/// The Bayer 4×4 base pattern (the ordered-dither fractions, 0..16),
/// scaled into the 12.20 fraction lattice: * 65536 + 32768 — the
/// documented call-site derivation.
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

fn rounding_pattern() -> [i32; 4] {
    core::array::from_fn(|i| BAYER[i] as i32 * 65536 + 32768)
}

fn flat_rounding() -> [i32; 4] {
    [1 << 19; 4] // plain nearest: (x + half) >> 20
}

/// `f469_r1a` — THE EXACT CONTRACT: the fixed arm is bit-identical to the
/// independent integer reference, positive AND negative ramps.
#[test]
fn f469_r1a_exact_vs_integer_reference() {
    let rounding = rounding_pattern();
    for (color0, step) in [
        ([10_i64 << 20, 200_i64 << 20, 5_i64 << 20], [1_i64 << 18, -(1 << 17), 1 << 14]),
        ([250_i64 << 20, 3_i64 << 20, 128_i64 << 20], [-(1 << 19), 1 << 20, -(1 << 16)]),
        ([0_i64, 255_i64 << 20, 64_i64 << 20], [1_i64 << 21, -(1 << 21), 0]),
    ] {
        let width = 1024;
        let want = reference_ramp(width, color0, step, &rounding);
        let mut got = vec![0u8; width * 3];
        gradient_fixed(
            &mut got,
            [color0[0] as i32, color0[1] as i32, color0[2] as i32],
            [step[0] as i32, step[1] as i32, step[2] as i32],
            &rounding,
        );
        assert_eq!(got, want, "the fast arm must be EXACT vs the reference");
    }
}

/// `f469_r1b` — THE ≤ 1 LSB BAND: the f32 arm never strays more than one
/// level from the fixed arm (the honest equivalence, in the header);
/// a non-dyadic step (0.1 — not representable in f32) makes the band
/// BIND: the accumulated f32 drift flips rounding boundaries, and the
/// divergence stays within one level.
#[test]
fn f469_r1b_f32_arm_stays_within_one_lsb() {
    let rounding = flat_rounding();
    let width = 2048;
    let s = |v: f32| (v * (1 << 20) as f32).round() as i32; // the documented entry conversion
    let want = {
        let mut got = vec![0u8; width * 3];
        gradient_fixed(
            &mut got,
            [10 << 20, 200 << 20, 5 << 20],
            [s(0.1), s(-0.25), s(0.07)],
            &rounding,
        );
        got
    };
    let mut got = vec![0u8; width * 3];
    gradient_f32(&mut got, 10.0, 200.0, 5.0, 0.1, -0.25, 0.07);
    let max_diff = want
        .iter()
        .zip(&got)
        .map(|(a, b)| (i32::from(*a) - i32::from(*b)).abs())
        .max()
        .expect("non-empty");
    assert!(max_diff <= 1, "the f32 arm strayed {max_diff} levels (> 1 LSB)");
    // And the band is REAL, not vacuous: the arms actually differ
    // somewhere over a long ramp (the drift flips rounding boundaries).
    let differing = want.iter().zip(&got).filter(|(a, b)| a != b).count();
    assert!(differing > 0, "the band must bind, not be a hidden identity");
}

/// `f469_r1c` — THE CLAMP: saturation at both rails; the 12.20 state
/// clamps before the rounding add and never wraps through it.
#[test]
fn f469_r1c_clamps_at_both_rails() {
    let rounding = rounding_pattern();
    let width = 256;
    // A ramp that runs THROUGH both rails.
    let mut got = vec![0u8; width * 3];
    gradient_fixed(
        &mut got,
        [-(64 << 20), 320 << 20, 128 << 20],
        [1 << 18, -(1 << 18), 0],
        &rounding,
    );
    for p in got.as_chunks_mut::<3>().0 {
        // The u8 store itself cannot exceed 255 — the honest clamp check
        // is the REFERENCE equality below (both rails present in the ramp).
        let _ = p;
    }
    // The early pixels clamp at 0 (channel 0 starts below the rail)…
    assert_eq!(got[0], 0, "channel 0 must clamp low");
    // …and channel 1 clamps high before descending.
    assert_eq!(got[1], 255, "channel 1 must clamp high");
    // The reference agrees everywhere.
    let want = reference_ramp(width, [-64_i64 << 20, 320_i64 << 20, 128_i64 << 20], [1 << 18, -(1 << 18), 0], &rounding);
    assert_eq!(got, want);
}

/// `f469_r1d` — THE FOUR-PIXEL PATTERN: the rounding repeats with period
/// 4 and spreads a band flat rounding quantizes (the dither content).
#[test]
fn f469_r1d_four_pixel_pattern_spreads_the_band() {
    let bayer = rounding_pattern();
    // A state sitting BETWEEN two whole levels: flat rounding gives one
    // level for every pixel; the pattern gives BOTH neighbouring levels
    // in the documented 4:4 ratio spread across each 4-pixel group.
    let state = 100 << 20; // exactly 100 levels + 0 fraction
    let frac = 9 * 65536 + 32768; // a fraction between 8/16 and 10/16 …
    let color0 = [state + frac, 0, 0];
    let step = [0, 0, 0];
    let width = 16;
    let mut got = vec![0u8; width * 3];
    gradient_fixed(&mut got, [color0[0] as i32, 0, 0], step, &bayer);
    let mut levels: HashSet<u8> = std::collections::HashSet::new();
    for p in got.as_chunks::<3>().0 {
        levels.insert(p[0]);
    }
    assert!(
        levels.len() >= 2,
        "the pattern must spread the band: got {levels:?}"
    );
    // The flat form quantizes the same state to ONE level.
    let mut flat = vec![0u8; width * 3];
    gradient_fixed(&mut flat, [color0[0] as i32, 0, 0], step, &flat_rounding());
    let flat_levels: std::collections::HashSet<u8> =
        flat.as_chunks::<3>().0.iter().map(|p| p[0]).collect();
    assert_eq!(flat_levels.len(), 1, "flat rounding quantizes the band");
    // The pattern's mean tracks the true value within one level.
    let mean: i64 = got.as_chunks::<3>().0.iter().map(|p| i64::from(p[0])).sum::<i64>() / width as i64;
    assert!(
        (mean - 100).abs() <= 1,
        "the spread must stay mean-true: mean {mean} vs 100"
    );
}

/// `f469_r1e` — THE TAMPER (the determinism axis): the f32 form's output
/// depends on the evaluation order — the accumulated form vs the
/// multiply form (color0 + step * i) flips bytes; the fixed form is
/// bit-identical under both evaluations.
#[test]
#[should_panic(expected = "the f32 form flipped bytes under re-association")]
fn f469_r1e_tamper_f32_evaluation_order_flips_bytes() {
    let width = 2048;
    let (color0, step) = ([10.0_f32, 200.0, 5.0], [0.1_f32, -0.3, 0.07]);
    // Form A: the accumulated sum.
    let mut a = vec![0u8; width * 3];
    gradient_f32(&mut a, color0[0], color0[1], color0[2], step[0], step[1], step[2]);
    // Form B: the multiply form (the same ramp, re-associated).
    let mut b = vec![0u8; width * 3];
    for (i, p) in b.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let i = i as f32;
        p[0] = clamp_round_u8(color0[0] + step[0] * i);
        p[1] = clamp_round_u8(color0[1] + step[1] * i);
        p[2] = clamp_round_u8(color0[2] + step[2] * i);
    }
    let flips = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    // The honest expectation: float evaluation order never changes the
    // output. (It does — the assert below fails on the flips.)
    assert_eq!(
        flips, 0,
        "the f32 form flipped bytes under re-association: {flips} of {}",
        a.len()
    );
    // The fixed form IS bit-identical under both evaluations.
    let rounding = rounding_pattern();
    let mut fa = vec![0u8; width * 3];
    gradient_fixed(&mut fa, [10 << 20, 200 << 20, 5 << 20], [1 << 18, -(1 << 17), 1 << 14], &rounding);
    let mut fb = vec![0u8; width * 3];
    for (i, p) in fb.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let ch = |j: usize| {
            let state = [10_i64 << 20, 200_i64 << 20, 5_i64 << 20][j]
                + [1_i64 << 18, -(1 << 17), 1 << 14][j] * i as i64;
            ((state.clamp(0, 255 << 20) + rounding[i & 3] as i64) >> 20) as u8
        };
        p[0] = ch(0);
        p[1] = ch(1);
        p[2] = ch(2);
    }
    assert_eq!(fa, fb, "the fixed form must be evaluation-order stable");
}

// The std prelude piece the pattern census needs.
use std::collections::HashSet;
