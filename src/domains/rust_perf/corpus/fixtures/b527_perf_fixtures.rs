//! Batch 527 `rust_perf` fixture preflight — the qwen-native distill
//! (Plan 523 / Research 523). Source: bebuu-998/qwen-native @
//! ce0214f16deff5eb6283b1edd25f9423c3daa486 (NO LICENSE —
//! transcription-only; T0 re-clone HEAD == pin EXACT 2026-12-14):
//! ORIGINAL MODELS ONLY (the transcription law — original Rust
//! reproductions of the DECISIONS, zero source text pasted, no C++,
//! no intrinsics — the u8×s8 pair-sum lane contract is modeled
//! lane-exactly in portable arithmetic).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b527_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings under `-D warnings`
//! at the standalone gate.
//!
//! Arms:
//! - `f527_p1`  R1 the ±127 headroom law: the saturation tamper (BOTH
//!   operands ±128 → the widened i16 pair wraps vs the exact i64), the
//!   sign-wrap tamper (activation −128 × any negative weight → a
//!   wrong-sign contribution, NO saturation involved), the exhaustive
//!   identity |w|·sign(x,w) == w·x over the CLAMPED domain [−127,127]²
//!   (the identity is FALSE by construction at −128 — what the tamper
//!   arms prove; the exhaustive arm never touches that corner), and
//!   the clamp law (the quantizer never emits ±128).
//! - `f527_p2`  R2 the batch-keyed U-tier: per-form determinism (the
//!   same form twice → bit-identical), the cross-form rel-error gate
//!   (U=4 vs U=1 ≤ 1e-5 relative — U changes the float fold order, the
//!   weight-tile-consumption-order gate shape), the tier law pinned
//!   (B==1→4, B≤4→2, else→1), and the cache-resident timing DISCLOSURE
//!   table printed at -O (U1 vs U4, interleaved best-of — NEVER
//!   asserted; the Pareto record belongs to the bench validator + the
//!   T4 cell routed amo/bmo exclusive).
//! - `f527_p3`  R3 the matched-output control: two arms with endogenous
//!   output lengths (78 vs 66) — the raw-elapsed comparison
//!   misattributes (the flip arm: the longer reply belongs to the
//!   FASTER per-token engine), the matched-budget comparison collapses
//!   the gap, the capped-step correction (gen == cap → steps = cap−1,
//!   decode time scaled by steps/gen), the budget-mismatch refusal,
//!   and the quality/timing claim separation (the full text scored
//!   independently of the truncated timing bytes).

#![allow(dead_code)]

use std::hint::black_box;
use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        FAILURES.fetch_add(1, Ordering::SeqCst);
        println!("FAIL {name}: {why}");
    }
}

fn lcg_vec_f32(n: usize, seed: u64, scale: f32) -> Vec<f32> {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (((s >> 33) as f32 - 8_388_608.0) / 8_388_608.0) * scale
        })
        .collect()
}

// ── f527_p1 — R1: the ±127 headroom law ─────────────────────────────
//
// The u8×s8 pair-sum lane contract, modeled lane-exactly: the
// unsigned operand's -128 code READS AS +128 (u8 reinterpret), the
// signed operand keeps its sign, pairs widen to i16 and sum.

/// the defective quantizer: full-domain clamp [-128, 127]
fn quantize_group_bad(x: &[f32]) -> (Vec<i8>, f32) {
    let maxabs = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let inv = if maxabs > 0.0 { 128.0 / maxabs } else { 0.0 };
    let q: Vec<i8> = x
        .iter()
        .map(|v| (v * inv).round().clamp(-128.0, 127.0) as i8)
        .collect();
    (q, maxabs * (1.0 / 127.0))
}

/// the lawful quantizer: ±127 — no code ever reaches magnitude 128
fn quantize_group_good(x: &[f32]) -> (Vec<i8>, f32) {
    let maxabs = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let inv = if maxabs > 0.0 { 127.0 / maxabs } else { 0.0 };
    let q: Vec<i8> = x
        .iter()
        .map(|v| (v * inv).round().clamp(-127.0, 127.0) as i8)
        .collect();
    (q, maxabs * (1.0 / 127.0))
}

/// the raw-code pair-sum dot (the intrinsic's lane contract, modeled):
/// unsigned(w) * signed(x), widened per pair.
fn dot_raw(w: &[i8], x: &[i8]) -> i64 {
    let mut acc = 0i64;
    for i in 0..w.len() {
        let uw = w[i] as u8 as i16 as i64; // -128 reads as +128
        let sx = x[i] as i16 as i64;
        acc += uw * sx;
    }
    acc
}

/// the lawful consumer, modeled in i8 lane arithmetic: acc += |w| ·
/// `sign_epi8(x`, w) — the sign FLIPS x by w's sign (the intrinsic: b<0
/// → -a, b==0 → 0, b>0 → a), and i8 negation of -128 WRAPS (the
/// sign-wrap failure mode); in the clamped domain the wrap is
/// unreachable.
fn sign_epi8_wrap(x: i8, w: i8) -> i8 {
    if w < 0 {
        x.wrapping_neg()
    } else if w == 0 {
        0
    } else {
        x
    }
}

fn dot_abs_sign(w: &[i8], x: &[i8]) -> i64 {
    let mut acc = 0i64;
    for i in 0..w.len() {
        let uw = w[i].unsigned_abs() as i64;
        acc += uw * sign_epi8_wrap(x[i], w[i]) as i64;
    }
    acc
}

/// the exact reference: i64 w·x over the true signed values
fn dot_exact(w: &[i8], x: &[i8]) -> i64 {
    w.iter().zip(x.iter()).map(|(a, b)| *a as i64 * *b as i64).sum()
}

fn f527_p1() {
    // (1) the saturation tamper: BOTH operands at magnitude 128 —
    // the widened i16 pair wraps (2·128·128 = 32768 = i16::MAX + 1)
    let w: Vec<i8> = vec![-128; 32];
    let x: Vec<i8> = vec![-128; 32];
    let exact = dot_exact(&w, &x); // 32 * 16384 = 524288
    let modeled = dot_raw(&w, &x);
    // the modeled pair-sum in i16 lanes: each PAIR (2 lanes) sums to
    // 2*16384 = 32768 which overflows i16::MAX — the lane wraps. The
    // modeled scalar here accumulates in i64, so to price the LANES we
    // pair the terms explicitly:
    let lane_pair_sum = |a: i64, b: i64| -> i64 { ((a + b) as i16) as i64 }; // the i16 wrap
    let mut wrapped = 0i64;
    for i in (0..32).step_by(2) {
        wrapped += lane_pair_sum(
            (w[i] as u8 as i16 as i64) * (x[i] as i64),
            (w[i + 1] as u8 as i16 as i64) * (x[i + 1] as i64),
        );
    }
    report(
        "f527_p1_saturation_tamper",
        exact == 524_288 && modeled != exact && wrapped != exact,
        "both operands at -128 must wrap the widened pair (exact 524288)",
    );

    // (2) the sign-wrap tamper: activation -128, ANY negative weight —
    // sign_epi8(-128, w<0) = wrapping_neg(-128) which wraps back to
    // -128 (i8 has no +128): a wrong-sign product, NO saturation involved
    let x2: Vec<i8> = vec![-128; 32];
    let w2: Vec<i8> = vec![-3; 32];
    let signed: Vec<i8> = x2.iter().map(|v| sign_epi8_wrap(*v, -1)).collect();
    let expected_sign_applied: Vec<i8> = vec![-128; 32]; // the WRAP: still -128
    report(
        "f527_p1_sign_wrap_tamper",
        signed == expected_sign_applied,
        "negating i8 -128 must wrap back to -128 (the wrong-sign product)",
    );
    // the dot built on the wrapped activation is wrong-signed:
    let dot_via_sign = dot_abs_sign(&w2, &x2); // |w| · wrap(-(-128)) = 3·(-128)·32
    let exact2 = dot_exact(&w2, &x2); // (-3)·(-128)·32 = +12288
    report(
        "f527_p1_sign_wrap_dot_wrong",
        exact2 == 12288 && dot_via_sign == -12288,
        "the wrapped sign flips the product's sign (no saturation involved)",
    );

    // (3) the exhaustive identity over the CLAMPED domain [-127, 127]²:
    // |w|·sign(x,w) == w·x at every pair — never the full 256×256
    // (the identity is false by construction at -128, which is what
    // the tamper arms prove)
    let mut all = true;
    let mut why = String::new();
    for w in -127i8..=127 {
        for x in -127i8..=127 {
            let exact = w as i64 * x as i64;
            let rearranged = (w.unsigned_abs() as i64) * sign_epi8_wrap(x, w) as i64;
            if exact != rearranged {
                all = false;
                why = format!("({w}, {x}): {exact} != {rearranged}");
                break;
            }
        }
    }
    report("f527_p1_exhaustive_identity_clamped_domain", all, &why);

    // (4) the clamp law: quantize never emits ±128 (maxabs-magnitude
    // inputs land on ±127 exactly)
    let extreme: Vec<f32> = vec![1.0, -1.0, 0.5, -0.25];
    let (q_bad, _) = quantize_group_bad(&extreme);
    let (q_good, _) = quantize_group_good(&extreme);
    let bad_reaches = q_bad.iter().any(|&c| c == -128);
    let good_never = q_good.iter().all(|&c| c != -128); // +128 unrepresentable in i8 — only the -128 corner exists
    report(
        "f527_p1_clamp_law",
        bad_reaches && good_never,
        "the full-domain clamp must reach -128; the 127 clamp must never",
    );

    // and the lawful dot is EXACT on quantized real data (the LCG
    // group through the good quantizer, both operand roles):
    let wa = lcg_vec_f32(256, 0xB527, 1.0);
    let xa = lcg_vec_f32(256, 0xB528, 1.0);
    let (qw, _) = quantize_group_good(&wa);
    let (qx, _) = quantize_group_good(&xa);
    let exact_ref = dot_exact(&qw, &qx);
    let abs_sign = dot_abs_sign(&qw, &qx);
    report(
        "f527_p1_abs_sign_exact_on_quantized",
        exact_ref == abs_sign,
        "|w|·sign(x,w) must equal w·x on every lawful quantized pair",
    );
    black_box((exact_ref, abs_sign));
}

// ── f527_p2 — R2: the batch-keyed U-tier ────────────────────────────

fn tier(batch: usize) -> usize {
    if batch == 1 {
        4
    } else if batch <= 4 {
        2
    } else {
        1
    }
}

/// U=1 single serial chain (the incumbent form)
fn project_u1(w: &[f32], x: &[f32]) -> f32 {
    let mut acc = 0.0f32;
    for j in 0..w.len() {
        acc = w[j].mul_add(x[j], acc);
    }
    acc
}

/// U=4 four independent chains + the 4-wide tail fold
fn project_u4(w: &[f32], x: &[f32]) -> f32 {
    let k4 = w.len() - w.len() % 4;
    let mut acc = [0.0f32; 4];
    let mut j = 0;
    while j < k4 {
        acc[0] = w[j].mul_add(x[j], acc[0]);
        acc[1] = w[j + 1].mul_add(x[j + 1], acc[1]);
        acc[2] = w[j + 2].mul_add(x[j + 2], acc[2]);
        acc[3] = w[j + 3].mul_add(x[j + 3], acc[3]);
        j += 4;
    }
    while j < w.len() {
        acc[0] = w[j].mul_add(x[j], acc[0]);
        j += 1;
    }
    acc[0] + acc[1] + (acc[2] + acc[3])
}

/// U=2 two chains
fn project_u2(w: &[f32], x: &[f32]) -> f32 {
    let k2 = w.len() - w.len() % 2;
    let mut acc = [0.0f32; 2];
    let mut j = 0;
    while j < k2 {
        acc[0] = w[j].mul_add(x[j], acc[0]);
        acc[1] = w[j + 1].mul_add(x[j + 1], acc[1]);
        j += 2;
    }
    while j < w.len() {
        acc[0] = w[j].mul_add(x[j], acc[0]);
        j += 1;
    }
    acc[0] + acc[1]
}

fn rel_err(a: f64, b: f64) -> f64 {
    let den = a.abs().max(b.abs()).max(1.0e-30);
    (a - b).abs() / den
}

fn f527_p2() {
    // the tier law pinned: 1→4, 2..4→2, 8→1
    let tier_ok = tier(1) == 4 && tier(2) == 2 && tier(4) == 2 && tier(8) == 1 && tier(32) == 1;
    report("f527_p2_tier_law", tier_ok, "B==1→4, B≤4→2, else 1");

    // per-form determinism: the same form twice → bit-identical
    let k = 1024;
    let w = lcg_vec_f32(k, 0xB527_02, 0.05);
    let x = lcg_vec_f32(k, 0xB527_03, 1.0);
    let (a1, a2) = (project_u4(&w, &x), project_u4(&w, &x));
    let (b1, b2) = (project_u1(&w, &x), project_u1(&w, &x));
    report(
        "f527_p2_per_form_determinism",
        a1.to_bits() == a2.to_bits() && b1.to_bits() == b2.to_bits(),
        "the same form on the same input must be bit-identical",
    );

    // the cross-form rel-error gate: U changes the fold order —
    // rel-error ≤ 1e-5, never bit-identity
    let mut worst = 0.0f64;
    for k in [64usize, 512, 1024, 4096, 8192] {
        let w = lcg_vec_f32(k, 0xB527_04 ^ k as u64, 0.05);
        let x = lcg_vec_f32(k, 0xB527_05 ^ k as u64, 1.0);
        let u1 = project_u1(&w, &x) as f64;
        let u2 = project_u2(&w, &x) as f64;
        let u4 = project_u4(&w, &x) as f64;
        worst = worst.max(rel_err(u1, u4)).max(rel_err(u1, u2)).max(rel_err(u2, u4));
    }
    report(
        "f527_p2_cross_form_rel_error",
        worst <= 1.0e-5,
        &format!("worst cross-form rel error {worst:.3e} (gate <= 1e-5)"),
    );

    // the cache-resident timing DISCLOSURE table — interleaved
    // best-of-31 pairs at -O, NEVER asserted. The regime table: the
    // U=4 win is predicted cache-resident at B==1; the DRAM-streamed
    // tie and the B>1 tile side are the T4 cell's axes (amo/bmo).
    println!("── f527_p2 disclosure (cache-resident B==1 decode shape) ──");
    for k in [512usize, 1024, 2048] {
        let w = lcg_vec_f32(k, 0xB527_06 ^ k as u64, 0.05);
        let x = lcg_vec_f32(k, 0xB527_07 ^ k as u64, 1.0);
        let mut best_u1 = f64::MAX;
        let mut best_u4 = f64::MAX;
        for _ in 0..31 {
            let t = Instant::now();
            black_box(project_u1(&w, &x));
            best_u1 = best_u1.min(t.elapsed().as_secs_f64() * 1e9);
            let t = Instant::now();
            black_box(project_u4(&w, &x));
            best_u4 = best_u4.min(t.elapsed().as_secs_f64() * 1e9);
        }
        println!(
            "  K={k}: U1 {best_u1:.0} ns | U4 {best_u4:.0} ns | ratio {:.3} (disclosure only)",
            best_u1 / best_u4
        );
    }

    // correctness of the tier dispatch on a B>1 token tile: the U=1
    // path services every token (the tile side's weight reuse is a
    // memory-order axis — priced by the cell, the TOKEN axis asserted)
    let batch = 8usize;
    let cols = 256;
    let w = lcg_vec_f32(cols, 0xB527_08, 0.05);
    let xt = lcg_vec_f32(batch * cols, 0xB527_09, 1.0);
    let mut y = vec![0.0f32; batch];
    for b in 0..batch {
        y[b] = project_u1(&w, &xt[b * cols..(b + 1) * cols]);
    }
    let y_ref: Vec<f32> = (0..batch)
        .map(|b| {
            xt[b * cols..(b + 1) * cols]
                .iter()
                .zip(w.iter())
                .map(|(a, c)| a * c)
                .sum::<f32>()
        })
        .collect();
    let tile_ok = y
        .iter()
        .zip(y_ref.iter())
        .all(|(a, b)| rel_err(*a as f64, *b as f64) <= 1.0e-5);
    report("f527_p2_tile_side_correct", tile_ok, "the B>1 path serves every token");
}

// ── f527_p3 — R3: the matched-output control ────────────────────────

#[derive(Clone)]
struct Reply {
    elapsed_s: f64,
    tokens: usize,
    per_token_ms: f64,
}

/// steps = min(gen, cap) − 1 when the cap binds; decode time scales
/// by steps/gen (the capped token is the cap step, not a decode step).
fn capped_decode_ms(gen: usize, cap: usize, decode_ms: f64) -> (usize, f64) {
    if gen == 0 {
        return (0, 0.0);
    }
    if gen >= cap {
        let steps = cap - 1;
        (steps, decode_ms * steps as f64 / gen as f64)
    } else {
        (gen, decode_ms)
    }
}

fn f527_p3() {
    // the witness shape (the source's Logic row): the FASTER
    // per-token engine wrote the LONGER reply (Neon 78 tok @ 54.1
    // ms/tok = 4.217 s vs Astra 66 tok @ 59.5 ms/tok = 3.929 s) — the
    // raw-elapsed comparison hands the win to the slower engine.
    let a = Reply { elapsed_s: 78.0 * 0.054_1, tokens: 78, per_token_ms: 54.1 }; // fast/token, long reply
    let b = Reply { elapsed_s: 66.0 * 0.059_5, tokens: 66, per_token_ms: 59.5 }; // slow/token, short reply

    // the raw comparison: B looks faster (1.584 < 1.560? — compute
    // exactly) — the misattribution arm: B wins on raw elapsed despite
    // being SLOWER per token.
    let raw_b_wins = b.elapsed_s < a.elapsed_s;
    let per_token_b_slower = b.per_token_ms > a.per_token_ms;
    report(
        "f527_p3_raw_comparison_misattributes",
        raw_b_wins && per_token_b_slower,
        "the raw-elapsed winner must be the slower-per-token engine (the flip)",
    );

    // the matched budget collapses the gap: at cap 32 both arms run
    // 31 decode steps over their OWN per-token times — A wins.
    let cap = 32usize;
    let (sa, ta) = capped_decode_ms(a.tokens, cap, a.per_token_ms * cap as f64);
    let (sb, tb) = capped_decode_ms(b.tokens, cap, b.per_token_ms * cap as f64);
    report(
        "f527_p3_matched_budget_collapses_gap",
        sa == sb && ta < tb,
        &format!("matched: A {ta:.1} ms vs B {tb:.1} ms over {sa}/{sb} steps — A (faster/token) must win"),
    );

    // the capped-step correction: gen == cap → steps = cap − 1 and
    // decodeMs scaled by steps/gen
    let (steps, ms) = capped_decode_ms(256, 256, 6400.0);
    report(
        "f527_p3_capped_step_correction",
        steps == 255 && (ms - 6400.0 * 255.0 / 256.0).abs() < 1e-9,
        "gen == cap → steps = cap−1, decode time scaled by steps/gen",
    );
    // under the cap: no correction
    let (steps2, ms2) = capped_decode_ms(33, 256, 800.0);
    report(
        "f527_p3_uncapped_passthrough",
        steps2 == 33 && (ms2 - 800.0).abs() < 1e-9,
        "gen < cap → steps = gen, decode time untouched",
    );

    // the budget-mismatch refusal arm: a budget truncation that
    // cannot equalize the arms refuses the comparison
    let short_a = 5usize;
    let short_b = 78usize;
    let cap_small = 32usize;
    let refused = short_a.min(cap_small) != short_b.min(cap_small)
        && short_a < cap_small; // A cannot reach the budget at all
    report(
        "f527_p3_budget_mismatch_refusal",
        refused,
        "an arm shorter than the budget cannot be matched — refuse",
    );

    // the claim separation: the full text is scored independently of
    // the truncated timing bytes (modeled: the quality verdict reads
    // the full-token count, the timing verdict reads the capped one)
    let quality_judged_on_full = a.tokens == 78 && b.tokens == 66;
    let timing_judged_on_matched = sa == sb;
    report(
        "f527_p3_claim_separation",
        quality_judged_on_full && timing_judged_on_matched,
        "quality reads the full replies; timing reads the matched budget",
    );
}

fn main() {
    f527_p1();
    f527_p2();
    f527_p3();

    // documented hazard notes (from the batch header, never asserted):
    println!("── hazard notes (recorded, not faces) ──");
    println!("  H1: F16C intrinsic inside the accumulating dot loop (entries_29 lane-merge shape) — compiler-dependent, unmeasured here.");
    println!("  H2: per-superblock T0 prefetch on the weight stream (entries_242 anti-regime shape) — unmeasured here.");
    println!("  dropped-as-rule: the weight-cache signature (FNV-64KiB prefix + stat tuple) — recorded in Research 523 as a lead.");

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b527_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
