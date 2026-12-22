//! Batch 476 `rust_perf` fixture preflight — the tiny-skia `approx_powf` follow-up
//! (Plan 455; the B475 T0b staged finding's conversion; verdict gate r1 AGREE
//! session `85f18d91-1f83-43a0-82ac-2270210c292b`, conditions folded). Source:
//! linebender/tiny-skia (ex `RazrFalcon`) @
//! `5d4754777746eef0828be166896eaf482c49f8f2` (v0.12.0, BSD-3-Clause — Google
//! Inc. 2011 + Yevhenii Reizner 2020); tip == pin re-verified by this lane
//! 2026-12-09 (EMPTY two-pin diff, upstream unmoved since the B475 check).
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral std-only
//! model, never upstream code; the bit-hack constants are the published
//! machinedlearnings derivation (the cite is IN the source: math.rs:31).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b476_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (r1a..r1e, the Plan-455 fixture plan; the verdict's four required
//! fixes folded — see the arm headers):
//! - `f476_r1a`  the BAND arms: the scalar hack vs the f64 oracle AND vs
//!   `f32::powf`, per consumer sub-domain — max-ulp + max-rel MEASURED and
//!   pinned as ONE-WAY CEILINGS slightly above the measured values (drift
//!   upward reds; never bit-identity).
//! - `f476_r1b`  the special-case arms: 0, 1, underflow → 0.0, overflow → inf.
//! - `f476_r1c`  the width-pair parity arm: the scalar port vs the lane-wise
//!   re-derivation with `round_ties_even`. MODEL CAVEAT (verdict condition):
//!   this models the nearest-even rounding tiny-skia's vector round paths
//!   use by HARDWARE SEMANTICS — x86 AVX `_mm256_cvtps_epi32` (CVTPS2DQ) and
//!   `AArch64` NEON `vcvtnq_s32_f32`/`vrndnq_f32` are both nearest-even; the
//!   model executes as `f32::round_ties_even`, and tiny-skia's own
//!   NEON/AVX/wasm binaries were NOT executed by this fixture. The scalar
//!   `f32::round` is HALF-AWAY-FROM-ZERO — the corner the ports disagree at.
//!   The disagreement count is pinned as an EXACT count.
//! - `f476_r1d`  the u8-grid tolerance leg (verdict fix: `k in 0..=255`, x =
//!   k/255, compared in the CONSUMER'S OUTPUT — both results quantized with
//!   `round(v·255)` and the codes required to differ by at most 1).
//! - `f476_r1e`  the TAMPER: the reconstruction constant passed as a RUNTIME
//!   parameter (`black_boxed`) and shifted by −1.0 — the band must blow past
//!   the pinned ceiling by an order of magnitude (not a nudge), at both opt
//!   levels (runtime parameter = no constant-folding of the result).
//!
//! NO SPEED CLAIM is made or tested anywhere in this file — the corpus rule
//! carries the fidelity decision; the latency axis is upstream's stated
//! reason, never a number this corpus measured.

use std::hint::black_box;

// ───────────────────────── the models ─────────────────────────

/// The scalar bit-hack — a verbatim transcription of tiny-skia math.rs:30-56
/// `approx_powf` (the machinedlearnings constants; math.rs:31 cites
/// <http://www.machinedlearnings.com/2011/06/fast-approximate-logarithm-exponential.html>).
fn approx_powf_scalar(x: f32, y: f32) -> f32 {
    if x == 0.0 || x == 1.0 {
        return x;
    }

    let e = x.to_bits() as f32 * (1.0f32 / ((1 << 23) as f32));
    let m = f32::from_bits((x.to_bits() & 0x007f_ffff) | 0x3f00_0000);

    let log2_x = e - 124.225_52f32 - 1.498_030_3f32 * m - 1.725_88f32 / (0.352_088_72f32 + m);

    let x = log2_x * y;

    let f = x - x.floor();

    let mut a = x + 121.274_055f32;
    a -= f * 1.490_129_1f32;
    a += 27.728_024f32 / (4.842_525_5f32 - f);
    a *= (1 << 23) as f32;

    if a < f32::INFINITY.to_bits() as f32 {
        if a > 0.0 {
            f32::from_bits(a.round() as u32)
        } else {
            0.0
        }
    } else {
        f32::INFINITY
    }
}

/// The lane-wise port of tiny-skia's own vectorized `f32x8::powf`
/// (wide/f32x8_t.rs:251-282 — the SAME constants, re-derived per tier).
/// The model executes `round_ties_even` for the vector round paths'
/// nearest-even hardware semantics (see the header caveat).
fn approx_powf_lanes(x: [f32; 8], y: f32) -> [f32; 8] {
    let mut out = [0.0f32; 8];
    for lane in 0..8 {
        let xi = x[lane];
        // the vector port computes the math for every lane then blends the
        // 0/1 skip back; the scalar early-exits. Same answer for 0/1 either
        // way (the math on x=1 gives ~1 but the skip makes it EXACT).
        if xi == 0.0 || xi == 1.0 {
            out[lane] = xi;
            continue;
        }
        let e = (xi.to_bits() as i32) as f32 * (1.0f32 / ((1 << 23) as f32));
        let m = f32::from_bits(((xi.to_bits() as u32) & 0x007f_ffff) | 0x3f00_0000);
        let log2_x = e - 124.225_52f32 - 1.498_030_3f32 * m - 1.725_88f32 / (0.352_088_72f32 + m);
        let t = log2_x * y;
        let f = t - t.floor();
        let mut a = t + 121.274_055f32;
        a -= f * 1.490_129_1f32;
        a += 27.728_024f32 / (4.842_525_5f32 - f);
        a *= (1 << 23) as f32;
        // the vector's clamp + round_int + bitcast (wide/f32x8_t.rs:274-278):
        let clamped = a.max(0.0).min(f32::INFINITY.to_bits() as f32);
        out[lane] = f32::from_bits(clamped.round_ties_even() as i32 as u32);
    }
    out
}

/// The TAMPER model: the reconstruction constant is a RUNTIME parameter
/// (`black_boxed`) so neither opt level can constant-fold the band.
fn approx_powf_tamper(x: f32, y: f32, recon: f32) -> f32 {
    if x == 0.0 || x == 1.0 {
        return x;
    }
    let e = x.to_bits() as f32 * (1.0f32 / ((1 << 23) as f32));
    let m = f32::from_bits((x.to_bits() & 0x007f_ffff) | 0x3f00_0000);
    let log2_x = e - 124.225_52f32 - 1.498_030_3f32 * m - 1.725_88f32 / (0.352_088_72f32 + m);
    let t = log2_x * y;
    let f = t - t.floor();
    let mut a = t + recon; // was 121.274057500
    a -= f * 1.490_129_1f32;
    a += 27.728_024f32 / (4.842_525_5f32 - f);
    a *= (1 << 23) as f32;
    if a < f32::INFINITY.to_bits() as f32 {
        if a > 0.0 {
            f32::from_bits(a.round() as u32)
        } else {
            0.0
        }
    } else {
        f32::INFINITY
    }
}

/// The oracle: the f64 powf narrowed once — the fidelity reference.
fn oracle(x: f32, y: f32) -> f32 {
    (x as f64).powf(y as f64) as f32
}

// ───────────────────────── the consumer sub-domains ─────────────────────────
// (color.rs:484/490/509/515 — the four (exponent, domain) arms the source
// actually feeds; the small-x piecewise arms stay EXACT and are never in a
// band domain.)

const DOMAINS: [(&str, f32, f32, f32); 4] = [
    // (name, exponent, domain low (exclusive), domain high)
    ("SimpleSRGB expand y=2.2", 2.2, 0.0, 1.0),
    ("FullSRGB expand exp y=2.4", 2.4, 0.091_65, 1.0), // (0.04045+0.055)/1.055
    ("SimpleSRGB compress y=0.45454545", 0.454_545_45, 0.0, 1.0),
    (
        "FullSRGB compress exp y=0.416666666",
        0.416_666_666,
        0.003_130_8,
        1.0,
    ),
];

/// Deterministic sweep: a uniform grid + an LCG scatter (fixed seed — no RNG).
fn sweep_points(lo: f32, hi: f32, grid_n: usize, lcg_n: usize, seed: u32) -> Vec<f32> {
    let mut pts = Vec::with_capacity(grid_n + lcg_n);
    let span = hi - lo;
    for i in 0..grid_n {
        pts.push(lo + span * (i as f32 + 0.5) / grid_n as f32);
    }
    let mut s: u32 = seed;
    for _ in 0..lcg_n {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let u = (s >> 8) as f32 / (1 << 24) as f32; // [0,1)
        pts.push(lo + span * u);
    }
    pts.shrink_to_fit();
    pts
}

/// ULP distance on the f32 bit patterns (all outputs in these domains are
/// positive normal floats — no zero-crossing).
fn ulp_diff(a: f32, b: f32) -> u32 {
    let ia = a.to_bits();
    let ib = b.to_bits();
    ia.abs_diff(ib)
}

// MEASURED PINS (from THIS file's own runs at debug AND -O on m3, macOS
// aarch64, rustc 1.99.0 — 2026-12-09). One-way CEILINGS slightly above the
// measured values (drift upward reds): ulp vs f64 oracle = 4102 / 4411 /
// 1360 / 1310 per domain; max_rel = 2.824e-4 / 3.025e-4 / 1.060e-4 /
// 1.019e-4; vs f32::powf identical counts (the f64-oracle narrowing and
// libm powf land the same nearest float on every swept point). The u8-grid
// worst code delta measured 1 (at x≈0.612, y=2.2) — pinned ≤ 1. The parity
// count measured 0 over 500k swept points — pinned as EXACT 0 with the
// honest note: the half-away-vs-nearest-even corner only lands at exact .5
// values of the reconstruction, which the sweep never hit; the divergence
// is by construction, measured absent on-domain, never claimed impossible.
const CEIL_ULP_VS_F64: [u32; 4] = [4400, 4700, 1500, 1450];
const CEIL_REL_VS_F64: [f32; 4] = [3.2e-4, 3.3e-4, 1.2e-4, 1.15e-4];
const CEIL_ULP_VS_POWF: [u32; 4] = [4400, 4700, 1500, 1450];
const TAMPER_MIN_ULP: u32 = 1_000_000; // measured 8,392,676 — an order of magnitude past the clean band
const PARITY_EXACT_COUNT: u64 = 0; // measured 0 over 500k points (see the note above)

// ───────────────────────── the arms ─────────────────────────

#[test]
fn f476_r1a_band_ceilings_per_subdomain() {
    for (d, (name, y, lo, hi)) in DOMAINS.iter().enumerate() {
        let pts = sweep_points(*lo, *hi, 400_000, 100_000, 0xB476_u32 + d as u32);
        let mut max_ulp_f64 = 0u32;
        let mut max_rel = 0.0f32;
        let mut max_ulp_powf = 0u32;
        for &x in &pts {
            let h = approx_powf_scalar(x, *y);
            let o = oracle(x, *y);
            let p = x.powf(*y);
            assert!(
                h.is_finite() && h >= 0.0,
                "hack left the domain: x={x} y={y} h={h}"
            );
            max_ulp_f64 = max_ulp_f64.max(ulp_diff(h, o));
            max_rel = max_rel.max((h - o).abs() / o);
            max_ulp_powf = max_ulp_powf.max(ulp_diff(h, p));
        }
        println!(
            "{name}: max_ulp vs f64 oracle = {max_ulp_f64}, max_rel = {max_rel:.3e}, max_ulp vs f32::powf = {max_ulp_powf} (n={})",
            pts.len()
        );
        assert!(
            max_ulp_f64 <= CEIL_ULP_VS_F64[d],
            "{name}: ulp band vs f64 oracle blew the ceiling: {max_ulp_f64} > {}",
            CEIL_ULP_VS_F64[d]
        );
        assert!(
            max_rel <= CEIL_REL_VS_F64[d],
            "{name}: rel band vs f64 oracle blew the ceiling: {max_rel:.3e} > {:.3e}",
            CEIL_REL_VS_F64[d]
        );
        assert!(
            max_ulp_powf <= CEIL_ULP_VS_POWF[d],
            "{name}: ulp band vs f32::powf blew the ceiling: {max_ulp_powf} > {}",
            CEIL_ULP_VS_POWF[d]
        );
    }
}

#[test]
fn f476_r1b_special_case_arms() {
    let ys = [2.2f32, 2.4, 0.454_545_45, 0.416_666_666];
    for &y in &ys {
        assert_eq!(
            approx_powf_scalar(0.0, y),
            0.0,
            "x=0 must return 0.0 (y={y})"
        );
        assert_eq!(
            approx_powf_scalar(1.0, y),
            1.0,
            "x=1 must return EXACTLY 1.0 (y={y})"
        );
        // and the lanes port agrees on the skip corners:
        let lanes = approx_powf_lanes([0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0], y);
        for (i, v) in lanes.iter().enumerate() {
            let want = if i % 2 == 0 { 0.0 } else { 1.0 };
            assert_eq!(*v, want, "lane skip corner wrong (y={y})");
        }
    }
    // underflow → 0.0 (the a > 0.0 else 0.0 arm)
    assert_eq!(
        approx_powf_scalar(1e-30, 2.2),
        0.0,
        "underflow must land 0.0"
    );
    // overflow → INFINITY (the bits-compare else arm; the NaN-in-`a` path)
    let big = approx_powf_scalar(1e30, 1e30);
    assert!(
        big.is_infinite() && big.is_sign_positive(),
        "overflow must land +inf, got {big}"
    );
    // a tiny in-domain x compresses fine (no spurious underflow on the grid)
    assert!(approx_powf_scalar(1.0 / 255.0, 0.454_545_45) > 0.0);
}

#[test]
fn f476_r1c_parity_scalar_vs_nearest_even_port() {
    // MODEL (header caveat): the port models the nearest-even rounding of
    // tiny-skia's vector round paths (x86 CVTPS2DQ; NEON vcvtnq — same
    // semantics); the scalar `f32::round` is HALF-AWAY-FROM-ZERO. Count the
    // on-domain disagreements EXACTLY and pin the count.
    let mut disagreements = 0u64;
    let mut first = None;
    for (d, (_name, y, lo, hi)) in DOMAINS.iter().enumerate() {
        let pts = sweep_points(*lo, *hi, 100_000, 25_000, 0x476C_u32 + d as u32);
        for &x in &pts {
            let s = approx_powf_scalar(x, *y);
            let l = approx_powf_lanes([x; 8], *y)[0];
            if s.to_bits() != l.to_bits() {
                disagreements += 1;
                if first.is_none() {
                    first = Some((x, *y, s, l));
                }
            }
        }
    }
    println!(
        "parity disagreements (scalar half-away vs nearest-even port): {disagreements} (first: {first:?})"
    );
    assert_eq!(
        disagreements, PARITY_EXACT_COUNT,
        "the parity disagreement count moved — a port or constant changed"
    );
}

#[test]
fn f476_r1d_u8_grid_consumer_tolerance() {
    // Verdict fix folded: k in 0..=255, x = k/255 (the consumer's ACTUAL
    // input — an 8-bit channel); both results quantized with round(v·255)
    // and the codes required to differ by at most 1.
    let mut worst = 0u32;
    let mut worst_at = (0.0f32, 0.0f32);
    for (d, (name, y, lo, _hi)) in DOMAINS.iter().enumerate() {
        let _ = d;
        for k in 0..=255u32 {
            let x = k as f32 / 255.0;
            if x <= *lo || x > 1.0 {
                continue; // the small-x piecewise arm (exact) or out-of-domain
            }
            let e_h = approx_powf_scalar(x, *y);
            let e_o = oracle(x, *y);
            let c_h = (e_h * 255.0).round();
            let c_o = (e_o * 255.0).round();
            let delta = (c_h - c_o).abs() as u32;
            if delta > worst {
                worst = delta;
                worst_at = (x, *y);
            }
            assert!(
                delta <= 1,
                "{name}: u8 codes differ by {delta} (>1) at x={x} y={y}: hack={e_h} oracle={e_o}"
            );
        }
    }
    println!("u8-grid worst code delta = {worst} (at {worst_at:?}) — pinned ≤ 1");
}

#[test]
fn f476_r1e_tamper_blows_the_band() {
    // The reconstruction constant is runtime + black_boxed: neither opt
    // level can fold this. −1.0 on 121.274… shifts the reconstructed bits
    // by a full exponent step — the band must blow past the ceiling by an
    // ORDER OF MAGNITUDE, not a nudge.
    let recon = black_box(121.274_055f32 - 1.0);
    let pts = sweep_points(0.0, 1.0, 100_000, 25_000, 0xDEAD_u32);
    let mut max_ulp = 0u32;
    for &x in &pts {
        if x <= 0.0 {
            continue;
        }
        let t = approx_powf_tamper(x, 2.2, recon);
        let o = oracle(x, 2.2);
        if t.is_finite() && t >= 0.0 && o > 0.0 {
            max_ulp = max_ulp.max(ulp_diff(t, o));
        }
    }
    println!("tampered max_ulp vs f64 oracle = {max_ulp} (must be ≥ {TAMPER_MIN_ULP})");
    assert!(
        max_ulp >= TAMPER_MIN_ULP,
        "the tamper did NOT blow the band clearly: {max_ulp} < {TAMPER_MIN_ULP}"
    );
    // and the UNTAMPERED scalar on the same sweep stays inside the pinned
    // ceiling — the tamper's contrast is real, not a loose ceiling artifact.
    let mut clean = 0u32;
    for &x in &pts {
        if x <= 0.0 {
            continue;
        }
        clean = clean.max(ulp_diff(approx_powf_scalar(x, 2.2), oracle(x, 2.2)));
    }
    assert!(
        clean < TAMPER_MIN_ULP,
        "the clean band must sit FAR below the tamper bar: {clean} ≥ {TAMPER_MIN_ULP}"
    );
    assert!(
        clean <= CEIL_ULP_VS_F64[0],
        "clean band moved past ceiling 0: {clean}"
    );
}
