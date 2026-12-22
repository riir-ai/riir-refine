//! Batch 436 (nominal) `rust_perf` fixture preflight — the llm.asm 05-ebpf-jev
//! eBPF-LSM egress gate, `rust_perf` member (Plan 429 / Research 461,
//! alesha-pro/llm.asm @ 677cd6c893ae884842c21d3776f44d4b0663148d, tip == pin
//! at authoring, MIT). ORIGINAL Rust synthesis — the law transcribed from the
//! pin's own lookup (`bpf/ebpf_jev_common.h:59-61,81-82`), never upstream
//! code (the corpus convention).
//!
//! Compiled AND executed BEFORE entry (both must be green, zero warnings):
//!   rustc --edition 2021 --test b436_perf_fixtures.rs && ./b436_perf_fixtures
//!   rustc --edition 2021 -O --test b436_perf_fixtures.rs && ./b436_perf_fixtures
//!
//! Arms (R4 `sigmoid-lut-integer-domain-no-float-env`):
//! - r4a the clamp-is-the-range-proof arm (exhaustive i16 + i32 extremes,
//!   every shift 0..=31)
//! - r4b the no-op-mask arm ((clamp + 128) & 255 == clamp + 128)
//! - r4c the tampered arm (clamp removed: acc 1<<20 >> 6 = 16384, biased to
//!   16512, which the mask alone folds to 128 — logit 0's entry, a coin flip)
//! - r4d the calibration arm (the table == the rounded reference, monotone,
//!   symmetric; t = the deployed temperature)
//! - r4e the regime arm (approximate by construction: bounded at the bin
//!   centres and between them, and NOT the float sigmoid)
//! - r4f the integer-only build arm (a table built with integer math only,
//!   within one level of the reference)
//! - r4g the comparator arm (the per-call soft-float path and the table
//!   compute the SAME bytes — the table changes WHEN the math runs, not WHAT)
//!
//! The REFERENCE uses f64 — it runs on the host that HAS floats; the target
//! the rule describes only ever sees the 256 bytes.

#![allow(dead_code)]

/// The pin's clamp (bpf/ebpf_jev_common.h:59-61), transcribed.
#[inline(always)]
fn clamp_byte(x: i32) -> i32 {
    if x < -128 {
        -128
    } else if x > 127 {
        127
    } else {
        x
    }
}

/// The pin's lookup (:81-82), transcribed: clamp → bias → mask.
#[inline(always)]
fn lut_index(acc: i32, shift: u32) -> usize {
    let logit = clamp_byte(acc >> (shift & 31));
    (logit + 128) as usize & 255
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// The deployed temperature (`ml/out/eval_metrics.json:21`).
const T_DEPLOYED: f64 = 0.604_342_161_813_290_8;

/// The reference table (ml/evaluate.py:17-19): rint(255·σ(k/(8t))), k = -128..127.
fn reference_lut(t: f64) -> [u8; 256] {
    let mut lut = [0u8; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        let k = i as f64 - 128.0;
        *slot = (255.0 * sigmoid(k / (8.0 * t))).round() as u8;
    }
    lut
}

// ── the integer-only builder (the regime: no float anywhere) ──────────────

/// q16.16 fixed point.
const ONE: i64 = 1 << 16;

/// e^(-y) for y >= 0 in q16.16: e^(-y/64) by an 8-term alternating series,
/// squared back six times. Integer math only; every intermediate stays in
/// range because the result is <= 1.
const fn exp_neg_q16(y: i64) -> i64 {
    let z = y / 64;
    let mut term = ONE;
    let mut sum = ONE;
    let mut k = 1;
    while k <= 8 {
        term = -term * z / (k * ONE);
        sum += term;
        k += 1;
    }
    let mut r = sum;
    let mut s = 0;
    while s < 6 {
        r = r * r / ONE;
        s += 1;
    }
    r
}

/// σ(x) in q16.16, x in q16.16 — through e^(-|x|) so nothing overflows.
const fn sigmoid_q16(x: i64) -> i64 {
    let neg = x < 0;
    let u = exp_neg_q16(if neg { -x } else { x }); // e^(-|x|) in (0, 1]
    if neg {
        u * ONE / (ONE + u)
    } else {
        ONE * ONE / (ONE + u)
    }
}

/// The deployed temperature as an integer ratio: t = 604342 / `1_000_000`.
const T_NUM: i64 = 604_342;
const T_DEN: i64 = 1_000_000;

/// The logit k as q16.16 on the table's axis, k / (8t) — integer math only.
const fn axis_q16(k: i64) -> i64 {
    k * ONE * T_DEN / (8 * T_NUM)
}

/// The table an integer-only calibrator emits: round(255·σ(k/(8t))).
const fn integer_lut() -> [u8; 256] {
    let mut lut = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let s = sigmoid_q16(axis_q16(i as i64 - 128));
        lut[i] = ((s * 255 + ONE / 2) / ONE) as u8;
        i += 1;
    }
    lut
}

/// The per-call soft-float path (the rule's buggy half): the same math,
/// evaluated on EVERY call instead of once per entry.
fn sigmoid_softfloat_per_call(logit: i32) -> u8 {
    let s = sigmoid_q16(axis_q16(i64::from(logit)));
    ((s * 255 + ONE / 2) / ONE) as u8
}

#[test]
fn r4a_clamp_is_the_range_proof() {
    let mut probes: Vec<i32> = (i16::MIN as i32..=i16::MAX as i32).collect();
    probes.extend([
        i32::MIN,
        i32::MIN + 1,
        i32::MAX - 1,
        i32::MAX,
        1 << 20,
        -(1 << 20),
    ]);
    let mut checked = 0usize;
    for &acc in &probes {
        for shift in 0..32u32 {
            assert!(
                lut_index(acc, shift) < 256,
                "acc {acc} shift {shift} escapes"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, (65536 + 6) * 32, "the exhaustiveness witness");
    for x in [
        i32::MIN,
        -100_000,
        -129,
        -128,
        0,
        127,
        128,
        100_000,
        i32::MAX,
    ] {
        assert!(
            (-128..=127).contains(&clamp_byte(x)),
            "clamp_byte({x}) left the int8 domain"
        );
    }
}

#[test]
fn r4b_the_mask_is_a_noop_by_construction() {
    for logit in -128..=127 {
        let biased = (logit + 128) as usize;
        assert_eq!(
            biased & 255,
            biased,
            "logit {logit}: the mask moved the index"
        );
    }
    for acc in [i32::MIN, -1, 0, 1, 1 << 20, i32::MAX] {
        for shift in [0u32, 6, 30, 31] {
            assert_eq!(
                lut_index(acc, shift),
                (clamp_byte(acc >> (shift & 31)) + 128) as usize,
                "acc {acc} shift {shift}: the mask was not a no-op"
            );
        }
    }
}

#[test]
fn r4c_tampered_without_the_clamp_the_read_is_wrong_but_in_range() {
    let acc = 1i32 << 20;
    let unclamped = acc >> 6;
    assert_eq!(unclamped, 16384, "the logit before the clamp");
    let biased = (unclamped + 128) as usize;
    assert_eq!(biased, 16512, "the index before the mask");
    // the mask ALONE folds it to 128 — in range, so nothing panics, and the
    // gate reads the entry for logit 0: σ ≈ 0.5, the maximally non-committal
    // score. A saturated accumulator reads as a coin flip — the silent failure
    // the clamp prevents.
    assert_eq!(biased & 255, 128);
    assert_eq!(
        128i32 - 128,
        0,
        "…which is logit 0's entry, not the saturated one"
    );
    assert_eq!(
        reference_lut(T_DEPLOYED)[128],
        128,
        "logit 0's entry is the coin flip"
    );
    // with neither clamp nor mask the read is out of bounds
    assert!(
        biased >= 256,
        "an unmasked index of {biased} is out of bounds"
    );
    // the real lookup: the clamp saturates first, so the last entry is read
    assert_eq!(lut_index(acc, 6), 255);
}

#[test]
fn r4d_the_table_is_the_calibrated_reference() {
    let lut = reference_lut(T_DEPLOYED);
    for w in lut.windows(2) {
        assert!(w[0] <= w[1], "not monotone: {} then {}", w[0], w[1]);
    }
    assert_eq!(lut[0], 0, "k = -128 saturates to 0");
    assert_eq!(lut[255], 255, "k = 127 saturates to 255");
    // 255·σ(0) = 127.5 — rounds to 128 (half-to-even and half-away agree)
    assert_eq!(lut[128], 128, "k = 0 → 127.5 → 128");
    for k in 1..=127i32 {
        let a = lut[(k + 128) as usize] as u32;
        let b = lut[(128 - k) as usize] as u32;
        assert!(
            a.abs_diff(255 - b) <= 1,
            "symmetry σ(-x) = 1 − σ(x) broken at k {k}: {a} vs {b}"
        );
    }
    for (i, &v) in lut.iter().enumerate() {
        let exact = 255.0 * sigmoid((i as f64 - 128.0) / (8.0 * T_DEPLOYED));
        assert!(
            (v as f64 - exact).abs() <= 0.5 + 1e-9,
            "entry {i}: {v} is not the reference rounded to a level ({exact})"
        );
    }
}

#[test]
fn r4e_the_regime_arm_approximate_by_construction() {
    let lut = reference_lut(T_DEPLOYED);
    let bin = 1.0 / (8.0 * T_DEPLOYED);
    // at the bin centres the only error is the output rounding: <= 1/510
    let mut worst_centre = 0.0f64;
    for k in -128i32..=127 {
        let approx = lut[(k + 128) as usize] as f64 / 255.0;
        worst_centre = worst_centre.max((approx - sigmoid(k as f64 * bin)).abs());
    }
    assert!(
        worst_centre <= 1.0 / 510.0 + 1e-9,
        "bin-centre error {worst_centre} exceeds the output quantum"
    );
    // between the bins the table is a step function under a slope <= 1/4:
    // one output quantum plus half a bin of that slope bounds the error
    let bound = 1.0 / 510.0 + 0.5 * bin * 0.25;
    let mut worst_between = 0.0f64;
    for i in 0..=8192 {
        let x = -16.0 + 32.0 * i as f64 / 8192.0;
        let k = (x / bin).round().clamp(-128.0, 127.0) as i32;
        let approx = lut[(k + 128) as usize] as f64 / 255.0;
        worst_between = worst_between.max((approx - sigmoid(x)).abs());
    }
    assert!(
        worst_between <= bound + 1e-9,
        "between-bin error {worst_between} exceeds {bound}"
    );
    // and it is NOT the float sigmoid: across the axis the table agrees
    // bit-for-bit with the float only where the float lands on a level
    let mut equal = 0usize;
    let total = 4096;
    for i in 0..total {
        let x = -16.0 + 32.0 * i as f64 / total as f64;
        let k = (x / bin).round().clamp(-128.0, 127.0) as i32;
        let approx = lut[(k + 128) as usize] as f64 / 255.0;
        if approx.to_bits() == sigmoid(x).to_bits() {
            equal += 1;
        }
    }
    assert!(
        equal < total / 16,
        "the table matched the float sigmoid bit-for-bit at {equal}/{total} points — \
         it is not approximate as the rule states"
    );
}

#[test]
fn r4f_the_integer_only_build_arm() {
    let reference = reference_lut(T_DEPLOYED);
    let built = integer_lut();
    for (i, (b, r)) in built.iter().zip(reference.iter()).enumerate() {
        assert!(
            b.abs_diff(*r) <= 1,
            "entry {i}: integer build {b} vs reference {r}"
        );
    }
    // the builder's own shape: monotone, saturated at both ends
    for w in built.windows(2) {
        assert!(
            w[0] <= w[1],
            "integer table not monotone: {} then {}",
            w[0],
            w[1]
        );
    }
    assert_eq!((built[0], built[128], built[255]), (0, 128, 255));
}

#[test]
fn r4g_the_comparator_arm_same_bytes_other_timing() {
    // the per-call soft-float path and the table compute the SAME byte for
    // every logit in the domain — the table changes WHEN the math runs (once
    // per entry, off the target), not WHAT it computes
    let lut = integer_lut();
    for logit in -128i32..=127 {
        assert_eq!(
            sigmoid_softfloat_per_call(logit),
            lut[(logit + 128) as usize],
            "logit {logit}: the per-call path and the table disagree"
        );
    }
}

/// The liveness witness: every arm above ran in this binary.
#[test]
fn b436_all_fixture_arms_ran() {
    r4a_clamp_is_the_range_proof();
    r4b_the_mask_is_a_noop_by_construction();
    r4c_tampered_without_the_clamp_the_read_is_wrong_but_in_range();
    r4d_the_table_is_the_calibrated_reference();
    r4e_the_regime_arm_approximate_by_construction();
    r4f_the_integer_only_build_arm();
    r4g_the_comparator_arm_same_bytes_other_timing();
}
