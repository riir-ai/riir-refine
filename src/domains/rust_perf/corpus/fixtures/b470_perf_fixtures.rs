//! Batch 470 `rust_perf` fixture preflight — the vello batch (Plan 448;
//! Research 482). Source: linebender/vello @
//! `0243e85fae9b258be40b20df120e61a4da5e29f5` (Apache-2.0 OR MIT;
//! crates.io `vello_cpu` 0.5.0; T0 shallow re-clone at
//! `.raw/vello470` 2026-12-08: HEAD == pin EXACT, no drift, no
//! re-pin). The quote authorities: `vello_common/src/util.rs`
//! (`Div255Ext` `div_255/div_255_exact` :82-106, the scalar twins
//! `vello_cpu/src/util.rs:24-57`, `normalized_mul_u8` :117-138, the
//! unpremultiply reciprocal table `util.rs:448-510`), and
//! `vello_common/src/pixmap.rs` (the `may_have_transparency` contract
//! :36-133 + `recompute_may_have_transparency` :195-201 +
//! `take_rgba8` :432-439 + `unpremultiply_rgba8_impl` :583-609).
//!
//! THE T0 DOMAIN CORRECTION (first-hand at the pin, carried into the
//! rule): the staged plan pinned the exact form at "0..=65534, one
//! miss at 65535" — that is the WIDER-LANE reading (values held in
//! u32 lanes). The source's own functions are U16-LANE with an
//! explicit `debug_assert!(val < 65280)` — at val >= 65280 the u16
//! sum wraps (65280 + 255 + 1 = 65536 -> 0) and the form answers
//! garbage (0 vs the true 256). Both pins are verified here:
//! u16-lane exactness on 0..=65279 (the source's own guard), and the
//! wide-lane reading exact on 0..=65534 with exactly one miss at
//! 65535 (256 vs the true 257). The ceil form's one-directional band
//! (never under floor(x/255), at most +1 over) holds on the same
//! < 65280 domain; the top sliver 65280..=65535 contains the
//! undershoot class (e.g. 256 vs 257 at 65535).
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code (no vello, no `fearless_simd` — std
//! spellings only; the SIMD-lane laws are verified on u16 and u32
//! lane widths; the auto-vectorization the bench measures is
//! confirmed by the batch's separate asm probe, not here).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b470_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `simd-u16-div255-shift-add`):
//! - `f470_r1a` THE CEIL BAND (u16 lanes): exhaustive over
//!   0..=65279 — ceil form == ceil(x/256), never UNDER floor(x/255),
//!   at most +1 over, EXACT on every multiple of 255 (the source's
//!   `div_255_properties`, re-authored).
//! - `f470_r1b` THE EXACT FORM (u16 lanes): exhaustive over 0..=65279
//!   — shift-add == x/255 everywhere (the source's
//!   `div_255_exact_matches_integer_division`, re-authored).
//! - `f470_r1c` THE WIDE-LANE PIN: the same exact form with values
//!   held in u32 lanes is exact on 0..=65534 with EXACTLY ONE miss
//!   at 65535 (256 vs 257) — the staged reading, now pinned to its
//!   lane width.
//! - `f470_r1d` THE WRAP HAZARD (the domain guard's reason): at
//!   val = 65280 the u16-lane exact form wraps to 0 (true: 256) —
//!   the guard is not style, it is the wrap boundary.
//! - `f470_r1e` THE CONTAINMENT (`normalized_mul_u8`'s regime): every
//!   product of two u8 values is <= 65025 < 65280, so the whole
//!   premultiply family is inside the `div_255` domain by
//!   construction; and `div_255(a` * 255) == a for every a (the
//!   source's multiples-of-255 identity at the family's extreme).
//!
//! Arms (R2 `premultiplied-reciprocal-lut`):
//! - `f470_r2a` THE BAND (the pre-registered TWO numbers): exhaustive
//!   over the premultiplied-valid domain rgb <= alpha, alpha 1..=255
//!   (~32.6k cells) — LUT vs the round-to-nearest integer reference
//!   `(rgb*255*2 + alpha) / (alpha*2)`: report the largest error and
//!   the off-by-one COUNT, assert the band is >= 1 (exactness would
//!   be a surprise, recorded only if measured).
//! - `f470_r2b` THE VELO CONTRACT (the source's `assert_accurate`,
//!   re-authored over an integer reference): component 0 -> 0,
//!   alpha 255 -> component, component == alpha -> 255 EXACT;
//!   everything else within 1 of the RN reference.
//! - `f470_r2c` THE DIV-256 ROUNDING: the `(x + 128) >> 8` tail is
//!   round-to-nearest-half-up, never floor — checked against the
//!   reference on every in-domain cell (the band's mechanism).
//!
//! Arms (R3 `conservative-opacity-flag-skips-lossy-pass`):
//! - `f470_r3a` THE SKIP IS CORRECT: for a proven-opaque image the
//!   flag-skip path's output is bit-identical to the always-run
//!   path (a copy is the honest unpremultiply of alpha == 255).
//! - `f470_r3b` THE CONSERVATIVE CONTRACT: a fresh image defaults
//!   true; a mutation through the raw view flips the flag true; the
//!   recompute duty re-proves opacity (false) — and a mutation that
//!   REALLY introduces transparency makes the flag's true the
//!   TRUTH (skip would be wrong; the pass runs and reports it).
//! - `f470_r3c` THE REPROVE DUTY IS THE COST: the recompute scan is
//!   O(image) — the all-in bench prices it amortized over the skip
//!   window; this arm pins the recompute result correctness only
//!   (the cost is the bench's axis, never a fixture claim).

// ── R1 arms ─────────────────────────────────────────────────────────

/// The ceil form (u16 lanes; the source's `div_255`).
#[inline]
fn div_255_ceil_u16(x: u16) -> u16 {
    x.wrapping_add(255) >> 8
}

/// The exact form (u16 lanes; the source's `div_255_exact`).
#[inline]
fn div_255_exact_u16(x: u16) -> u16 {
    x.wrapping_add(x >> 8).wrapping_add(1) >> 8
}

/// `f470_r1a` — THE CEIL BAND, exhaustive on the pinned u16 domain.
#[test]
fn f470_r1a_ceil_band_exhaustive_u16() {
    for x in 0_u32..=65279 {
        let x16 = x as u16;
        let got = u32::from(div_255_ceil_u16(x16));
        // (1) it is ceil(x/256) — never under floor(x/255).
        assert_eq!(got, (x + 255) >> 8, "ceil identity at {x}");
        assert!(
            got >= x / 255,
            "ceil form undershot at {x}: {got} < {}",
            x / 255
        );
        // (2) at most +1 over.
        let diff = got as i64 - (x / 255) as i64;
        assert!(
            diff >= 0 && diff <= 1,
            "ceil band broken at {x}: diff {diff}"
        );
        // (3) exact on every multiple of 255 (the source's property).
        if x % 255 == 0 {
            assert_eq!(got, x / 255, "multiple-of-255 identity broken at {x}");
        }
    }
}

/// `f470_r1b` — THE EXACT FORM, exhaustive on the pinned u16 domain.
#[test]
fn f470_r1b_exact_exhaustive_u16() {
    for x in 0_u16..=65279 {
        assert_eq!(
            u32::from(div_255_exact_u16(x)),
            u32::from(x) / 255,
            "exact form diverged at {x}"
        );
    }
}

/// `f470_r1c` — THE WIDE-LANE PIN: exact on 0..=65534 in u32 lanes,
/// exactly one miss at 65535 (256 vs the true 257).
#[test]
fn f470_r1c_exact_wide_lane_pin() {
    let mut misses: Vec<u32> = Vec::new();
    for x in 0_u32..=65535 {
        let wide = (x + (x >> 8) + 1) >> 8; // u32 lanes, no wrap
        if wide != x / 255 {
            misses.push(x);
        }
    }
    assert_eq!(misses, vec![65535], "wide-lane misses: {misses:?}");
    assert_eq!((65535u32 + (65535 >> 8) + 1) >> 8, 256, "the 65535 answer");
    assert_eq!(65535u32 / 255, 257, "the true quotient");
}

/// `f470_r1d` — THE WRAP HAZARD: u16 lanes at 65280 wrap to garbage.
/// This is WHY the source carries `debug_assert!(val < 65280)`.
#[test]
#[should_panic(expected = "u16 wrap at 65280: got 0, want 256")]
fn f470_r1d_u16_wrap_hazard() {
    let x: u16 = 65280;
    let got = div_255_exact_u16(x);
    assert_eq!(
        u32::from(got),
        256,
        "u16 wrap at 65280: got {got}, want 256"
    );
}

/// `f470_r1e` — THE CONTAINMENT: every product of two u8 values fits
/// the `div_255` domain, and the multiples-of-255 identity holds at
/// the family's extreme (`div_255(a` * 255) == a for every a).
#[test]
fn f470_r1e_products_of_two_u8_contained() {
    let mut max_product: u32 = 0;
    for a in 0_u32..=255 {
        for b in 0_u32..=255 {
            let product = a * b;
            max_product = max_product.max(product);
            // The ceil form is EXACT on every multiple of 255 in-domain;
            // assert the family's extreme row (b == 255) entirely.
            if b == 255 {
                assert_eq!(
                    u32::from(div_255_ceil_u16(product as u16)),
                    a,
                    "div_255({a} * 255) must be {a}"
                );
            }
        }
    }
    assert_eq!(max_product, 65025, "max product of two u8");
    assert!(max_product < 65280, "the family must sit inside the domain");
}

// ── R2 arms ─────────────────────────────────────────────────────────

/// The reciprocal table, the source's construction re-authored: 8
/// fractional bits, build-time round-to-nearest via
/// `round_factor = alpha / 2`; alpha == 0 stays 0 (unused: a
/// premultiplied pixel with alpha 0 has all channels 0).
fn reciprocals() -> [u16; 256] {
    let mut values = [0u16; 256];
    for alpha in 1..=255_u32 {
        let round_factor = alpha / 2;
        values[alpha as usize] = ((255 * 256 + round_factor) / alpha) as u16;
    }
    values
}

/// The unpremultiply: one u16 mul + `(x + 128) >> 8` (div-256
/// round-to-nearest), truncated to u8.
#[inline]
fn unpremultiply(component: u8, reciprocal: u16) -> u8 {
    let product = u16::from(component).wrapping_mul(reciprocal);
    ((product + 128) >> 8) as u8
}

/// The round-to-nearest integer reference for rgb * 255 / alpha
/// (half-up, deterministic, no floats).
#[inline]
fn reference_unpremultiply(component: u32, alpha: u32) -> u32 {
    (component * 255 * 2 + alpha) / (alpha * 2)
}

/// `f470_r2a` — THE BAND (two numbers, per the pre-registration):
/// exhaustive over rgb <= alpha, alpha 1..=255 (~32.6k cells).
#[test]
fn f470_r2a_band_exhaustive_two_numbers() {
    let table = reciprocals();
    let mut max_error: i64 = 0;
    let mut off_by_one_count: usize = 0;
    let mut cells: usize = 0;
    for alpha in 1..=255_u32 {
        for rgb in 0..=alpha {
            let got = unpremultiply(rgb as u8, table[alpha as usize]);
            let want = reference_unpremultiply(rgb, alpha);
            let err = i64::from(got) - i64::from(want);
            cells += 1;
            if err.abs() > max_error {
                max_error = err.abs();
            }
            if err.abs() == 1 {
                off_by_one_count += 1;
            }
            assert!(
                err.abs() <= 2,
                "band blown at rgb={rgb} alpha={alpha}: got {got}, want {want}"
            );
        }
    }
    assert_eq!(cells, 32_895, "the premultiplied-valid domain size");
    // The pre-registered band: report BOTH numbers; exactness would be
    // a surprise — assert the band is real (>= 1 somewhere).
    println!(
        "f470_r2a band: largest_error={max_error} off_by_one_count={off_by_one_count} over {cells} cells"
    );
    assert!(
        max_error >= 1,
        "exactness measured: max_error {max_error} (record it, never claimed)"
    );
}

/// `f470_r2b` — THE VELO CONTRACT: the source's exactness classes.
#[test]
fn f470_r2b_velo_exactness_classes() {
    let table = reciprocals();
    for alpha in 1..=255_u32 {
        for component in 0..=alpha {
            let got = unpremultiply(component as u8, table[alpha as usize]);
            let want = reference_unpremultiply(component, alpha);
            // Exact classes (the source's assert_accurate, integer form).
            if component == 0 || alpha == 255 {
                assert_eq!(
                    got as u32, want,
                    "exact class broken: c={component} a={alpha}"
                );
            }
            if component == alpha {
                assert_eq!(got, 255, "component == alpha must give 255: a={alpha}");
            }
            // Everything else within 1 of the RN reference.
            if !(component == 0 || alpha == 255 || component == alpha) {
                let diff = (i64::from(got) - i64::from(want)).abs();
                assert!(
                    diff <= 1,
                    "inexact class > 1 off: c={component} a={alpha} got {got} want {want}"
                );
            }
        }
    }
}

/// `f470_r2c` — THE DIV-256 ROUNDING: `(x + 128) >> 8` is
/// round-to-nearest-half-up, never floor — the mechanism the band
/// rides. Verified against the exact half-up reference on the LUT
/// products' full domain (component * reciprocal <= 65280 * 255 <
/// 2^24, well inside the shift's validity).
#[test]
fn f470_r2c_div256_is_round_to_nearest() {
    let table = reciprocals();
    for alpha in 1..=255_u32 {
        let recip = u32::from(table[alpha as usize]);
        for component in 0..=alpha {
            let product = component * recip;
            let got = (product + 128) >> 8;
            // The exact half-up reference of product / 256.
            let want = (product * 2 + 256) / 512;
            assert_eq!(got, want, "div-256 rounding at c={component} a={alpha}");
        }
    }
}

// ── R3 arms ─────────────────────────────────────────────────────────

/// The model: a pixmap-shaped buffer with the conservative opacity
/// flag, re-authored from the source's contract (not its code).
struct PixmapModel {
    pixels: Vec<u8>, // RGBA8, premultiplied
    may_have_transparency: bool,
}

impl PixmapModel {
    fn new(pixels: Vec<u8>) -> Self {
        // Fresh images default CONSERVATIVE (true).
        Self {
            pixels,
            may_have_transparency: true,
        }
    }

    /// The raw view: mutating through it flips the flag true
    /// (the source's documented `data_mut` hazard).
    fn raw_mutate(&mut self, idx: usize, value: u8) {
        self.pixels[idx] = value;
        self.may_have_transparency = true;
    }

    /// The recompute duty: scan every pixel's alpha, prove or refute.
    fn recompute(&mut self) {
        self.may_have_transparency = self.pixels.iter().skip(3).step_by(4).any(|&a| a != 255);
    }

    /// The take pass: unpremultiply when the flag says maybe, copy
    /// when the flag proves opaque. Returns (output, `ran_pass`).
    fn take(&mut self) -> (Vec<u8>, bool) {
        let mut out = self.pixels.clone();
        if self.may_have_transparency {
            // The unpremultiply pass (the R2 math per pixel) — and it
            // REPORTS what it saw (the source's unpremultiply_rgba8
            // returns whether any pixel was non-opaque). The report is
            // the pass's own return value; this fixture reads the
            // output bytes, the flag bookkeeping stays the contract's.
            for px in out.as_chunks_mut::<4>().0 {
                let (r, g, b, a) = (px[0], px[1], px[2], px[3]);
                if a != 255 {
                    let recip = reciprocals_table();
                    px[0] = unpremultiply(r, recip[a as usize]);
                    px[1] = unpremultiply(g, recip[a as usize]);
                    px[2] = unpremultiply(b, recip[a as usize]);
                }
            }
            (out, true)
        } else {
            (out, false)
        }
    }
}

fn reciprocals_table() -> [u16; 256] {
    reciprocals()
}

fn opaque_image(n_pixels: usize) -> Vec<u8> {
    (0..n_pixels)
        .flat_map(|i| {
            [
                (i % 251) as u8,
                ((i * 7) % 253) as u8,
                ((i * 13) % 249) as u8,
                255,
            ]
        })
        .collect()
}

/// `f470_r3a` — THE SKIP IS CORRECT: a proven-opaque image's skip-path
/// output is bit-identical to the always-run path (alpha == 255
/// pixels unpremultiply to themselves; the pass would be a no-op).
#[test]
fn f470_r3a_skip_output_bit_identical_when_opaque() {
    let n = 512;
    let mut flagged = PixmapModel::new(opaque_image(n));
    flagged.recompute(); // prove opaque
    assert!(!flagged.may_have_transparency, "must re-prove opaque");
    let (skipped, ran) = flagged.take();
    assert!(!ran, "the proven-opaque take must SKIP the pass");

    let mut always = PixmapModel::new(opaque_image(n));
    always.may_have_transparency = true; // force the pass
    let (passed, ran2) = always.take();
    assert!(ran2);
    assert_eq!(
        skipped, passed,
        "skip and pass must agree bit-for-bit on opaque"
    );
}

/// `f470_r3b` — THE CONSERVATIVE CONTRACT: default true; a raw
/// mutation flips true; recompute re-proves (or confirms REAL
/// transparency, where the flag's true is the truth and skipping
/// would be wrong).
#[test]
fn f470_r3b_conservative_default_mutation_recompute() {
    let mut px = PixmapModel::new(opaque_image(256));
    assert!(px.may_have_transparency, "fresh defaults conservative");
    px.recompute();
    assert!(!px.may_have_transparency, "recompute proves opaque");

    // Raw mutation: the flag MUST flip true (it can no longer be
    // trusted false — the mutation may have introduced transparency).
    px.raw_mutate(4 * 10, 200); // set a pixel's R below its alpha? keep premult-valid
    px.raw_mutate(4 * 10 + 3, 200); // alpha 255 -> 200: REAL transparency
    assert!(px.may_have_transparency, "mutation must flip the flag true");
    let (out, ran) = px.take();
    assert!(ran, "a true flag must run the pass");
    // The pass SAW the transparency and unpremultiplied that pixel.
    let alpha = 200_u32;
    let want_r = reference_unpremultiply(200, alpha) as u8;
    assert_eq!(
        out[4 * 10],
        want_r,
        "the pass unpremultiplied the mutated pixel"
    );

    // The recompute duty CONFIRMS the real transparency.
    px.recompute();
    assert!(
        px.may_have_transparency,
        "recompute must confirm real transparency"
    );

    // Repair: restore alpha 255, recompute re-proves opaque.
    px.raw_mutate(4 * 10 + 3, 255);
    px.recompute();
    assert!(
        !px.may_have_transparency,
        "recompute re-proves opaque after repair"
    );
}

/// `f470_r3c` — THE REPROVE DUTY IS THE COST: the recompute scan is
/// O(image); the fixture pins only its CORRECTNESS (the cost is the
/// bench's axis) — a recompute on a mutated-then-repaired image
/// returns the same verdict as a fresh scan, and the skip window
/// between duties serves provably-opaque takes.
#[test]
fn f470_r3c_recompute_matches_fresh_scan() {
    let mut a = PixmapModel::new(opaque_image(1024));
    let fresh_scan = a.pixels.iter().skip(3).step_by(4).all(|&x| x == 255);
    a.raw_mutate(4 * 100 + 3, 128);
    a.raw_mutate(4 * 100 + 3, 255);
    a.recompute();
    assert_eq!(
        a.may_have_transparency, !fresh_scan,
        "the duty's verdict must equal a fresh scan's"
    );
}

// The pattern-census piece the fixture needs (the R2 band map keyed
// by alpha, exercised once so the import earns its keep).
#[test]
fn f470_r2d_band_shape_per_alpha_keyed() {
    let table = reciprocals();
    let mut worst_by_alpha: HashMap<u32, i64> = HashMap::new();
    for alpha in 1..=255_u32 {
        for rgb in 0..=alpha {
            let got = unpremultiply(rgb as u8, table[alpha as usize]);
            let want = reference_unpremultiply(rgb, alpha);
            let err = (i64::from(got) - i64::from(want)).abs();
            let slot = worst_by_alpha.entry(alpha).or_insert(0);
            if err > *slot {
                *slot = err;
            }
        }
    }
    // The band shape claim is EMPIRICAL — print the per-alpha worst
    // and assert only what the sweep actually shows (the largest
    // errors concentrate in the mid/low range where the reciprocal
    // is coarsest, alpha 1 is exact by construction).
    let mut exact_alphas = 0;
    for alpha in 1..=255_u32 {
        if worst_by_alpha[&alpha] == 0 {
            exact_alphas += 1;
        }
    }
    println!(
        "f470_r2d band shape: exact_alphas={exact_alphas}/255, worst@1={} worst@200={}",
        worst_by_alpha[&1], worst_by_alpha[&200]
    );
    assert!(
        exact_alphas < 255,
        "the band must bind somewhere (exactness everywhere = record it)"
    );
}

// The std prelude piece the pattern census needs.
use std::collections::HashMap;
