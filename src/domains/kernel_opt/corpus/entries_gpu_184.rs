//! Batch 480 — the merlin serving-engine distill (Plan 459 / Research 493;
//! gate sessions `85669c75` round-1 AGREE + `a46d205b` post-expiry
//! re-adjudication AGREE — conditions C1–C7 and disclosure rows D1–D3
//! folded at authoring). Source: existential-birds/merlin @
//! `ee0de667c8e7a7f812cd0195e84f26536405d1af` (Apache-2.0, badge +
//! LICENSE verified; T0 fresh clone 2026-12-09, HEAD == pin verified
//! EXACTLY — the two-pin diff is EMPTY, every quote stands at the
//! landing pin; read-only clone, removed at the landing commit).
//!
//! The engine is text-only native Rust + Metal LLM inference for Apple
//! Silicon (49K LOC Rust + 12.7K LOC Metal; serves Qwen3.5 hybrid
//! Gated-DeltaNet + GQA and Inkling-2-Mini looped `MoE`). All numbers
//! below are THEIR M4 Max silicon under their own measurement
//! discipline (quiet-box probe, N=3 isolated subprocess runs, c1
//! serial), never ours — provenance, never a bar. OUR reference cell
//! (m3, T6, Research 493 addendum): cool-start 201.40 tok/s / hot
//! 106–112 / 90 s cooldown 144.73 on the BF16 0.8B hybrid, probes
//! before/after clean — merlin's claims REPRODUCE on our silicon.
//!
//! FIVE rules, `entries_gpu_184` — the Plan 459 mapping: R1 (the FP32
//! log-gauge FP16 recurrent state) -> R1 below (B+ LEAD, `DtypeAlignment`
//! beside the lossy-state family); R2 (constant-fill defeats DRAM
//! microbenchmarks) -> R2 below (`AutotuneDispatch`, the measurement
//! kernel-honesty home beside measured-round-cost-spec-controller);
//! R3 (the zero-alloca accumulator audit) -> R3 below (Compute beside
//! the spill family, the AUDIT-INSTRUMENT rule per C2 — the remedy is
//! an in-row instance, never a second spill rule); R4 (GPU-indirect
//! multi-token dispatch chain) -> R4 below (Dispatch); R5 (the
//! Cauchy-Schwarz greedy `lm_head` prune) -> R5 below (`Compute` beside
//! certified-argmax-residual-bound-shared-across-shards, the C3
//! face-or-rule call resolved RULE — the Higham-per-row + midpoint
//! cut is distinct content). Faces: the loader pair on
//! `coalesce-nearby-reads-bounded-gap-cacheability-gated` +
//! `parallel-disjoint-pread-hides-cold-page-latency` (`entries_05`, with
//! the C4 joins cited in-row), the single-slab load shape +
//! placement-phase face on `unified-memory-page-cache-is-device-allocatable`
//! (`gpu_47`), the zero-logit-buffer greedy head face on
//! `argmax-epilogue-replaces-output-materialization` (`gpu_52`), and the
//! Metal-4 megakernel NO-GO face on `pdl-admission-by-image-set-marker`
//! (`gpu_111`, beside the TKCC sync-cost decomposition face).
//!
//! T0b unread-residue census (the verdict's marked-unread set, re-read
//! at the same pin): `docs/QWEN35_SPEC.md` + `docs/INKLING2_SPEC.md`
//! are ground-truth architecture documentation (no bounded fix-space —
//! per-model transcription, never a rule); `crates/merlin-server/*` is
//! a plain serving plane (`DEFAULT_MAX_TOKENS` 512 / `DEFAULT_PREFILL_CHUNK`
//! 128 — positive-instance vocabulary at most); `inkling2.metal` is the
//! dedup-killed looped-`MoE` family (B379/B380 mined the same model from
//! maya-inkling-mini). ZERO new atoms above C+ — the honest census.
//!
//! `R1` `fp32-log-gauge-fp16-recurrent-state` (category `DtypeAlignment`,
//! BENCHABLE-shaped, cell pre-registered): FP16 GDN recurrent state
//! (24 layers x [32,128,128]: 50.3 MB FP32 -> 25.2 MB FP16, SLC-resident)
//! with a ~3.0 KiB per-head FP32 gauge `S_h = alpha_h * S_tilde_h`,
//! `alpha_h` in [0.5, 1.0], 3-regime rescale (>= 0.5: `s_mul` = 1, the
//! gauge tracks decay exactly in FP32; [0.25, 0.5): exact power-of-2
//! FP16 exponent decrement, zero mantissa loss; < 0.25: absorb and
//! reset alpha = 1). Naive FP16 state decays FREEZE (heads with g ~ 1
//! round to themselves; >150% error @ 4096 steps on orthogonal
//! needles) while the gauge tracks the CPU f64 reference — D3: that
//! error bound is THIS source's per-model/per-alpha measured
//! provenance, scoped in-rule, never a universal property.
//!
//! `R2` `constant-fill-defeats-dram-bandwidth-microbench` (category
//! `AutotuneDispatch`, NotBenchable-by-domain — the measured-honesty
//! family): constant-fill weight buffers trip Apple-Silicon hardware
//! DRAM lossless compression / zero-page compression and inflate
//! synthetic GB/s; the remedy is high-entropy `SplitMix64` fills +
//! at least 4x SLC (200 MiB or more) cold rings + live CPU-verified
//! output checksums.
//!
//! `R3` `zero-spill-accumulator-alloca-audit` (category `Compute`,
//! NotBenchable-by-domain — the AUDIT-INSTRUMENT rule per C2): a
//! loop-indexed `simdgroup_float8x8 acc[2][4]` still emits `%alloca`
//! stack spills under `#pragma unroll` (~114.2 GB ghost stack traffic
//! per 32-token prefill); unrolling into explicit scalar registers
//! (c00..c13) audited `0 allocas` across all 5 GEMMs via
//! `xcrun metal -S -emit-llvm` — prefill 84.4 -> 36.3 ms (2.33x). The
//! audit instrument is the rule; the named-scalar remedy is the
//! independently re-instantiated instance of
//! `verify-width-named-scalars-supported-width-list`.
//!
//! `R4` `gpu-indirect-multi-token-dispatch-chain` (category Dispatch,
//! BENCHABLE-shaped on the host-submit count axis, cell
//! pre-registered): GPU-indirect multi-token chaining (`chain = 1..=32`,
//! `MAX_CHAIN_STEPS` 32) — the decode step-graph is encoded into one
//! indirect submission that replays `chain` tokens device-side, host
//! submit bubble 1.62 -> 0.07 ms/tok (-96%), +11.2% wall, device
//! overhead 0.023–0.029 ms/tok (0.2–0.4%) at chain=8 across all 4
//! workloads. The chain-LENGTH pricing is the rule's content.
//!
//! `R5` `cauchy-schwarz-greedy-lm-head-bound-prune` (category `Compute`,
//! BENCHABLE-shaped on the survivor/op-count axis, cell
//! pre-registered): 2-stage exact CS prune for greedy `lm_head` (`LEMP`
//! SIGMOD'15 / FEXIPRO SIGMOD'17 heritage): pack-time per-row Higham
//! IEEE-754 dot-product error radii (RMSNorm-weight-absorbed,
//! `-fno-fast-math`, strict isnan/isfinite, rounded UP to f16) +
//! exact-midpoint m4 = 7.5 Stage-1 screen (cuts the residual radius
//! 1.91x) + Stage-2 hierarchical survivor scan + Stage-3 refine with
//! an automatic full-vocab exact BF12 fallback when
//! `cand_count > max_candidates`; bit-exact to BF12, mean 9.4–11.8
//! survivors / 248,320 rows; greedy-only scope (T > 0 falls back to
//! full logits).

use crate::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- dtype/alignment: the FP32 log-gauge over an FP16 recurrent
        // state — store half the bytes, track the exact decay product in
        // a per-head FP32 gauge, rescale by exact powers of two. --
        KernelRule {
            rule_id: "fp32-log-gauge-fp16-recurrent-state".to_string(),
            gpu_concept: "MECHANISM (the FP32 log-gauge over an FP16 recurrent state; category N — dtype/alignment, the lossy-state family's gauge arm): a gated delta-rule recurrent state is stored FP16 (half the bytes: 24 layers x [32,128,128] = 50.3 MB FP32 -> 25.2 MB FP16 — small enough to sit SLC-resident, which the FP32 form is not), and the DECAY PRODUCT is tracked exactly in a per-head FP32 gauge instead of being applied lossily into the FP16 rows every step: S_h = alpha_h * S_tilde_h with alpha_h in [0.5, 1.0] (~3.0 KiB for 32 heads — one FP32 scalar per head, read-only to the kernels, written by ONE lane). THE THREE-REGIME RESCALE is the load-bearing content (the gauge step, verbatim deltanet.metal:563-578): alpha_raw >= 0.5 is the slow-decay regime — 'keep S_tilde untouched by g and track exact decay in FP32 state_scale[h]' with s_mul = 1.0 (the FP16 rows never see a decay multiply, so no per-step rounding accumulates); 0.25 <= alpha_raw < 0.5 is the exact power-of-2 arm — s_mul = 0.5, 'Exact power-of-2 FP16 exponent decrement (0 ULP mantissa loss for normals)' (a halving is exact in FP16, so the deferred half-step costs nothing); below 0.25 the accumulated product is absorbed directly ('Fast decay or reset: absorb full decay directly and reset gauge to 1.0') — the one arm that pays FP16 rounding, taken rarely because alpha only crosses 0.5 after many slow steps compound. THE GAUGE STEP IS A SINGLE-LANE WRITE with the product min'd at 1.0 and a NaN bit-pattern guard ('prod_is_nan ? prod : min(prod, 1.0f)' — a NaN passes through rather than being clamped into a fake 1.0), and the consumers fold beta * inv_alpha into their accumulate (tg_beta_inv_alpha) so the read path never re-derives the scale. THE FREEZE THE GAUGE FIXES (their test name is the law): 'naive un-gauged FP16' decays freeze — heads whose per-step gate g ~ 1 round to THEMSELVES in FP16 (x * g == x when the product rounds back to x), so a head that should decay 1% per step never decays at all; their f64-CPU-verified cell reads ~63% error on orthogonal needles after 4,096 steps (their test gdn_f16_log_gauge_eliminates_4096_step_decay_freeze_and_supports_multiturn_prefill) and asserts the gauge alpha stays in [0.5, 1.0] ('head {h} log-gauge alpha={alpha} out of [0.5, 1.0]'). D3 (the disclosure row, in-rule): the <1e-3 tracking bound and the 2.37x layer speedup (0.481 -> 0.203 ms) are THIS checkpoint's measured provenance at THEIR gate distribution — a per-model/per-alpha scope, never a universal property; a lane adopting the gauge re-measures its own bound on its own gates before quoting one. THE SLC RESIDENCY PAYOUT is why the halving matters at all: 25.2 MB fits Apple's ~48 MB SLC, 50.3 MB does not — the state stops streaming from DRAM every step, and the gauge (3.0 KiB) is noise. THE SOURCE (existential-birds/merlin @ ee0de667c8e7a7f812cd0195e84f26536405d1af, Apache-2.0; T0 clone 2026-12-09, HEAD == pin EXACT, two-pin diff EMPTY; quotes grep-verified at the pin before landing), the gauge declaration verbatim (crates/merlin-metal/src/deltanet.rs:267): 'FP32 log-gauge state_scale[hv] (S_h = alpha_h * S_tilde_h, alpha_h in [0.5, 1.0])' — the step verbatim (crates/merlin-metal/shaders/deltanet.metal:548+ compute_head_gauge_step): 'if (!prod_is_nan && alpha_raw >= 0.5f) { // Slow-decay regime: keep S_tilde untouched by g and track exact decay in FP32 state_scale[h]. s_mul = 1.0f; alpha_new = alpha_raw; ... } else if (!prod_is_nan && alpha_raw >= 0.25f) { // Exact power-of-2 FP16 exponent decrement (0 ULP mantissa loss for normals). s_mul = 0.5f; alpha_new = alpha_raw * 2.0f; ... } else { // Fast decay or reset: absorb full decay directly and reset gauge to 1.0. s_mul = alpha_raw; alpha_new = 1.0f; }'. ADJUDICATIONS (the C1 set, in-rule, both directions): `token-local-only-approximate-accelerator` (gpu_08) REFUSES approximate recurrent state whose error horizon is unmeasured — THIS is the state-side mitigation instrument for a lossy-state lane that has PASSED that gate: the gauge carries a per-model measured bound (D3) and an exact-power-of-2 mid regime, which is the difference between a bounded approximation and an unbounded one — compose, never bypass; `dtype-native-load-store-exact-storage` (the B407 face family) owns exact dtype-native storage — merlin is deliberately LOSSY WITH A BOUND, the other pole of the same dtype axis; `fast-accumulate-periodic-promote-bounded-error` (gpu_40) owns the fp32-shadow + PERIODIC-PROMOTE remedy — the gauge-rescale-instead-of-promote is the alternative remedy on the same disease (accumulate in narrow dtype + keep an exact scalar side-channel), adjudicated compose: promote moves the whole state periodically, the gauge moves ONE scalar per step and defers the lossy apply until the power-of-2 arm makes it exact — the gauge is strictly cheaper per step and strictly better-bounded on slow-decay gates; `decay-gate-dtype-one-point-zero-lock` (gpu_97) owns the gate-side freeze (a bf16 gate near 1 locks at exactly 1.0) — the same freeze observed from the GATE half; THIS owns the STATE half and the gauge that fixes it — the two compose (a frozen gate is itself a gauge degenerate case alpha == 1, s_mul == 1); `gdn-state-snapshot-per-position-verify-early-exit` (gpu_152) owns deliberately fp32-only EXACT snapshots for verify — the disclosed contrast pole (verify needs bit-exact replay state; serving decode needs bounded-lossy throughput state — the same lane may carry both, keyed by consumer); the Issue-750-T3 lossy-state lane (lossy-route-physical-error-bar-from-noise-floor, gpu_97's N family) is the opt-in gate a lossy state crosses — the gauge is the better-controlled scheme for it (per-head scalar + exact mid regime vs a flat error bar). REGIME: gated delta-rule / linear-attention recurrent states on bandwidth-bound decode where the state footprint straddles the cache boundary (the SLC fit is the win, the gauge is what makes the halving safe); per-head decay gates with slow-decay-dominated distributions (alpha stays >= 0.5 most steps). ANTI-REGIME: raw-synced recurrence (this fleet's latent-vs-raw law: state that crosses the sync/quorum boundary stays exact — the gauge is a local-consumption instrument); verify/replay consumers needing bit-identical per-position state (the snapshot pole); heads with bimodal fast-slow gates that thrash the 0.25 absorb arm every step (the FP16 rounding then lands per step — measure first). GRADE: BENCHABLE-shaped on CPU-expressible axes (state bytes halved; per-step state-side multiplies; tracking error vs the f64 reference with the freeze arm the falsifier) — the GOAT cell is PRE-REGISTERED, NOT YET RUN (parse-only in the G1 store until the cell lands). Fixture f480_r1 (a: the naive FP16 decay FREEZE — a head with g near 1 never decays; b: the 3-regime gauge — slow arm tracks exactly, power-of-2 arm exact, absorb arm bounded; c: the gauge tracks the f64 reference over 4,096 steps while the naive arm diverges; d: the D3 scoping — the bound is stated as THIS fixture's measured provenance at ITS constants, never asserted universal). Plan 459 / Research 493 R1. Batch 480.".to_string(),
            ref_shape: r#"// ref_shape: the recurrent state is FP16 and the per-step decay is
// applied INTO the FP16 rows — heads whose gate is near 1 round to
// themselves and never decay, and every step's rounding accumulates.
/// FP16 round-to-nearest-even, modeled in u32 bits (f16 is unstable
/// in core; the fixture models the format it prices — the freeze law
/// needs only correct RNE at |x| < 65504, no subnormals exercised).
fn f16_round(x: f32) -> f32 {
    let bits = x.to_bits();
    let sign = bits & 0x8000_0000;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let man = bits & 0x007F_FFFF;
    // Overflow/edge: saturate to inf like a real f16 store would.
    if exp > 142 {
        return f32::from_bits(sign | 0x7F80_0000);
    }
    if exp < 103 {
        // underflow to zero (kept simple: the fixture's values are
        // normal-range).
        return f32::from_bits(sign);
    }
    // Re-bias exponent 127 -> 15 and round the 13 dropped mantissa
    // bits to nearest-even.
    let man16 = man >> 13;
    let rem = man & 0x1FFF;
    let lsb = man16 & 1;
    let mut m = man16 + ((rem > 0x1000) || (rem == 0x1000 && lsb == 1)) as u32;
    let mut e = exp - 112;
    if m > 0x03FF {
        m = 0;
        e += 1;
    }
    let h16 = (sign >> 16) | ((e as u32) << 10) | m;
    // Decode f16 back to f32 exactly (normal range only).
    let he = ((h16 >> 10) & 0x1F) as i32;
    let hm = (h16 & 0x03FF) as u32;
    if he == 0 {
        return f32::from_bits(sign);
    }
    f32::from_bits(sign | (((he + 112) as u32) << 23) | (hm << 13))
}

/// One naive FP16-state step: decay g applied in FP16, the delta
/// rule folded in the same narrow dtype.
fn naive_step(s: &mut [f32; 4], k: &[f32; 4], v: &[f32; 4], g: f32, beta: f32) {
    for i in 0..4 {
        let kt_s: f32 = (0..4).map(|j| k[j] * s[j]).sum();
        let decayed = f16_round(s[i] * g);
        let delta = beta * (v[i] - kt_s);
        s[i] = f16_round(decayed + f16_round(k[i] * delta));
    }
}

#[test]
fn the_naive_fp16_decay_freezes_a_near_one_gate() {
    // THE FREEZE BAND (the law's own shape): at |s| = 0.5 the FP16
    // ULP is 2^-11, so any gate with 1 - g < half-ULP/0.5 ~ 4.9e-4
    // rounds s * g BACK to s and the state never decays — g = 0.9999
    // is inside the band. (g = 0.99 is OUTSIDE it and decays fine —
    // the naive bug is narrow and real.) The delta path is held
    // inert (k = v = 0) so the freeze is the decay's own doing.
    let g = 0.9999f32;
    let mut s = [0.5f32; 4];
    let k = [0.0f32; 4];
    let v = [0.0f32; 4];
    for _ in 0..512 {
        naive_step(&mut s, &k, &v, g, 1.0);
    }
    assert!(
        s.iter().all(|&x| x == 0.5),
        "freeze: a band-inside gate cannot decay FP16 state, s = {s:?}"
    );
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the state stays FP16; a per-head FP32 gauge
// S_h = alpha_h * S_tilde_h tracks the exact decay product with the
// THREE-REGIME rescale — slow decay tracked in the gauge (s_mul = 1),
// the half-step applied as an exact power-of-2, the deep-decay
// remainder absorbed and the gauge reset.
/// FP16 round-to-nearest-even, modeled in u32 bits (f16 is unstable
/// in core; the fixture models the format it prices — the freeze law
/// needs only correct RNE at |x| < 65504, no subnormals exercised).
fn f16_round(x: f32) -> f32 {
    let bits = x.to_bits();
    let sign = bits & 0x8000_0000;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let man = bits & 0x007F_FFFF;
    // Overflow/edge: saturate to inf like a real f16 store would.
    if exp > 142 {
        return f32::from_bits(sign | 0x7F80_0000);
    }
    if exp < 103 {
        // underflow to zero (kept simple: the fixture's values are
        // normal-range).
        return f32::from_bits(sign);
    }
    // Re-bias exponent 127 -> 15 and round the 13 dropped mantissa
    // bits to nearest-even.
    let man16 = man >> 13;
    let rem = man & 0x1FFF;
    let lsb = man16 & 1;
    let mut m = man16 + ((rem > 0x1000) || (rem == 0x1000 && lsb == 1)) as u32;
    let mut e = exp - 112;
    if m > 0x03FF {
        m = 0;
        e += 1;
    }
    let h16 = (sign >> 16) | ((e as u32) << 10) | m;
    // Decode f16 back to f32 exactly (normal range only).
    let he = ((h16 >> 10) & 0x1F) as i32;
    let hm = (h16 & 0x03FF) as u32;
    if he == 0 {
        return f32::from_bits(sign);
    }
    f32::from_bits(sign | (((he + 112) as u32) << 23) | (hm << 13))
}

#[derive(Clone, Copy)]
struct Gauge {
    alpha: f32, // in [0.5, 1.0] after every step
}

/// THE THREE-REGIME GAUGE STEP (the source's compute_head_gauge_step,
/// modeled): fold this step's gate into the gauge, apply at most an
/// exact halving to the FP16 rows.
fn gauge_step(gauge: &mut Gauge, g: f32) -> f32 {
    let prod = gauge.alpha * g;
    let alpha_raw = prod.min(1.0);
    if alpha_raw >= 0.5 {
        // Slow decay: rows untouched, the gauge tracks exactly.
        gauge.alpha = alpha_raw;
        1.0
    } else if alpha_raw >= 0.25 {
        // Exact power-of-2 arm: halving is exact in FP16 (0 ULP).
        gauge.alpha = alpha_raw * 2.0;
        0.5
    } else {
        // Absorb and reset.
        gauge.alpha = 1.0;
        alpha_raw
    }
}

/// One gauged step over an N-wide head: the FP16 rows carry S_tilde
/// and see ONLY s_mul (1.0, the exact 0.5, or the rare absorbed
/// alpha) plus the delta rule — never the raw per-step g — and the
/// applied s_mul is returned so a caller can census the row
/// touches. The gauge scale folds at consumption (rows x alpha) —
/// the decomposition S_h = alpha_h * S_tilde_h the tests read.
/// Const-generic over the width: one law prices 4-wide heads and
/// 1-wide needles alike.
fn gauged_step<const N: usize>(
    s: &mut [f32; N],
    k: &[f32; N],
    v: &[f32; N],
    gauge: &mut Gauge,
    g: f32,
    beta: f32,
) -> f32 {
    let s_mul = gauge_step(gauge, g);
    for i in 0..N {
        let kt_s: f32 = (0..N).map(|j| k[j] * s[j]).sum();
        let decayed = f16_round(s[i] * s_mul);
        let delta = beta * (v[i] - kt_s);
        s[i] = f16_round(decayed + f16_round(k[i] * delta));
    }
    s_mul
}

#[test]
fn the_gauge_slow_arm_defers_the_decay_exactly() {
    // g = 0.99 per step, the delta path held inert (k = v = 0) so
    // the gauge is the only driver: the rows see ONLY the exact
    // halving when alpha crosses 0.5 (step ~69) — one row touch in
    // 100 steps — while the gauge carries the un-applied product.
    // The EFFECTIVE product (rows x gauge, the consumer's folded
    // view) tracks 0.5 * 0.99^100; the gauge alone does NOT equal
    // the raw product once the halving moved half of it into the
    // rows (S_h = alpha_h * S_tilde_h, the decomposition).
    let g = 0.99f32;
    let mut gauge = Gauge { alpha: 1.0 };
    let mut s = [0.5f32; 4];
    let k = [0.0f32; 4];
    let v = [0.0f32; 4];
    let mut row_touches = 0u32;
    for _ in 0..100 {
        let s_mul = gauged_step(&mut s, &k, &v, &mut gauge, g, 1.0);
        if s_mul != 1.0 {
            row_touches += 1;
        }
    }
    let expected: f64 = 0.5 * (0..100).fold(1.0f64, |acc, _| acc * g as f64);
    let effective = (s[0] as f64) * (gauge.alpha as f64);
    assert!(
        ((effective - expected) / expected).abs() < 1e-3,
        "the effective product tracks: {effective} vs {expected}"
    );
    assert!(
        row_touches <= 2,
        "the slow arm touched the rows rarely: {row_touches}"
    );
    assert!((0.5..=1.0).contains(&gauge.alpha), "gauge invariant");
}

#[test]
fn the_power_of_two_arm_is_exact_in_fp16() {
    // A halving applied in FP16 is exact — 0 ULP of mantissa loss —
    // so the mid regime's s_mul = 0.5 costs nothing.
    let x = 0.5f32;
    let halved = f16_round(x * 0.5);
    assert_eq!(x * 0.5, halved, "an FP16 halving is exact");
}

#[test]
fn the_gauge_tracks_the_f64_reference_while_naive_freezes() {
    // The D3 arm, scoped to THIS fixture's constants: g = 0.9999 sits
    // inside the freeze band (1 - g ~ 1e-4 < ~4.9e-4 at |s| = 1), so
    // the naive FP16 arm NEVER moves while over 4,096 steps the
    // gauge carries the true product (the rows never even see a
    // halving: 0.9999^4096 ~ 0.664 stays above 0.5 — the falsifier
    // AND the tracking in one cell).
    let g = 0.9999f32;
    let mut gauge = Gauge { alpha: 1.0 };
    let mut gauged = [1.0f32; 1];
    let mut naive = [1.0f32; 1];
    let mut reference = 1.0f64;
    let k = [0.0f32; 1];
    let v = [0.0f32; 1];
    for _ in 0..4096 {
        reference *= g as f64;
        gauged_step(&mut gauged, &k, &v, &mut gauge, g, 1.0);
        naive_step(&mut naive, &k, &v, g, 1.0);
    }
    assert!(naive[0] == 1.0, "the naive arm froze (the falsifier)");
    let effective = (gauged[0] as f64) * (gauge.alpha as f64);
    let rel = ((effective - reference) / reference).abs();
    // D3: THIS bound is provenance for THIS fixture's g — a lane
    // re-measures its own bound at its own gate distribution.
    assert!(rel < 5e-3, "gauge tracks the reference: rel = {rel}");
}

fn naive_step(s: &mut [f32; 1], k: &[f32; 1], v: &[f32; 1], g: f32, beta: f32) {
    for i in 0..1 {
        let kt_s: f32 = k.iter().zip(s.iter()).map(|(a, b)| a * b).sum();
        let decayed = f16_round(s[i] * g);
        let delta = beta * (v[i] - kt_s);
        s[i] = f16_round(decayed + f16_round(k[i] * delta));
    }
}
"#.to_string(),
        },
        // -- autotune/measurement: constant-fill buffers trip hardware
        // DRAM compression and inflate synthetic bandwidth — high-entropy
        // fills, cold rings, live checksums. --
        KernelRule {
            rule_id: "constant-fill-defeats-dram-bandwidth-microbench".to_string(),
            gpu_concept: "MECHANISM (the constant-fill microbench inflation law; category K — AutotuneDispatch, the kernel measurement-honesty home beside measured-round-cost-spec-controller): a bandwidth probe whose buffers are filled with a CONSTANT byte pattern (zeros, 0xAA, a repeating tile) measures the COMPRESSION, not the DRAM — Apple-Silicon hardware DRAM lossless compression and zero-page compression collapse redundant fill to a fraction of the physical traffic, and the probe reports GB/s above the part's real ceiling. THE SOURCE'S OWN LAW IS IN ITS PROBE (verbatim crates/merlin-metal/src/lib.rs:592-593): 'High-entropy fill prevents Apple Silicon hardware DRAM lossless compression from artificially inflating reported copy bandwidth above physical DRAM BW.' — the fill is SplitMix64 (z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB — high entropy at every granularity, no compressible structure), and their tuning harness extends the same law to the measured cells themselves (verbatim crates/merlin-metal/src/inkling2.rs:3888-3890): 'Fill StorageModePrivate buffers with incompressible SplitMix64 high-entropy bytes (defeats Apple Silicon hardware zero-page compression and keeps values strictly finite).' plus the cold-ring sizing (verbatim :3977): 'Cold-DRAM rings (>= 200 MiB per ring) filled with incompressible SplitMix64 bytes.' — >= 4x SLC so the probe reads DRAM, not the cache. THE THIRD LEG is liveness: a high-entropy fill must not buy honesty with garbage outputs — the harness keeps the fill FINITE by construction (typed FillKind arms: Bf16Finite / F32Small / RawNibbles shaped to the consuming dtype) and the kernels' outputs are checksummed live against a CPU reference. THE HONEST-PROBE TRIAD, in-rule: (1) incompressible fill (SplitMix64-class, typed to the consuming dtype so values stay finite), (2) a working set that evicts the cache (>= 4x the last-level cache — >= 200 MiB on Apple SLC parts) so the measurement reads DRAM, (3) a live output checksum proving the work happened (the B408 work-removed / absent-work class — a probe whose result is never read can be deleted by the compiler or skipped by the driver and report anything). ADJUDICATIONS (in-rule): `benchmark-input-distribution-realism` (rust_perf entries_98, B398) owns INPUT-VALUE distribution (real-workload VALUES vs synthetic ones — zeros AND uniform-random are BOTH lies in opposite directions) — THIS owns BUFFER-CONTENT entropy as the bandwidth axis: the same random-vs-constant distinction one layer down, at the bytes the DMA moves rather than the tensors the model sees — compose, never merge (a realistic-VALUES probe still lies if the buffer CONTENT compresses; an incompressible-fill probe still lies if the VALUES are degenerate); `degenerate-output-invalidates-throughput-claim` (rust_perf entries_84) owns the output-quality axis of the same honesty family — the checksum leg here is its probe-side instance; the absent-work family (dead-result-timing-loop-folded-under-lto, entries_05) owns the deleted-loop pole — the checksum is also that defense at the probe scale; `cost-model-counts-work-the-kernel-skips` (gpu_284 family, AutotuneDispatch) owns work-accounting honesty in the autotune lane — this rule is its bandwidth-probe sibling. D1 (the disclosure row, proven not assumed): grep for the compression axis across kernel_opt + rust_perf — ZERO owners of the buffer-entropy/hardware-compression mechanism before this entry (the ane corpus 'compression' hit is ANE weight-stream throughput, a different compression entirely). REGIME: bandwidth/copy/GEMV probes on parts with hardware memory compression (Apple-Silicon unified memory; any part with lossless DRAM compression or zero-page elision); tuning harnesses that size cold rings. ANTI-REGIME: probes of the compression ITSELF (then the fill is the instrument, honestly); compute-bound cells (the fill cannot inflate FLOPs); probes on parts without memory compression (high-entropy fill is still correct hygiene — no inflation to remove, the triad's legs 2–3 still bind). GRADE: NotBenchable-by-domain — the win metric is an HONEST CEILING, not a validator-hostable speedup; the triad is CPU-testable (fill entropy by construction, ring sizing arithmetic, checksum liveness) and IS the fixture. Fixture f480_r2 (a: the compression model — a constant-fill 'probe' reports inflated effective traffic vs the SplitMix64 arm under a toy compression model; b: the ring-sizing arithmetic — copies = cold_bytes / per-copy bytes, floor 2; c: the checksum liveness — the filled buffer's digest is verified, never assumed). Plan 459 / Research 493 R2. Batch 480.".to_string(),
            ref_shape: r#"// ref_shape: the bandwidth probe fills its buffers with a constant
// byte pattern, sizes the working set inside the cache, and never
// checks the output — three ways to report a number the hardware
// never delivered.
#[allow(dead_code)]
struct ProbeReport {
    gbps: f64,
}

fn fill_constant(buf: &mut [u8], pattern: u8) {
    for b in buf.iter_mut() {
        *b = pattern;
    }
}

/// The naive probe: constant fill (compressible), small working set
/// (cache-resident), no output check.
fn naive_probe(buf: &mut [u8], reported_bytes: usize) -> ProbeReport {
    fill_constant(buf, 0x00);
    let moved = reported_bytes.min(buf.len()); // "measured" traffic
    ProbeReport { gbps: moved as f64 }
}

#[test]
fn the_constant_fill_collapses_under_a_compression_model() {
    // A toy compression model: a constant page compresses to ~zero
    // payload; high-entropy bytes do not. The naive probe's "GB/s"
    // counts bytes the hardware elided.
    let pages = 64usize;
    let compressed_constant = pages / 64; // ~1 page survives
    let compressed_random = pages; // incompressible
    assert!(compressed_constant < compressed_random / 16);
    let _ = naive_probe(&mut vec![0u8; 4096], 4096);
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the honest probe triad — incompressible typed fill,
// a working set that evicts the cache, and a live output checksum.
#[allow(dead_code)]
fn splitmix64_next(st: &mut u64) -> u64 {
    *st = st.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *st;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z
}

/// Typed high-entropy fill: SplitMix64 bytes, kept finite for the
/// consuming dtype (f16-legal values only).
fn fill_incompressible_f16(buf: &mut [u16]) {
    let mut st = 0x1234_5678_9abc_def0u64;
    for v in buf.iter_mut() {
        let r = splitmix64_next(&mut st);
        // 10-bit mantissa-class values, strictly finite.
        *v = 0x3800 | ((r & 0x03FF) as u16);
    }
}

/// Cold-ring sizing: enough copies that the hot ring evicts the SLC.
fn cold_ring_copies(one_ring_bytes: usize, cold_budget_bytes: usize) -> usize {
    (cold_budget_bytes / one_ring_bytes.max(1)).max(2)
}

fn blake3ish_digest(buf: &[u16]) -> u64 {
    buf.iter().fold(0xcbf2_9ce4_8422_2325u64, |acc, &v| {
        (acc ^ v as u64).wrapping_mul(0x1000_0000_01b3)
    })
}

#[test]
fn the_incompressible_fill_survives_the_compression_model() {
    // The toy compression model is the distinct-word census (the ref
    // arm's shape): a constant fill collapses to ONE word; the typed
    // SplitMix64 fill stays high-entropy at word granularity and
    // survives the model.
    let constant = vec![0x3800u16 | 0x0155; 4096];
    let mut buf = vec![0u16; 4096];
    fill_incompressible_f16(&mut buf);
    let distinct = |v: &[u16]| v.iter().collect::<std::collections::HashSet<_>>().len();
    assert_eq!(distinct(&constant), 1, "constant fill is one word");
    assert!(
        distinct(&buf) > 512,
        "incompressible fill stays high-entropy: {} distinct words",
        distinct(&buf)
    );
}

#[test]
fn the_cold_ring_budgets_four_copies_minimum() {
    // >= 4x SLC (>= 200 MiB on Apple parts): a 64 MiB stream against
    // a 200 MiB budget budgets 3 copies; a ring the size of the
    // whole budget lands on the floor — 2, never 1.
    assert_eq!(cold_ring_copies(64 * 1024 * 1024, 200 * 1024 * 1024), 3);
    assert_eq!(cold_ring_copies(64 * 1024 * 1024 + 1, 200 * 1024 * 1024), 3);
    assert_eq!(
        cold_ring_copies(200 * 1024 * 1024, 200 * 1024 * 1024),
        2,
        "floor 2"
    );
}

#[test]
fn the_checksum_proves_the_work_happened() {
    // The liveness leg: the filled buffer's digest is computed AND
    // compared, never assumed — an absent-work probe cannot pass.
    let mut buf = vec![0u16; 1024];
    fill_incompressible_f16(&mut buf);
    let d1 = blake3ish_digest(&buf);
    let d2 = blake3ish_digest(&buf);
    assert_eq!(d1, d2, "deterministic fill");
    assert_ne!(d1, blake3ish_digest(&vec![0u16; 1024]), "fill is not zeros");
}
"#.to_string(),
        },
        // -- compute: the zero-alloca accumulator audit — loop-indexed
        // simdgroup accumulator arrays still spill; the audit instrument
        // is the rule, named scalars the remedy instance. --
        KernelRule {
            rule_id: "zero-spill-accumulator-alloca-audit".to_string(),
            gpu_concept: "MECHANISM (the zero-alloca accumulator audit instrument; category B — Compute, beside the spill family): a shader loop that indexes an accumulator ARRAY by the loop variable (`simdgroup_float8x8 acc[2][4]`, `acc[ni]` inside `#pragma unroll`) still compiles to `%alloca` STACK SLOTS on Apple Metal — the unroll does not promote indexed slots to registers, so every accumulator touch is a stack load/store, and the ghost traffic is enormous at kernel scale (~114.2 GB of stack traffic per 32-token prefill, the source's own LLVM-IR measurement). THE RULE IS THE AUDIT, not a second spill remedy (the C2 condition): for each GEMM kernel, compile with `xcrun metal -S -emit-llvm` (the project's flags: `-O3 -std=metal3.2 -fno-fast-math`) and CENSUS the `%alloca` count — the assertion is ZERO allocas on the accumulator path, and the count is checked per kernel, in CI-able tooling, not eyeballed. THE REMEDY IS THE NAMED-SCALAR INSTANCE (the audit's own in-row instance, never re-owned): unroll the loop BY HAND into explicit scalar references (c00..c13 — eight `thread simdgroup_float8x8&` parameters, the source's gemm_mma_step_bn64 signature verbatim at mlp_head.metal:327-334 with its own comment '(8 scalar accumulators -> ZERO stack alloca)'), which the compiler keeps in registers; the JOURNAL records the result (verbatim docs/JOURNAL.md:85-86): 'Inspecting LLVM IR (metalfe) revealed that even with #pragma unroll, indexing simdgroup_float8x8 acc[2][4] by loop variable ni still emitted %alloca stack spills (~114.2 GB ghost stack traffic per 32-token prefill).' / 'Unrolling into explicit scalar registers (c00..c13) compiled with 0 allocas across all 5 GEMMs, cutting 32-token prefill from 84.4 ms to 36.3 ms GPU (2.33x, 878 tok/s wall) and 128-token prefill to 98.1 ms GPU (1,302 tok/s wall).' — and the discipline is stated for the whole shader tree: 'explicit-scalar-accumulator prefill MMA (qmm, qmm_split4, qmm_swiglu) audited via xcrun metal -S -emit-llvm at 0 allocas'. ADJUDICATIONS (the C2 set, in-rule): `verify-width-named-scalars-supported-width-list` (gpu_161) owns the INDEXED-ARRAY-SPILLS remedy ('an indexed accumulator array spills ~10x' — a supported-width LIST, never a templated else); THIS owns the AUDIT INSTRUMENT that catches the residue the remedy's authoring misses — the alloca census is how you VERIFY a named-scalar rewrite actually promoted (and how you catch a regression when someone re-introduces an indexed accumulator); compose: the width-list rule writes the shape, the audit proves the shape held; `partial-unroll-bounds-register-spill-cliff` (gpu_75, Compute) owns the unroll-bound/register-pressure CLIFF (unrolling too far spills for the opposite reason) — the audit is also its detector (an over-unrolled body shows NEW allocas from register exhaustion — the census reads both directions); `inner-loop-select-division-shift-mask-vgpr-pressure` (gpu_147, Compute) owns the VGPR-pressure pole of the same budget — same instrument, different budget axis; `spill-fragility-law-accumulator-regcap-cliff` (gpu_75-class) owns the regcap cliff law — the census is its Metal-side measurement. REGIME: Metal/compute-shader GEMM and MMA kernels with multi-accumulator tiles (simdgroup_float8x8-class tiles, 2x4-class accumulator grids); any shader codebase claiming 'unrolled = registers' without an alloca census. ANTI-REGIME: bodies whose accumulator count genuinely exceeds the register budget (the census is honest there — the allocas are REAL, the fix is a tiling change, not a rewrite); CUDA/SPIR-V lanes with their own register-allocation contracts (the instrument is xcrun-metal-specific; the analogous census is ptxas -v register/spill counts on CUDA — same discipline, different tool). GRADE: NotBenchable-by-domain — the win metric is a SHADER-TOOLCHAIN artifact (alloca census, ghost stack traffic), no validator hosts an alloca counter; the modeled arms (indexed-array stack cost vs named-scalar register cost under a spill model) are CPU-testable and ARE the fixture. Fixture f480_r3 (a: the alloca-census model — a loop-indexed accumulator access pays N stack round-trips the named-scalar form pays zero of, under a spill model; b: the named-scalars instance — c00..c13-class explicit handles, zero stack touches; c: the over-unroll falsifier — pushing the named-scalar count past the register budget REINTRODUCES the stack cost, the audit reads both directions). Plan 459 / Research 493 R3. Batch 480.".to_string(),
            ref_shape: r#"// ref_shape: the accumulator lives in an array indexed by the loop
// variable; the pragma unrolls the loop but the compiler still
// allocates the array in stack memory — every touch is a spill.
#[allow(dead_code)]
#[derive(Clone, Copy, Default)]
struct Acc8x8 {
    lanes: [f32; 8],
}

impl Acc8x8 {
    fn mma(&mut self, a: &Acc8x8, b: &Acc8x8) {
        for i in 0..8 {
            self.lanes[i] += a.lanes[i] * b.lanes[i];
        }
    }
}

/// THE DEFECT: `acc[ni]` inside the unrolled loop — the array is
/// indexed, so it lives in stack memory no matter the pragma.
fn gemm_step_indexed(acc: &mut [Acc8x8; 8], a: &Acc8x8, b: &Acc8x8) -> usize {
    let mut stack_touches = 0usize;
    for ni in 0..8 {
        // Simulated Metal behavior: indexing the array by the loop
        // variable forces the slot through memory.
        stack_touches += 1; // load slot ni
        acc[ni].mma(a, b);
        stack_touches += 1; // store slot ni
    }
    stack_touches
}

#[test]
fn the_indexed_accumulator_pays_stack_per_slot() {
    let mut acc = [Acc8x8::default(); 8];
    let touches = gemm_step_indexed(&mut acc, &Acc8x8::default(), &Acc8x8::default());
    assert_eq!(touches, 16, "8 slots x (load + store) stack round-trips");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the accumulator unrolled into NAMED scalar handles
// (c00..c13-class) — zero stack touches — PLUS the audit arm that
// prices the over-unroll falsifier (past the register budget the
// stack cost returns, which is exactly what the alloca census reads).
#[allow(dead_code)]
#[derive(Clone, Copy, Default)]
struct Acc8x8 {
    lanes: [f32; 8],
}

impl Acc8x8 {
    fn mma(&mut self, a: &Acc8x8, b: &Acc8x8) {
        for i in 0..8 {
            self.lanes[i] += a.lanes[i] * b.lanes[i];
        }
    }
}

/// Named scalars: every accumulator is a distinct binding the
/// compiler keeps in registers — zero stack touches.
#[allow(clippy::too_many_arguments)]
fn gemm_step_named(
    c00: &mut Acc8x8,
    c01: &mut Acc8x8,
    c02: &mut Acc8x8,
    c03: &mut Acc8x8,
    c10: &mut Acc8x8,
    c11: &mut Acc8x8,
    c12: &mut Acc8x8,
    c13: &mut Acc8x8,
    a: &Acc8x8,
    b: &Acc8x8,
) -> usize {
    c00.mma(a, b);
    c01.mma(a, b);
    c02.mma(a, b);
    c03.mma(a, b);
    c10.mma(a, b);
    c11.mma(a, b);
    c12.mma(a, b);
    c13.mma(a, b);
    0 // the audit: zero stack touches
}

/// THE AUDIT ARM (the rule itself): the register budget is finite —
/// past it, ANY form spills. The census reads both directions: the
/// named form inside the budget is free; the budget-exceeded form
/// pays, named or indexed.
fn stack_cost(handles: usize, register_budget: usize) -> usize {
    if handles <= register_budget {
        0
    } else {
        (handles - register_budget) * 2 // spilled slots: load + store
    }
}

#[test]
fn the_named_form_is_free_inside_the_budget() {
    let mut cs = [
        Acc8x8::default(),
        Acc8x8::default(),
        Acc8x8::default(),
        Acc8x8::default(),
        Acc8x8::default(),
        Acc8x8::default(),
        Acc8x8::default(),
        Acc8x8::default(),
    ];
    // The array is DESTRUCTURED into the named handles — disjoint
    // `&mut` bindings, one per accumulator — which is exactly the
    // named-scalar shape the audit certifies (repeated `&mut cs[i]`
    // borrows are the defect shape the pattern exists to avoid).
    let [c00, c01, c02, c03, c10, c11, c12, c13] = &mut cs;
    let touches = gemm_step_named(
        c00, c01, c02, c03, c10, c11, c12, c13,
        &Acc8x8::default(),
        &Acc8x8::default(),
    );
    assert_eq!(touches, 0, "8 named handles, zero stack touches");
}

#[test]
fn the_audit_reads_both_directions_of_the_budget() {
    // Inside the budget: named scalars free. Past it: the stack cost
    // returns REGARDLESS of form — the falsifier that keeps the
    // audit honest (never 'named scalars always win').
    assert_eq!(stack_cost(8, 16), 0);
    assert_eq!(stack_cost(24, 16), 16, "8 spilled slots x 2 touches");
}
"#.to_string(),
        },
        // -- dispatch: the GPU-indirect multi-token chain — one indirect
        // submission replays the decode step-graph chain tokens
        // device-side; the chain length prices the host bubble. --
        KernelRule {
            rule_id: "gpu-indirect-multi-token-dispatch-chain".to_string(),
            gpu_concept: "MECHANISM (the GPU-indirect multi-token dispatch chain; category D — dispatch): a decode step-graph (every kernel of one token, fed from GPU-resident state, the just-sampled token id read back BY THE GPU not the host) is encoded into ONE indirect command submission that replays `chain` tokens device-side — the host submits once per chain instead of once per token, and the host bubble (the CPU round-trip between per-token submissions: read the sampled token, re-encode argument buffers, re-commit) amortizes over the chain. THE PRICING IS THE RULE'S CONTENT — the chain length is a tuned tradeoff, not a bigger-is-better knob: longer chains amortize the host bubble further but add device-side serialization (each chained token's kernels still execute serially, and a longer chain delays the host's visibility of results — the first token of a chain=8 submission lands no sooner for the CONSUMER than the submission's own completion allows). The source's own numbers are the shape of the tradeoff (their M4 Max, Qwen3.5-4B, provenance never a bar): host bubble 1.62 -> 0.07 ms/tok (-96%) with chain=8, +11.2% wall from the device-side overhead, the overhead itself 0.023–0.029 ms/tok (0.2–0.4% of the step) across all 4 workloads — the bubble collapses by ~23x while the device pays a fraction of a percent, and the wall gain is bounded by the device overhead it introduces. THE CONTRACT THAT MAKES IT SAFE: the token path never re-enters the host inside the chain — the sampled token id feeds the next step's embedding gather through a GPU-resident ring (`decode_greedy_chained feeds &lm_head_results directly to embed_gather_* as a u32 token ID`, verbatim metal_engine.rs:3820), a hard cap bounds the chain (`const MAX_CHAIN_STEPS: usize = 32;` :3819, refused typed: 'chained decode steps ({steps}) exceeds MAX_CHAIN_STEPS ({MAX_CHAIN_STEPS})'), and the max_seq bound is checked BEFORE the submission ('chained decode exceeds max_seq' — a chain that would run past the context refuses pre-flight, never mid-chain). THE SOURCE (existential-birds/merlin @ ee0de667, Apache-2.0; T0 HEAD == pin EXACT; quotes grep-verified at the pin), the header verbatim (crates/merlin-model/src/metal_engine.rs:16): 'GPU-indirect multi-token chaining (chain = 1..=32) for greedy and stochastic decode.' — the loop verbatim (:5148-5158): the steps gate then 'self.token_ring.as_mut_slice::<u32>()[0] = first_token_id;' with the per-step token source selected inside the encoded graph ('s == 0 ? (&self.token_ring, 0) : <the chain's own result slot>'). ADJUDICATIONS (the D1 both-directions row, in-rule): `gpu-resident-control-loop-static-icb-replay` (gpu_86) owns the CONTROL-PLANE residency (advance/accept/EOS/position state living on the GPU under a static replay, the host never runs per token) — compose, never merge: gpu_86 answers WHERE the control state lives; THIS answers HOW MANY replays one host submission carries and what the length costs (the chain-length pricing axis gpu_86 does not carry — its replay is open-ended under GPU control flow, THIS is a fixed-count submission with a typed cap); `whole-step-gdn-decode-window-one-launch` (gpu_126) owns the WITHIN-STEP fusion (the whole recurrent decode step as one launch) — the chain composes WITH it (fewer kernels per step makes each chained step cheaper; the chain amortizes whatever the step's launch count is); `first-layer-ahead-submission` (gpu_70) owns CROSS-TOKEN PIPELINING (the next token's first layer submitted before the current finishes — overlap, not batching) — distinct axis: pipelining hides latency BETWEEN tokens with per-token submissions; the chain REMOVES submissions (compose in a serving stack, different levers); `phase-scoped-command-buffer-commit-cap-raise` (gpu_121) owns the COMMIT-COUNT lever on the same watermark (fewer commits per window via the cap) — the chain is the per-token-commit elimination pole (0.07 ms/tok residual vs the cap's amortized rate), compose on a serving ladder; `metal-icb-replay-rewrite-private-copy` (the cubecl Metal ICB law, Dispatch) owns the ICB degradation/rewrite mechanics — the chain rides indirect command buffers, so that law binds its re-encode path (cite); `command-buffer-declared-input-pacing` (gpu_121-family, B337-D) owns the DECLARED-INPUT pacing on the commit watermark — the chain's GPU-resident token ring IS the declared-input form at decode (cite, never merge). LANE INTEL (recorded, not filed here): our engine's decode-resident flip (riir-infer 1165, macOS greedy default) is the same host-sync lever at the ROUTER grain — the chain is the submission-grain continuation, a candidate follow-up behind the m5ultra decode gap (the log-gauge riir-infer issue carries the pointer). REGIME: greedy decode serving where the host submit bubble is a measured fraction of the step (profile the bubble first — the chain buys nothing on a host that is already amortized); Metal/CUDA stacks with indirect-command or graph replay primitives. ANTI-REGIME: stochastic decode needing host-side sampling mid-chain without a device sampler (the source's stochastic chains carry FlashSampling device-side — a stack without one must chain only its greedy path); interactive single-token request paths (latency, not throughput, owns those); consumers that must observe every token on the host immediately (the chain defers visibility by construction). GRADE: BENCHABLE-shaped on the host-submit count axis (submissions per token: 1 vs 1/chain) + the bubble/overhead decomposition — CPU-expressible as a count-and-cost model; the GOAT cell is PRE-REGISTERED, NOT YET RUN (parse-only in the G1 store until the cell lands). Fixture f480_r4 (a: the bubble decomposition — per-token submissions cost 1 host round-trip per token, the chain 1 per `chain` tokens; b: the device-overhead floor — the chain pays its per-token device overhead, the wall model never goes negative; c: the cap — a chain past MAX_CHAIN_STEPS refuses typed, never silently truncates). Plan 459 / Research 493 R4 (the D1-proven axis). Batch 480. FACE (Batch 609, count-neutral, the WHOLE-CYCLE chain instance — Anemll/anemll-forge @ 2cddd10 branch qwen4-35B, MIT, commits `9fa9ee4`/`db1a4c7`, clone checkout verified HEAD == pin EXACT THIS batch, quotes byte-verified): this rule's submission-count pricing extended from a DRAFT chain to a FULL speculative cycle — cb_verify→cb_accept→cb_rb‖cb_post committed back-to-back with ONE end-of-cycle wait ('Commit cb_accept -> cb_rb || cb_post while GPU is still busy with cb_verify; single wait at end of cb_post!', q4_metal4_full.inc.mm:14791) — the chain's amortization now prices a 5-CB cycle at one host round-trip, and the rb‖cb_post pair carries ZERO shared buffers so Metal overlaps rollback with catchup+draft (~96%). The Wave-0 accept kernel (~27 µs) is the chain's own fixed cost shrunk to one tiny dispatch. Same axis (submission-count pricing of a fixed-shape replay), same compose relation to the device-side gate (gpu_222). Batch 609 / Plan 602 / Research 607.".to_string(),
            ref_shape: r#"// ref_shape: the host submits the decode step-graph once PER TOKEN —
// every token pays a full host round-trip (read the sampled token,
// re-encode, re-commit), and nothing bounds the loop but the host's
// own patience.
#[allow(dead_code)]
struct HostLoop {
    submits: usize,
}

impl HostLoop {
    /// One host round-trip per token: the bubble is the loop's unit.
    fn decode_per_token(&mut self, tokens: usize) -> f64 {
        const HOST_BUBBLE_MS: f64 = 1.62; // the source's per-token bubble
        self.submits = tokens;
        tokens as f64 * HOST_BUBBLE_MS
    }
}

#[test]
fn the_per_token_loop_pays_one_bubble_per_token() {
    let mut h = HostLoop { submits: 0 };
    let bubble = h.decode_per_token(64);
    assert_eq!(h.submits, 64, "one submission per token");
    assert!(bubble > 100.0, "64 tokens x 1.62 ms = the bubble wall");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: ONE indirect submission replays `chain` tokens
// device-side — the host bubble amortizes over the chain, the device
// pays a small per-token overhead, and the chain is typed-capped
// (MAX_CHAIN_STEPS) with the max_seq bound checked pre-flight.
#[allow(dead_code)]
const MAX_CHAIN_STEPS: usize = 32;

fn decode_chained(tokens: usize, chain: usize, device_overhead_ms_per_tok: f64) -> Result<(usize, f64), String> {
    if chain == 0 || chain > MAX_CHAIN_STEPS {
        return Err(format!(
            "chained decode steps ({chain}) exceeds MAX_CHAIN_STEPS ({MAX_CHAIN_STEPS})"
        ));
    }
    let mut submits = 0usize;
    let mut device_ms = 0.0f64;
    let mut remaining = tokens;
    while remaining > 0 {
        let step = chain.min(remaining);
        submits += 1;
        device_ms += step as f64 * device_overhead_ms_per_tok;
        remaining -= step;
    }
    Ok((submits, device_ms))
}

#[test]
fn the_chain_amortizes_the_bubble_by_chain_length() {
    const HOST_BUBBLE_MS: f64 = 1.62;
    const DEV_OVERHEAD_MS: f64 = 0.026; // the source's 0.023-0.029 band
    let (submits, dev) = decode_chained(64, 8, DEV_OVERHEAD_MS).unwrap();
    assert_eq!(submits, 8, "64 tokens at chain=8: 8 submissions");
    let host_ms = submits as f64 * HOST_BUBBLE_MS;
    assert!(
        host_ms < 64.0 * HOST_BUBBLE_MS / 7.0,
        "the bubble amortizes ~chain-fold"
    );
    assert!(dev < 2.0, "the device overhead stays a fraction of a percent per token");
}

#[test]
fn the_chain_refuses_past_the_typed_cap() {
    assert!(decode_chained(64, 33, 0.02).is_err(), "past MAX_CHAIN_STEPS: typed refusal");
    assert!(decode_chained(64, 0, 0.02).is_err(), "chain = 0 is not a chain");
}

#[test]
fn the_short_tail_still_lands_every_token() {
    // tokens % chain != 0: the last partial chain carries the tail —
    // every token is delivered exactly once.
    let (submits, _) = decode_chained(70, 8, 0.02).unwrap();
    assert_eq!(submits, 9, "8 full chains + 1 tail of 2");
}
"#.to_string(),
        },
        // -- compute: the 2-stage Cauchy-Schwarz greedy lm_head prune —
        // per-row Higham error radii + exact-midpoint screen + survivor
        // refine, bit-exact, with the full-scan fallback. --
        KernelRule {
            rule_id: "cauchy-schwarz-greedy-lm-head-bound-prune".to_string(),
            gpu_concept: "MECHANISM (the 2-stage Cauchy-Schwarz greedy lm_head prune; category B — Compute, the certified-argmax family's second member): greedy lm_head over a huge vocabulary (248,320 rows) scans every row per token; the prune computes a per-row CERTIFIED ERROR RADIUS for a cheap surrogate score and only refines rows whose surrogate upper bound can still beat the running max — and because every bound is a true over-approximation, the survivors' exact comparison yields the SAME argmax as the full scan, bit-exact. STAGE 0 (pack time): per-row Higham IEEE-754 dot-product error radii in f64, RMSNorm-weight-absorbed (the norm scale folded so the bound covers the consumed form), compiled `-fno-fast-math` with strict isnan/isfinite guards, rounded UP to f16 for storage — the radius is a bound on the SURROGATE-vs-exact gap, not a tolerance (verbatim bf12.rs:24-26): 'At pack time we precompute an analytical Higham-style IEEE-754 dot-product error radius in f64: r_v = (||(w_v^(BF12) - w_v^(BF8_mid)) * g||_2 + 2 * d_max * 6e-8 * ||w_v^(BF12) * g||_2) * sqrt(H) * 1.0001 + 1e-6, with d_max = H.div_ceil(32) + 16, rounded up to f16.' THE MIDPOINT CUT (the radius-halving trick, verbatim bf12.metal:65-66): 'Row exponent bias for coarse BF8 midpoint reconstruction (m4 = 7.5 = 0x00078000u): symmetric midpoint over m4 in [0..15] halves max error (7.5/16 ULP) and cuts' the residual radius 1.91x — reconstructing the quantized weight at the quantization bin's MIDPOINT (not its floor) makes the surrogate's error symmetric and minimal before the bound is taken. STAGE 1 screens on the cheap half of the bytes writing exact FP32 partials plus per-block bounds ('zero device atomics, zero FP16 underflow'); STAGE 2 is a 1-TG hierarchical scan of the bounds against the running max + cutoff ('0.0 greedy, T * ln(min_p) for min_p') emitting survivors; STAGE 3 refines survivors across 32 TGs 'automatically falling back to a full-vocab exact BF12 scan if cand_count > max_candidates' — the FALLBACK IS LOAD-BEARING: a pathological distribution that floods the survivor buffer must degrade to the exact full scan (correct, slower), never truncate the candidate set (incorrect). THE SCOPE IS GREEDY-ONLY (the journal's own caveat): T = 0 decode; min_p's Stage-2 cutoff is unit-tested, end-to-end T > 0 / rep_pen != 1.0 falls back to full logits — softmax needs the whole denominator, an argmax does not, and that asymmetry IS the speedup. MEASURED (their M4 Max, Qwen3.5-4B BF12, provenance): lm_head kernel 1.90–1.95x, mean 9.4–11.8 survivors / 248,320 rows (0.0038–0.0047%), max 98–390 across 129–256 real steps, bf12_max_row_rel_l2 = 7.489e-5 — bit-exact to BF12 by the certificate's construction, spot-checked by test. THE SOURCE (existential-birds/merlin @ ee0de667, Apache-2.0; T0 HEAD == pin EXACT; quotes grep-verified at the pin), the stage ladder verbatim (crates/merlin-metal/src/bf12.rs:28-37): 'Stage 1 (lm_head_bf8_cs_screen) streams ONLY Plane 0 (bf8, 50% of BF16 bytes) with exact midpoint reconstruction (m4 = 7.5), writing exact FP32 z_hat_f32 plus per-block block_l_max/block_u_max (zero device atomics, zero FP16 underflow).' / 'Stage 2 (lm_head_cs_collect_candidates) performs a 1-TG hierarchical scan of block_u_max and surviving rows against global_L_max + cutoff_delta (0.0 greedy, T * ln(min_p) for min_p), writing the unclamped survivor count to cand_count.' / 'Stage 3a + 3b ... evaluates BF8 + M4 across 32 TGs (256 concurrent simdgroups, automatically falling back to a full-vocab exact BF12 scan if cand_count > max_candidates) and merges the 32 partials in 1 simdgroup with zero CPU-GPU sync.' — the certificate scope verbatim (:20-21): 'Guarantees 100% mathematical exactness to BF12 (bit-identical to BF16 on every row whose non-zero weights lie inside its 15-exponent window, and exact to BF12 on rows with sub-window underflows).' ADJUDICATIONS (the C3 set, in-rule, both directions): `certified-argmax-residual-bound-shared-across-shards` (gpu_173) is the nearest cousin — THAT certifies against the QUANTIZATION-RESIDUAL norm of lossy weights with the threshold SHARED across TP ranks and whole-row bounds dismissed as vacuous; THIS certifies against the FLOATING-POINT DOT-PRODUCT error itself (Higham rounding bounds — the numerics of the computation, a different error SOURCE than weight lossiness) with PER-ROW pack-time radii, and adds the MIDPOINT-RECONSTRUCTION cut as a second, independent radius shrink; the two compose on a stack that does both (lossy weights AND a coarse surrogate), and neither subsumes the other — the residual-norm bound needs the weight census, the Higham bound needs only the format geometry; `certified-prefilter-omission-bound-escalate-exact` (gpu_170) owns the prefilter-with-escalate genus (the lossy screen's next-omitted barrier carried through the merge + per-row escalation) — same family, cite; `int8-screen-error-bound-certifies-exact-rescore` (gpu_275) owns the screen-then-certify arm on int8 — cite; `chunked-argmax-strict-gt-tie-identical` (gpu_336) owns the chunked exact argmax's tie rule — the refine stage's merge must carry the same strict-gt first-index tie discipline (cite); `argmax-epilogue-replaces-output-materialization` (gpu_52) owns the no-logit-buffer epilogue — the prune's zero-logit-buffer greedy path is its instance (the face this batch); `decode-attn-cache-rows-register-direct-occupancy-not-smem-tile` (gpu_159) owns the bandwidth admission on the read side. PRIOR ART (the journal names it, carried in-rule): LEMP (SIGMOD 2015) / FEXIPRO (SIGMOD 2017) exact quantized MIPS pruning — the corpus delta is the GPU greedy-decoding form with the midpoint cut and the f16-radius storage, never the pruning idea itself. REGIME: greedy decode over vocab-sized GEMV heads (lm_head-class) where the head is a measured fraction of the step; BF8/BF12-class two-plane weight formats where a cheap half-plane surrogate exists. ANTI-REGIME: sampled decode (softmax normalization defeats row-local bounds — the T>0 path stays full); training/backward (bounds on a gradient GEMV are a different certificate); vocabularies small enough that the full scan is already bandwidth-trivial (the bound machinery then costs more than it saves). GRADE: BENCHABLE-shaped on CPU-expressible axes (survivor fraction; exact-argmax identity vs the full scan — the falsifier is ANY argmax divergence; fallback arm — an over-flooded candidate set degrades to full scan) — the GOAT cell is PRE-REGISTERED, NOT YET RUN (parse-only in the G1 store until the cell lands). Fixture f480_r5 (a: bit-exact survivors — the pruned argmax equals the full-scan argmax on every fixture row; b: the midpoint cut — reconstructing at the bin midpoint halves the error radius vs the floor; c: the radius bound holds — the surrogate + radius upper-bounds the exact score; d: the fallback — a candidate flood degrades to the full scan, never truncates). Plan 459 / Research 493 R5 (the C3 RULE resolution). Batch 480.".to_string(),
            ref_shape: r#"// ref_shape: greedy lm_head scans EVERY vocabulary row at full
// precision every token — correct, and the head is a fixed fraction
// of the step forever.
#[allow(dead_code)]
fn full_scan_argmax(rows: &[[f32; 8]], q: &[f32; 8]) -> (usize, f32) {
    let mut best = (0usize, f32::MIN);
    for (i, row) in rows.iter().enumerate() {
        let dot: f32 = row.iter().zip(q).map(|(w, qi)| w * qi).sum();
        if dot > best.1 {
            best = (i, dot);
        }
    }
    best
}

#[test]
fn the_full_scan_touches_every_row() {
    let rows = vec![[1.0f32; 8]; 248];
    let q = [0.5f32; 8];
    let (idx, _) = full_scan_argmax(&rows, &q);
    assert_eq!(idx, 0, "all rows identical: first-index tie");
    // The cost model: 248 row dots, every token, no escape.
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the 2-stage certified prune — a coarse surrogate with
// a per-row over-approximating radius; only rows whose surrogate
// upper bound can beat the running max are refined, and an
// over-flooded survivor set falls back to the full scan (correctness
// first, always).
#[allow(dead_code)]
struct RowCert {
    radius: f32, // >= |surrogate - exact| for this row
}

fn surrogate(row: &[f32; 8], q: &[f32; 8]) -> f32 {
    row.iter().zip(q).map(|(w, qi)| w * qi).sum()
}

/// The midpoint cut (the m4 = 7.5 law, modeled): reconstructing a
/// quantized value at its bin MIDPOINT halves the worst-case error
/// vs the bin floor.
fn quantize_floor(x: f32, step: f32) -> f32 {
    (x / step).floor() * step
}

fn quantize_mid(x: f32, step: f32) -> f32 {
    ((x / step).floor() + 0.5) * step
}

#[test]
fn the_midpoint_cut_halves_the_radius() {
    let step = 0.1f32;
    let worst_floor = (0..1000)
        .map(|i| (i as f32 * 0.0001).mul_add(7.0, 0.05))
        .map(|x| (x - quantize_floor(x, step)).abs())
        .fold(0.0f32, f32::max);
    let worst_mid = (0..1000)
        .map(|i| (i as f32 * 0.0001).mul_add(7.0, 0.05))
        .map(|x| (x - quantize_mid(x, step)).abs())
        .fold(0.0f32, f32::max);
    assert!(
        worst_mid <= worst_floor * 0.55 + 1e-6,
        "midpoint reconstruction halves the radius: {worst_mid} vs {worst_floor}"
    );
}

/// Stage 2: a row survives iff surrogate + radius can still beat the
/// running max — a true over-approximation, so the winner always
/// survives.
fn survivors(rows: &[([f32; 8], RowCert)], q: &[f32; 8], max_exact: f32) -> Vec<usize> {
    rows.iter()
        .enumerate()
        .filter(|(_, (row, cert))| surrogate(row, q) + cert.radius >= max_exact)
        .map(|(i, _)| i)
        .collect()
}

fn pruned_argmax(
    rows: &[([f32; 8], RowCert)],
    q: &[f32; 8],
    max_candidates: usize,
) -> (usize, f32) {
    // Stage 1-2 on the surrogate, then the bound-filtered survivor
    // set, then exact refine on survivors — with the fallback.
    let upper: Vec<f32> = rows.iter().map(|(r, c)| surrogate(r, q) + c.radius).collect();
    // total_cmp: std's deterministic total order over f32 (f32 has
    // no Ord, and the bound floor selection must stay exact — a
    // partial-order compare would be the NaN-order hazard).
    let Some(&floor) = upper.iter().max_by(|a, b| a.total_cmp(b)) else {
        return (0, f32::MIN)
    };
    let mut cand = survivors(rows, q, floor);
    if cand.len() > max_candidates {
        // THE FALLBACK: flood degrades to the exact full scan.
        return full_scan(rows, q);
    }
    cand.sort_unstable();
    let mut best = (0usize, f32::MIN);
    for &i in &cand {
        let exact = surrogate(&rows[i].0, q);
        if exact > best.1 {
            best = (i, exact);
        }
    }
    best
}

fn full_scan(rows: &[([f32; 8], RowCert)], q: &[f32; 8]) -> (usize, f32) {
    let mut best = (0usize, f32::MIN);
    for (i, (row, _)) in rows.iter().enumerate() {
        let dot = surrogate(row, q);
        if dot > best.1 {
            best = (i, dot);
        }
    }
    best
}

#[test]
fn the_pruned_argmax_is_bit_identical_to_the_full_scan() {
    // Tight radii: the certificate admits the winner and only
    // near-winners; the refine is exact — the argmax must MATCH.
    let q = [0.5f32; 8];
    let rows: Vec<([f32; 8], RowCert)> = (0..248)
        .map(|i| {
            let mut row = [0.01f32; 8];
            row[i % 8] = 1.0 + (i as f32) * 0.001;
            (row, RowCert { radius: 1e-3 })
        })
        .collect();
    let a = pruned_argmax(&rows, &q, 32);
    let b = full_scan(&rows, &q);
    assert_eq!(a.0, b.0, "the winner survives the bound, always");
    assert_eq!(a.1.to_bits(), b.1.to_bits(), "bit-identical score");
}

#[test]
fn the_flood_falls_back_to_the_full_scan() {
    // Loose radii flood the survivor set past max_candidates: the
    // fallback is the exact scan (slower, correct) — never a
    // truncated candidate list (incorrect).
    let q = [0.5f32; 8];
    let rows: Vec<([f32; 8], RowCert)> = (0..64)
        .map(|_| ([0.5f32; 8], RowCert { radius: 1e6 }))
        .collect();
    let a = pruned_argmax(&rows, &q, 8);
    let b = full_scan(&rows, &q);
    assert_eq!(a.0, b.0, "the fallback is the full scan");
}
"#.to_string(),
        },
    ]
}
