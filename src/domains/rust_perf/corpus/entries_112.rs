// Batch 436 — the llm.asm 05-ebpf-jev distill, rust_perf member (Plan 429 /
// Research 461, alesha-pro/llm.asm dir 05-ebpf-jev @ `677cd6c893ae884842c21d3776f44d4b0663148d`,
// MIT, TIP UNMOVED at the batch T0 re-clone 2026-11-30; every quote below read
// at the pin). ONE rule: the integer-domain sigmoid LUT of a gate whose
// environment has no floating point. Suggestion-only
// NotBenchable-by-regime — the PerfBenchValidator's host has a float unit, so
// its comparator would be a soft-float STAND-IN measured on a float-capable
// box (the regime's honest comparator is legality, not speed); the measured
// evidence is Plan 429's own Phase-0 cell (bench 171), carried as decision
// content. The batch's sec members (two rules) ride sec/corpus.rs.
//
// Dedup re-verified at landing HEAD `22c54917` (4+ vocabularies — sigmoid,
// LUT/lookup table, softfloat/no-float/integer-only, clamp index — across
// rust_perf, sec and kernel_opt): the nearest kin is kernel_opt
// `exact-bf16-domain-activation-lut` (entries_gpu_57, B189 — the EXHAUSTIVE
// float-domain table, bit-exact by construction, with f32 as its infeasible
// anti-arm) — THIS rule is the other regime: an int8 clamped index into an
// APPROXIMATE table where floats are illegal, adjudicated in-rule both
// directions; `fixed-point-parity-needs-reference-rounding` (entries_gpu_32)
// composes (it governs parity INSIDE a fixed-point port; this rule names the
// regime); `lut-free-bit-spread-vadd4-unpack` (entries_gpu_33) is the
// LUT-vs-ALU counter-arm on the GPU side; entries_01 `precompute-table` owns
// the generic build-once law; entries_33
// `dense-subdomain-arithmetic-before-table-lookup` owns the arithmetic-beats-
// table trade-off; entries_88 `reference-round-replicated-in-integer-arithmetic`
// is the integer-domain numerics kin with the OPPOSITE contract (bit-identity
// with a reference vs approximation here); entries_48
// `saturating-f2i-cast-proven-range-to-int-unchecked` is the clamped-range
// kin on the float side. `no-float` / `softfloat` / `integer-only` /
// `fixed-point`: ZERO rust_perf owners before this rule.

use crate::domains::rust_perf::PerfRule;

pub fn b436_rules() -> Vec<PerfRule> {
    vec![
        // ── #1: sigmoid LUT in an integer-only environment (B−, the batch's GOAT lead) ──
        PerfRule {
            rule_id: "sigmoid-lut-integer-domain-no-float-env".to_string(),
            name: "where FLOATING POINT IS ILLEGAL OR ABSENT, the sigmoid is a 256-entry u8 LOOKUP TABLE indexed by the clamped int8 logit — clamp, add 128, mask 255 — never a hand-rolled soft-float exp; the clamp IS the range proof (the mask is a no-op by construction and the backstop if the clamp is ever removed); the table is calibrated ONCE off the hot path (one shared temperature grid-searched on a held-out split) and the result is APPROXIMATE by construction (256 input bins × 256 output levels) — where a float reference exists and parity is the contract, this rule does not apply".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// A target with no floating point (an eBPF object, a no_std
// MCU): the sigmoid hand-rolled as a soft-float exp — a
// range-reduced fixed-point Taylor series evaluated on
// EVERY call. Legal, slow, and easy to get subtly wrong
// at the tails.
const ONE: i64 = 1 << 16; // q16.16

#[inline(never)]
fn exp_q16(x: i64) -> i64 {
    // e^x by range reduction: e^(x/8), cubed back by three squarings
    let mut term = ONE;
    let mut sum = ONE;
    let mut k = 1;
    while k <= 8 {
        term = term * x / (8 * k * ONE);
        sum += term;
        k += 1;
    }
    let mut r = sum;
    let mut s = 0;
    while s < 3 {
        r = r * r / ONE;
        s += 1;
    }
    r
}

#[inline(never)]
fn sigmoid_softfloat(logit: i32) -> u8 {
    let x = logit as i64 * ONE / 8; // q16.16
    let e_minus_x = if x < 0 {
        exp_q16(-x)
    } else {
        ONE * ONE / exp_q16(x)
    };
    let s = ONE * ONE / (ONE + e_minus_x);
    ((s * 255 + ONE / 2) / ONE) as u8
}

fn gate(logit: i32) -> u8 {
    sigmoid_softfloat(logit)
}
"#.to_string(),
            fixed_code: r#"// FIXED: the sigmoid is a table. The logit is clamped to the
// int8 domain FIRST — that clamp is the whole range proof — then
// biased and masked into 256 entries the offline calibrator emitted
// ONCE (integer or float math, on a host that has it; the target never
// sees a float). The '& 255' is a no-op by construction and the
// backstop that keeps the index in range if the clamp is ever removed.
static SIGMOID_LUT: [u8; 256] = *include!("sigmoid_lut_t060.rs"); // 256 B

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

#[inline(always)]
fn sigmoid_lut(acc: i32, shift: u32) -> u8 {
    let logit = clamp_byte(acc >> (shift & 31));
    SIGMOID_LUT[(logit + 128) as usize & 255]
}

fn gate(acc: i32, shift: u32) -> u8 {
    sigmoid_lut(acc, shift)
}
"#.to_string(),
            context_notes: Some("NotBenchable-by-regime (the validator's host has a float unit — its comparator would be a soft-float stand-in measured on a float-capable box; the regime's honest comparator is LEGALITY, not speed; the measured evidence is this workspace's own cell, below). THE SOURCE, verbatim at the pin (alesha-pro/llm.asm @ 677cd6c8, 05-ebpf-jev/bpf/ebpf_jev_common.h:13 '__u8 sigmoid_lut[256];' and :59-61 'static __inline __attribute__((always_inline)) int clamp_byte(int x) { return x < -128 ? -128 : x > 127 ? 127 : x; }' and :81-82 'int logit = clamp_byte((__s32)acc >> (ctx->m->shift2 & 31)); ctx->s->scores[row] = ctx->m->sigmoid_lut[(logit + 128) & 255];' — the same lookup on the tree head, bpf/ebpf_jev.bpf.c:313). THE CALIBRATION (ml/evaluate.py:12-19, :103-105 verbatim): 'def lut(t): return np.rint(255*sigmoid(np.arange(-128,128)/(8*t))).astype(np.uint8)' — one temperature SHARED by all four heads, grid-searched over 257 log-spaced points in [0.125, 8] by pooled binary cross-entropy on the cal split ('# Minimize pooled binary cross entropy; v1 has one shared LUT for all four heads.'), deployed t = 0.6043421618132908 (eval_metrics.json:21); '256-B Calibrated Sigmoid LUT' (README.md:27; SPEC_CONTRACT.md:31 '256-byte calibrated LUT'). THE REGIME CLAIM IS OURS: the source states only '**0 floats**, **0 tail calls**, **0 userspace round-trips**' (README.md:5) — it never says floats are banned; that the eBPF verifier rejects floating-point arithmetic is this workspace's claim about the environment, not a quote. ⛔ ADJUDICATIONS (both directions): vs kernel_opt `exact-bf16-domain-activation-lut` (B189, entries_gpu_57) — B189 owns the EXHAUSTIVE float-domain table (65,536 bit patterns, a GATHER bit-exact to the reference BY CONSTRUCTION, f32 its infeasible anti-arm); THIS owns the NO-FLOAT regime where the table is the only sigmoid, with an int8 clamped index and APPROXIMATE semantics — disjoint by legality, not by precision taste; compose with `fixed-point-parity-needs-reference-rounding` (entries_gpu_32 — parity inside a fixed-point port; this rule names the regime); `lut-free-bit-spread-vadd4-unpack` (entries_gpu_33) is the GPU-side LUT-vs-ALU counter-arm; entries_01 `precompute-table` owns the generic build-once law (compose); entries_33 `dense-subdomain-arithmetic-before-table-lookup` owns the arithmetic-beats-table trade-off (distinct: a regime condition vs a measured trade-off); entries_88 `reference-round-replicated-in-integer-arithmetic` is the integer-domain numerics kin with the OPPOSITE contract (bit-identity with a reference vs approximation here — disjoint by contract); entries_48 `saturating-f2i-cast-proven-range-to-int-unchecked` is the clamped-range kin on the float side. THE CLAMP IS THE RANGE PROOF: clamp_byte bounds the logit to [-128, 127], '+ 128' maps it to [0, 255], so the '& 255' is a no-op by construction — kept as the backstop that keeps the index in range if the clamp is ever removed (the fixture's tamper arm pins this: without the clamp, an accumulator of 1 << 20 shifted by 6 is logit 16384 — biased to 16512, which the mask alone folds to 128: a WRONG-BUT-IN-RANGE read of logit 0's entry, so a saturated accumulator scores as a coin flip where it should read 255). MEASURED (this workspace, Plan 429 T0.4 / bench 171, m3 — a relative-interleaved cell, provenance never a bar): release LUT 1.1 ns vs software-float sigmoid 3.5 ns = 3.26x (dev 1.71x, direction consistent); the cell is decision content because the comparator is a stand-in for a regime the host cannot enter. REGIME: an integer-only environment (eBPF objects, no_std without libm) evaluating a bounded-precision gate. ANTI-REGIME: where floats are legal a LUT is NOT the default — B189's anti-arm (b) (the fold beats the table when folding removes the op) and the parity contract (a 256x256 table cannot match a float reference bit-for-bit; where parity is required this rule does not apply — gpu_32 governs); a soft-float exp on a float-capable host is simply the wrong code (use the hardware sigmoid). Fixture: fixtures/b436_perf_fixtures.rs r4a-r4g (the clamp-is-the-range-proof arm, the no-op-mask arm, the tampered arm, the calibration arm, the regime arm, the integer-only build arm, the comparator arm — standalone-compiled AND executed). Batch 436 / Plan 429 / Research 461.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
