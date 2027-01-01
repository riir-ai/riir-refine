//! Batch 528 — the `TurboNAX` distill batch (`entries_gpu_208`; Plan 525;
//! RENUMBERED 207→208 at the rebase 2026-12-15 — the B529 landing took the
//! `entries_gpu_207` slot first [efba07172], the dual-allocation collision;
//! Research 525 is the controlling record, verdict gate session `a51700d4`
//! r1 AGREE with six amendments folded). Source: davidtai/turbonax @
//! `aa0091957f28c48d1923234ad29e6eeda053dca2` (main tip at inspection,
//! 2026-12-15; PR #4 `f1be562` is an ANCESTOR of the pin — the +1,786-line
//! PR#4→pin delta means every quote re-verifies at the PIN, never at the PR),
//! Apache-2.0 (`TurboNAX`, Copyright 2026 David Tai) with MIT-licensed moved
//! components (`LICENSE-MIT`: mlx-serve W8A8 tile + epilogues, `lane_qmm` COOP
//! tile, MLX's NAX kernels by way of `TurboEXL3`). T0 coverage gate EXECUTED
//! (the verdict-time unread half read in full: `docs/kernels/{hint4-moe,
//! gather,bf16-gemms,pack,modes}.md` + `docs/formats/hint4.md` + the paper
//! body incl. Appendices D/E/I/K/M — the re-grade HOLDS the B−; the unread
//! half added four faces [`gpu_07`, `gpu_32`, `gpu_154`, `rust_perf` `entries_88`] +
//! the enforcement-half annotations, no kills, nothing contradicting the
//! read half). T0b Metal-source verification EXECUTED (the `DET_I32` mode
//! ladder read in `src/w8a8/hint8_moe_fused.metal` :628-803 + the host
//! dispatch in `hint8_moe_fused.zig` :1212/:2808/:5081-5110 — source
//! matches the docs everywhere; the rule text follows the source, which is
//! also the docs). T1 dedup re-verified at claim HEAD (the corpus moved —
//! Batch 526/527 landed — the lead still has ZERO owners on the
//! fixed-point-atomic-ACCUMULATE axis; every face owner still holds).
//! Fixture: `fixtures/b528_fixtures.rs`.
//!
//! Rules: `deterministic-moe-accumulate-fixed-point-atomic` (the lead,
//! `docs/det-i32.md` + `hint8_moe_fused.metal` :628-803). Faces ×12
//! count-neutral on their owners: `gpu_98` + `gpu_152` (the `lane_attn`
//! position-counted tile + `nax_attention` pass-invariance instances),
//! `gpu_03` (the quantizer parity contract), `gpu_203` (the Stage-1 producer
//! quantize + the qmm consumer K-order quantizer), `gpu_148`
//! (`moeRouteTilesB256` + the histogram-before-choice context), `gpu_158`
//! (the Q2-scan unbounded contrast), `gpu_177` (rotation-once reuse + the
//! double-rotation catch), `gpu_175` (the `qmm_int8` bias-via-row-sums), `gpu_119`
//! (the W8A16 decode-width GEMV), `gpu_07` (the D.4 input-quantize cache),
//! `gpu_32` (MLX-order K parity + the GPTQ config-conditioned parity), `gpu_154`
//! (the gather canary class-off latch), `rust_perf` `entries_88` (the YAQA
//! in-sample/held-out divergence). The paired-M tile note + the
//! histogram-before-kernel-choice arithmetic ride the annotations, never a
//! face (no distinct axis beyond their owners).

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // == R1 — the deterministic MoE accumulate (DET_I32) ==
        KernelRule {
            rule_id: "deterministic-moe-accumulate-fixed-point-atomic".to_string(),
            gpu_concept: r#"MECHANISM (deterministic MoE accumulate in fixed point; category H — MoE dispatch + backward, the Stage-2 scatter accumulation axis): a MoE Stage-2 scatter adds each token's top-k expert rows into one output with ATOMIC adds from many threadgroups whose arrival order varies per run; with f32 atomics the output BITS vary per run (f32 add is non-associative), and one flipped last bit at a near tie moves every later round boundary of a greedy decode. THE LAW: round each addend to a fixed-point int32 grid BEFORE the atomic add — integer addition is exact and associative, so the sum is identical for every arrival order — and run ONE finalizer kernel that converts each sum back to float. THE SPECIMEN (davidtai/turbonax @ aa009195, Apache-2.0, `docs/det-i32.md` + `src/w8a8/hint8_moe_fused.metal`), the reproducibility incident that motivated it, verbatim (paper Appendix K): "The int8 preset of plugin a14d234d gave four greedy texts in four runs of one 512K prompt (7,422, 6,144, 6,323 and 5,036 tokens). ... the cause was a fused expert-sum kernel that added each token's 8 expert outputs into one f32 row with relaxed atomic adds, which the GPU applies in any order. Float addition is not associative, so a changed last bit can flip a near tie between two tokens, and the new text then moves later round boundaries." THE FORM, verbatim (det-i32.md Summary): "DET_I32 rounds each addend to a fixed-point int32 value before the atomic add. Integer addition is exact and associative, so the sums are the same for every order of the adds. One finalizer kernel then turns each sum back into a float." THE MODE LADDER (source-verified at the pin, T0b): mode 1 = Q13.18 — clamp each addend to ±1023.99f then `int(rint(v * 262144.0f))` (:679-684), topk ≤ 8, SILENT clip ("Mode 1 clips every addend above 1023.99 in size and sets no flag", det-i32.md Cautions); modes 2/4/5 = Q9.22 main — |v| < 32 takes `int(rint(v * 4194304.0f))`, |v| ≥ 32 splits v = 32·hi + lo with hi = trunc(fc/32) EXACT (v/32 and 32·hi are exact in f32) and lo = rint((v − 32·hi) × 2^22), the split CLAMPING v to ±2^31f first with no clamp flag (:686-791), topk ≤ 15; the modes differ only in the hi store — mode 2 a full `Y_HI` int32 array + one `Y_OVF` flag + one `Y_ROW_OVF` bit per row, mode 4 a 524,288-slot open-addressed hash table (key = element index + 1, Knuth hash, probed ≤ 128; probe failure = the flag's bit 2 → the whole output NaN), mode 5 a compact (index, hi) overflow LOG of ≤ 262,144 records that a separate MODE 46 kernel builds into a hash table + 131,072-bit filter. THE DEFAULT IS DETERMINISTIC: `stage2DetMode() = parseEnvInt("TNX_MOE_S2_DET_I32", 2)` (:2808-2810) — mode 2 is what the Qwen4 packs serve; explicit mode 0 is the named nondeterministic f32 path, and the two exact-ORDER alternatives (sorted two-pass MODE 23, expert-order slots then slot-order `fma(row, score, acc)`; slot scatter MODE 44, slots summed in order 0..topk−1) are reachable only with DET off, sorted auto-armed at `m_rows >= parseEnvInt("TNX_MOE_S2_SORTED_MIN_M", 512)` (:5110). THE REFUSAL LAW (load-bearing, verbatim det-i32.md:96): "The host refuses a DET_I32 call that the kernel cannot take, with an error and a message. It never falls back to the f32 atomics" — the dispatch asserts "Explicit deterministic requests must never fall through to float atomics" (:5091) and refuses typed with the config printed (topk limits per mode via `stage2DetTopKLimit`: 1 => 8, 2/4/5 => 15, :1212-1218; modes 4/5 need M × H ≤ 0x7FFFFFFE because the hash key is the index plus one). THE FINALIZER is order-free by construction: `float(sum) × 2^−b`, exact while |sum| < 2^24, rounds-to-nearest above — the rounding depends only on the integer, never on the arrival order; mode 2 adds `fma(float(Y_HI), 32, f)` only for rows whose `Y_ROW_OVF` bit is set (the host zero-fills outputs, so an unflagged row's Y_HI is zero and the skip is sound). THE HARD CLAUSE (their own admitted hazard, the rule's guard arm): an element the kernel cannot hold in its fixed-size arrays (`hover`, from `tnx_held_mask`) is SKIPPED by every DET mode with no NaN — where the f32 path adds a NaN ("as rule 2 of `src/mpp.metal` asks"), verbatim det-i32.md Cautions: "So a DET_I32 output can miss such an element with no NaN to show it"; mode 5 keeps a LOUD signal (bit 31 of the overflow counter, :775), and any port must keep a loud signal for the skip — the deterministic form must not silently lose the sentinel the lossy path had. THE HONEST CONTRACT (compose-never-merge with Issue-940): DET_I32 does NOT give the f32 path's bits — verbatim det-i32.md: "DET_I32 does not give the bits of the f32 atomic path. It rounds each addend to a grid of 2^−18 or 2^−22, which the f32 path does not do" — the typed cost is the fixed absolute resolution. DEDUP (re-grepped at claim HEAD 2026-12-15, corpus moved through B526/B527 — the lead still holds): accumulation-side determinism has ZERO owners — gpu_125 `stream-k-tail-sequenced-deterministic-lockword-reuse` owns SEQUENCING (who adds when, under lock protocols; its own anti-regime line "float atomicAdd with no order pin — nondeterministic by construction" names the class THIS fixes on the value axis, by making order irrelevant instead of pinning it); gpu_18 `lane-sequenced-deterministic-bucket-scatter` + `target-tile-split-k-deterministic-two-dispatch` own scatter PLACEMENT and two-dispatch structure; gpu_187 `deterministic-scan-tie-rank-replaces-atomic-compaction` owns EMISSION order of a compaction; gpu_32 `fixed-point-parity-needs-reference-rounding` owns REFERENCE-ROUNDING replication (bit-match a reference runtime — different mechanism: order-independence by exact arithmetic, not order-replication); gpu_67/gpu_37 own split-K reduce launches and atomic legality; all adjacent, compose-cite never merge. GREP EVIDENCE: 'fixed-point + atomic', 'order-independent', 'int32 accumulate', 'Q13.18/Q9.22', 'det-i32' — zero owner rows, every hit read. ENFORCEMENT HALF (their own two build/CI instruments, folded here — the law's adoption machinery, never separate rules): (1) a precision-class registry — verbatim Appendix K: "A settings registry gives each setting one of four precision classes (exact, order, lossy or nondeterministic). The build fails when a kernel with float atomic outputs belongs to an exact or order setting" — classify every serving setting, refuse the misplacement at build; (2) the greedy-repeat pre-merge test — verbatim: "Every pre-merge test of the plugin now repeats one prompt and requires the same text" (repeatability regression; kin gpu_187's harness determinism-replay discipline). THE COST DISCLOSURE (their own measured negative, never hidden): a deterministic fused-sum variant stayed OPT-IN — verbatim Appendix K: "Its A/B changed the greedy text and lowered greedy decode by 12.7%, so our rules keep it out of the preset" — and the cheaper determinism where an ORDER-pinned sequential sum is possible (few-row experts added in pick order in f32) is exactly the Issue-940 arm: pin ORDER + tie rule when the sum is sequential; reach for fixed-point atomic accumulation only when the adds genuinely race. REGIME: MoE/attention scatter sums accumulated by atomic adds from racing threadgroups whose bits cross a replay/quorum/sampling boundary (greedy decode, deterministic eval, chain-validated events); any multi-writer float accumulator where per-run bit variance is the defect. ANTI-REGIME: sequential or order-pinned sums (Issue-940's arm — cheaper, no grid cost); sums whose consumer tolerates bit variance; int32 grids under values whose dynamic range exceeds the Q-grid (mode 1 clips silently — know your range); ports that skip hover-class elements without a loud signal. KINSHIP: gpu_125 (compose — sequencing vs value axes), gpu_18 (compose — placement), gpu_187 (compose — emission), gpu_32 (compose — order-replication vs order-independence), splitk-reduce-one-launch-slice-order-pinned gpu_67 (compose), split-k-atomic-arm-legality gpu_37 (compose), Issue-940 (compose — the order-pinned alternative named in the cost disclosure). GRADE: B+/A− at the verdict, landed NotBenchable-by-domain (the win is a correctness property — per-run bit stability — no latency axis; the arithmetic and the mode ladder are CPU-testable and ARE the fixtures; the source's own `checkDet5ParityAndDeterminism` is the upstream twin: "it checks that mode 5 gives the bits of mode 2, and that two runs of mode 5 give the same bits"). Suggestion-tier. P113: upstream's own landed design — decision content, never a PR. ANNOTATIONS (decision content, no rule slots): (a) the exactness bounds — a 256-block's int32 code-product sum ≤ 256 × 127² = 4,129,024 < 2^24 so float(C_g) is EXACT; the RF row sum stays exact to K ≤ 133,144 and rounds once above (the paper's K = 2304 example: 2304 × 127² = 37,161,216 > 2^24); split-K int32 slices add exactly, so a split-K int8 GEMM gives the unsplit GEMM's bits (kin gpu_67/gpu_125); (b) the deferred finalizer — mode 5's finalization can fuse INTO the next layer's kernel (`hcNormWriteDownSiluQuantRfPrefillDet5Fused`, `src/qwen4/hc.zig` HC mode 15; the `Det5Deferred` struct carries y_acc/ht_key/ht_val/ovf_bloom across the boundary; kin rust_perf B463 background-store-deferred-to-step-boundary); (c) the retrofit exactness boundary — a converted row is exact only when every source group's scale spans ≤ 127/12 ≈ 10.6× AND shares one common step, and the converters REFUSE f32 affine scales outright because with them "the result can depend on whether the compiler fuses the multiply and the add" (the input class whose bits the exactness contract cannot pin; kin gpu_83's exactness-contract family); (d) the B256F narrow-kernel bit disclosure — the M 1–16 NSG-slice fold vs the 17–64 single-order fold give different bits across BM tiers, disclosed shape-dependent bits; (e) Multi3 one-launch-three-inputs (q/k/v row ranges over stacked weights — qkv-stacked kin, entries_05 F1); (f) the MPP-layout runtime probe ("the destination layout of every launched matmul2d op on the running OS") + refusal functions returning reasons in words + the tune table keyed (machine, kind, N, K, M); (g) the dead-test disclosures (the OUR green-zero class) — the mode-5 determinism test and the RQ_FAST parity test are `test` blocks NOT called by `src/tests.zig`, mode 1 and mode 4 have NO output test, and "No test compares outputs across batch sizes or machines"; the fused Stage-1 test allows one code + `1e-3 × max(|s|, 1)` scale drift where the code comment says "bit-exact" (the comment-vs-test mismatch, recorded never a rule); (k) the HINT4L switch (`TNX_HINT4L_MOE_S2_DET_I32`, default 2, only 2 or 5) SELECTS THE DEFAULT on other values where the HINT8 switch REFUSES them — the two switches' invalid-value semantics differ, know which you wire; the HINT4XL 128-value block form (`L4G16M8-H128-B128F`) exists in the quantizer spec with NO kernel (the spec/kernel divergence disclosed in their own gaps table); (l) the HINT4 paired-M form pairs two consecutive 64-row tiles of one expert so one threadgroup reads the weights once for 128 rows (`routePairTilesHint4l`) — tile-pairing weight-read economics adjacent to gpu_145's schedule-order sharing, recorded not faced; (m) the route histogram arithmetic — "A wide batch does not guarantee that any one expert receives enough rows to fill a tile. In a top-8 layer with 256 experts, 16 tokens generate 128 assignments ... Measure the histogram before choosing the projection kernel" (paper 6.5; context for the gpu_148 face). Source: davidtai/turbonax @ aa0091957f28c48d1923234ad29e6eeda053dca2 — docs/det-i32.md (the Summary/Cautions/switch tables), hint8_moe_fused.metal :628-640 (the static_assert), :679-684 (mode 1), :686-716 (mode 2), :711-756 (mode 4), :757-791 (mode 5 + the simd_any branch), :795-803 (the f32 fallback + the hover NaN), hint8_moe_fused.zig :1212-1218 (the topk limits), :2808-2810 (the default), :5081-5110 (the refusal + the sorted admission), paper Appendix K (the incident + the enforcement halves), paper Appendix D.3 (the exactness bounds). Batch 528 / Research 525 / Plan 525. FACE ×2 (Batch 628d — Plan 635 T5 / Research 639, count-neutral; both quotes byte-verified at the pins 2026-12-29): (1) THE PER-ADDEND PRE-CLAMP BOUND (neptune @ `b58d15aecd8e` MPL-2.0, src/flip.rs:568 + :1017-1021 + :1060 + :1072-1075; the inference CORRECTED at verdict 71294e91 r1 — the bound is per-OPERAND, never an accumulator guarantee) — the GPU P2G APIC scatter (quadratic B-spline, 3×3×3 = 27 nodes written per PARTICLE) converts each addend through `i32(round(clamp(mw * FIXED_SCALE, 0.0, 2000000.0)))` and `i32(round(clamp(mw * v_apic.* * FIXED_SCALE, -10000000.0, 10000000.0)))` — FIXED_SCALE 8192 (2^13, flip.rs:568), the clamp BEFORE the round (:1017-1021) — so every operand entering `atomicAdd(&mac_accum[…])` (:1072-1075) is provably inside the i32 domain: the conversion can neither overflow nor fabricate an out-of-range integer. THIS RULE OWNS the pre-quantize-for-associative-adds law; neptune adds the per-OPERAND conversion bound (the upstream velocity clamp 'clamp(vel + c_mat * dpos, vec3<f32>(-max_vel), vec3<f32>(max_vel))' :1060 bounds the inputs, the per-addend clamp bounds the conversion). THE OCCUPANCY CAVEAT (the honest limit, disclosed in-rule): the bound covers each ADDEND, not the ACCUMULATOR — one node receives one contribution per particle in its stencil and the particle count per node is not bounded in this code, so accumulator safety rests on an occupancy assumption (≈214 same-sign max-magnitude addends fit i32 — a density bound ASSUMED, no assert pins it and no spawn-rule citation is carried), and the workgroup-tile sums join mac_accum (:1086-1111) with no further clamp; the same race-free motivation verbatim flip.rs:16 'overflow-safe fixed-point `atomic<i32>` accumulators' + :57-58 'Fixed-point integer scale used for race-free `atomic<i32>` P2G scatter in WGSL'. (2) THE CPU 64-BIT (HI, LO) TWIN (Foreplay @ `2df00741a6de` MPL-2.0, foreplay-physics/src/neural_deform.rs:566-625 — the Tiny-NeDO v3 gradient accumulator, GPL-family clean-room of tinyNeDO MIT/Apache-2.0 WGSL shaders, transcription-only; the flag claim CORRECTED at verdict 71294e91 r1) — `DeterministicFixedPointGrad64` states the associativity law in its own doc verbatim: 'Integer addition modulo $2^{64}$ is strictly associative and commutative, so the accumulated gradient is bit-identical regardless of constraint/pair iteration order.' — the ingest-side quantize ONCE ('Adds `round(c * 2^32)` in 64-bit two's complement fixed point.') with the per-ADDEND admission arm latching a sticky `overflow_or_nan` bit on a non-finite or GRAD_FIX_LIMIT-exceeding input (the ceiling 2^24, :46-48), the split hi/lo carries summed with wrapping adds, and one conversion back ('Converts the 64-bit fixed-point value `(hi, lo)` in units of $2^{-32}$ back to `f32`.'). THE FLAG'S HONEST SCOPE (corrected at verdict 71294e91 r2 — the accumulator is SIGNED: `to_f32` reads `hi & 0x8000_0000` as the sign bit, so same-sign headroom is 2^63/2^56 = 128, never the unsigned 2^64 count): the sticky bit covers the ADDEND scale only — the RUNNING SUM is `wrapping_add` on hi/lo with NO overflow latch, so ~128 same-sign max-magnitude addends (each |round(c·2^32)| ≤ 2^56 under the 2^24 ceiling; the r2 reviewer's own simulation flips the sign at addend 129) wrap the accumulator SILENTLY; the law this face contributes is the per-addend admission + the associativity contract, never a sum-safety claim — a port wanting sum safety adds a counting or carry-latch arm beside the sticky bit. The compose: TurboNAX owns the GPU int32 atomic grid + the refusal-to-fallback law; neptune adds the per-addend clamp half; Foreplay adds the CPU 64-bit twin + the sticky ADDEND flag (the loud-sentinel demand scoped honestly: the sentinel watches the input class, not the sum). THE FAIL-LOUD READ-BACK AMENDMENT (Batch 628f — Plan 635 T6 / Research 639, count-neutral, the roster's Issue-940 fail-loud arm — the conversion side of the sticky bit verified at the pin 2026-12-29, neural_deform.rs:621-624): the admission side is half the contract — `to_f32()` reads `if self.overflow_or_nan { return f32::NAN; }` : an accumulator whose admission gate tripped does not emit the sum of the surviving addends as if it were the answer — the boundary read POISONS to NaN — the VALUE read refuses: every consumer that reads the gradient VALUE through `to_f32`/`to_vec3` sees the loss instead of a plausible number (the deterministic path refuses to fabricate) — but the poison does NOT reach every consumer unscoped: `max_grad_norm = max_grad_norm.max(g.length())` (:2224) DISCARDS NaN (f32::max is NaN-ignoring), so the reported norm can stay finite while the gradient value is poisoned — the loud sentinel covers the value path, the norm statistics path can read around it. THE PAIR is the Issue-940 family's fail-loud contract at the accumulator boundary: pin what you can represent (the associativity contract), refuse what you cannot (the sticky poison) — the TurboNAX refusal law's CPU twin (that host refuses the CALL at dispatch, :5091 'Explicit deterministic requests must never fall through to float atomics'; this read refuses the VALUE at conversion) — AND THE CAVEAT RESTATED (the r2 scope note): the sticky bit watches the ADDEND class only — the running-sum wrap sets NO latch, so 'refuse what you cannot' covers admission-tripped reads, never the silent wrap class (the ~128-same-sign-addends bound above). FACE (Batch 649 — Plan 650 / Research 653, count-neutral — the RAVINE PARCEL-SPLAT instance, diffusionstudio/procedural-webgpu-vegitation @ `0aa45e9ddb3008472da2518be7f75d680aa9022c` MIT, quotes byte-verified at the pin 2027-01-01): the waterfall parcel plane quantizes the SAME way — opacity.wgsl:20-38 `const precisionQ=16777216.;` (2^24) then `fn intercept(...)`: the tent-flux `let q=volume*max(0.,speed+surface.y)*(1.-abs(h)/band)/band;` (:33) converts per-addend `let units=vec4i(round(vec4f(1.,drift,bubbles)*q*precisionQ));` (:34) and the four `atomicAdd(&impulse[j].volume/lateral/axial/bubbles, units.*)` (:35-38) are i32 adds — integer-associative, arrival-order-free, the owner law's WGSL instance at pool-contact resolution (the deposit() trilinear 2×2×2 splat at :65-73 rounds the SAME way, `u32(weight.x+0.5)`, and the read-back divides the 2^24 scale out, spread() :96 `accum*((25.*25.)/(precisionQ*norm))`). THE DIVERGENCE (the face's honest content, vs the neptune per-addend-clamp arm above): the ravine converts with NO clamp before the round — the operand bound rides the physics of q (a flux integral bounded by the sim's own units) and is NEVER asserted; a port inheriting the form without the physics bound has neptune's guard half absent — the per-addend clamp is the guarded arm this instance lacks, disclosed, not a defect claim. THE PRE-WEIGHTED-SPLAT CLAUSE: the tent kernel `(1.-abs(h)/band)/band` folds INTO q BEFORE the quantize — the splat weight rides the addend (pre-weighted-splat family; the GPU-side splat-weight axis stays owned by the splat family, cite never merge)."#.to_string(),
            ref_shape: r#"// THE DEFECT: the MoE Stage-2 scatter adds each expert's weighted
// row into the token's output with f32 adds whose ORDER is the
// threadgroup arrival order -- not fixed by the kernel, so the output
// BITS move between runs (f32 add is non-associative) and one flipped
// last bit at a near tie moves every later greedy round boundary.
#![allow(dead_code)]

/// One relaxed f32 atomic add per expert row; `order` is the arrival
/// order the hardware happened to pick this run.
fn f32_scatter_in_order(order: &[usize], addends: &[f32]) -> f32 {
    let mut acc = 0.0f32;
    for &i in order {
        acc += addends[i];
    }
    acc
}

/// The f32 path's sentinel rule (src/mpp.metal rule 2): an element the
/// kernel cannot hold arrives as NaN and NaN POISONS the row -- loud.
fn f32_scatter_with_hover(order: &[usize], addends: &[f32], hover: usize) -> f32 {
    let mut acc = 0.0f32;
    for &i in order {
        acc += if i == hover { f32::NAN } else { addends[i] };
    }
    acc
}

#[test]
fn f32_order_changes_the_bits() {
    let addends = [1.0e8f32, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let a = f32_scatter_in_order(&[0, 1, 2, 3, 4, 5, 6, 7], &addends);
    let b = f32_scatter_in_order(&[7, 6, 5, 4, 3, 2, 1, 0], &addends);
    assert_ne!(a, b, "the f32 path is order-dependent by construction");
}

#[test]
fn f32_hover_is_loud_nan() {
    // the lossy path's sentinel: the skipped element arrives as NaN and
    // the NaN is VISIBLE in the output.
    let addends = [1.0f32, 2.0, 4.0];
    let y = f32_scatter_with_hover(&[0, 1, 2], &addends, 1);
    assert!(y.is_nan(), "the f32 path shows the skip as NaN");
}"#
            .to_string(),
            opt_pattern: r#"// optimized: each addend is rounded onto a fixed-point int32 grid
// BEFORE the atomic add -- integer addition is exact + associative, so
// EVERY arrival order gives the same bits -- and one finalizer converts
// the sum back to float. Mode 1 clips silently at +/-1023.99 (Q13.18);
// modes 2/5 keep Q9.22 main + a split overflow store (Y_HI / log) with
// the split clamped at +/-2^31, no clamp flag; hover-class elements are
// skipped but MODE 5 SIGNALS them (bit 31) -- the deterministic form
// keeps the loud sentinel the f32 path had as NaN. The typed cost: the
// 2^-18 / 2^-22 grid -- these are NOT the f32 path's bits.

pub const GRID18: f32 = 262_144.0; // 2^18 (mode 1, Q13.18)
pub const GRID22: f32 = 4_194_304.0; // 2^22 (modes 2/5, Q9.22)

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DetMode {
    One,
    Two,
    Five,
}

/// The overflow store, one output row's worth (the source carries the
/// whole [M, H] arrays; one row is the fixture's window).
#[derive(Default, Debug)]
pub struct Ovf {
    pub flag: u32, // Y_OVF[0]: bit0 overflow recorded, bit1 store full
    pub row_bit: bool, // Y_ROW_OVF for row 0
    pub hi: i64,   // the Y_HI accumulator (mode 2)
    pub log: Vec<(usize, i32)>, // the mode-5 (index, hi) log
    pub hover_signal: bool, // bit 31 of the overflow counter (mode 5)
}

fn rint(v: f32) -> f32 {
    v.round_ties_even() // Metal rint: round half to even
}

/// One atomic addend, source-exact per mode.
fn det_add(acc: &mut i32, ovf: &mut Ovf, v: f32, hover: bool, mode: DetMode) {
    if hover {
        // the hard clause: every DET mode skips the element (the f32
        // path added NaN); mode 5 keeps the loud signal.
        if mode == DetMode::Five {
            ovf.hover_signal = true;
        }
        return;
    }
    if mode == DetMode::One {
        // Q13.18: clamp +/-1023.99 FIRST, no flag, ever.
        let clipped = v.clamp(-1023.99, 1023.99);
        *acc += rint(clipped * GRID18) as i32;
        return;
    }
    if v.abs() < 32.0 {
        *acc += rint(v * GRID22) as i32;
        return;
    }
    // |v| >= 32: clamp to +/-2^31 first (no clamp flag), then split.
    let fc = v.clamp(-2_147_483_648.0, 2_147_483_648.0);
    let hi = (fc * 0.031_25).trunc() as i64; // v/32 exact in f32
    let lo = rint((fc - hi as f32 * 32.0) * GRID22) as i32;
    *acc += lo;
    if mode == DetMode::Two {
        ovf.hi += hi;
        ovf.flag |= 1;
        ovf.row_bit = true;
    } else {
        ovf.log.push((0usize, hi as i32));
    }
}

/// The finalizer: float(sum) * 2^-b (+ the mode-2 hi rows via fma),
/// order-free -- it reads only the integer sum.
fn finalize(acc: i32, ovf: &Ovf, mode: DetMode) -> f32 {
    let mut f = acc as f32 / GRID22;
    if mode == DetMode::One {
        return acc as f32 / GRID18;
    }
    match mode {
        DetMode::Two if ovf.row_bit => f = ovf.hi as f32 * 32.0 + f,
        DetMode::Five => {
            let hi_sum: i64 = ovf.log.iter().map(|&(_, h)| h as i64).sum();
            f = hi_sum as f32 * 32.0 + f;
        }
        _ => {}
    }
    f
}

/// The host refusal law: an explicit DET request the kernel cannot take
/// is a TYPED error naming the config -- never a silent f32 fallback.
fn det_request(config_topk: usize, mode: DetMode) -> Result<(), String> {
    let limit = match mode {
        DetMode::One => 8,
        DetMode::Two | DetMode::Five => 15,
    };
    if config_topk > limit {
        return Err(format!(
            "invalid TNX_MOE_S2_DET_I32 config (topk {config_topk} > limit {limit})"
        ));
    }
    Ok(())
}

fn permute_order_independence(
    depth: usize,
    perm: &mut Vec<usize>,
    used: &mut Vec<bool>,
    addends: &[f32],
    first: &mut Option<(i32, f32)>,
) {
    let n = addends.len();
    if depth == n {
        let mut acc = 0i32;
        let mut ovf = Ovf::default();
        for &i in perm.iter() {
            det_add(&mut acc, &mut ovf, addends[i], false, DetMode::Two);
        }
        let f = finalize(acc, &ovf, DetMode::Two);
        match *first {
            None => *first = Some((acc, f)),
            Some((a0, f0)) => {
                assert_eq!(acc, a0, "int32 sum moved with order");
                assert_eq!(f.to_bits(), f0.to_bits(), "final bits moved with order");
            }
        }
        return;
    }
    for i in 0..n {
        if !used[i] {
            used[i] = true;
            perm.push(i);
            permute_order_independence(depth + 1, perm, used, addends, first);
            perm.pop();
            used[i] = false;
        }
    }
}

#[test]
fn fixed_point_is_order_independent() {
    // all 8! arrival orders give the SAME acc bits and the SAME final
    // float -- the property the f32 path cannot give.
    let addends = [1.0e8f32, 1.0, 0.5, -0.25, 1.0e7 + 0.125, 2.0, 0.1, 3.5];
    let mut perm = Vec::new();
    let mut used = vec![false; addends.len()];
    let mut first: Option<(i32, f32)> = None;
    permute_order_independence(0, &mut perm, &mut used, &addends, &mut first);
    assert!(first.is_some());
}

#[test]
fn det_bits_differ_from_f32_bits() {
    // the honest contract: the grid is a typed cost -- NOT the f32 path.
    let addends = [0.1f32, 0.2, 0.3];
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    for &v in &addends {
        det_add(&mut acc, &mut ovf, v, false, DetMode::Two);
    }
    let det = finalize(acc, &ovf, DetMode::Two);
    let f32sum: f32 = addends.iter().sum();
    assert_ne!(det, f32sum, "the 2^-22 grid is not the f32 path");
}

#[test]
fn mode_one_clips_silently_at_1023_99() {
    let addends = [2000.0f32, 1.0, 2.0];
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    for &v in &addends {
        det_add(&mut acc, &mut ovf, v, false, DetMode::One);
    }
    let clipped = 1023.99f32 * GRID18;
    let want = (clipped as i64 + 1 * GRID18 as i64 + 2 * GRID18 as i64) as i32;
    assert_eq!(acc, want, "mode 1 clipped 2000.0 to 1023.99");
    assert_eq!(ovf.flag, 0, "mode 1 sets NO overflow flag");
    assert!(!ovf.row_bit);
}

#[test]
fn split_clamps_at_2pow31_with_no_clamp_flag() {
    // 5.0e9 clamps to 2^31 BEFORE the split: hi = 2^31/32 = 2^26.
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    det_add(&mut acc, &mut ovf, 5.0e9, false, DetMode::Two);
    let hi = ovf.hi;
    assert_eq!(hi, 67_108_864, "hi came from the CLAMPED value (2^26), not the true 156250000");
    assert_eq!(ovf.flag, 1, "the overflow flag records the SPLIT, no separate clamp signal exists");
}

#[test]
fn hover_skips_but_mode_five_signals_loud() {
    let addends = [1.0f32, 2.0, 4.0];
    let mut acc = 0i32;
    let mut ovf = Ovf::default();
    for (i, &v) in addends.iter().enumerate() {
        det_add(&mut acc, &mut ovf, v, i == 1, DetMode::Five);
    }
    assert!(ovf.hover_signal, "mode 5 keeps the loud sentinel for the skip");
    let want = (1.0 * GRID22) as i32 + (4.0 * GRID22) as i32;
    assert_eq!(acc, want, "the hover element was skipped, the rest added exactly");
}

#[test]
fn det_refusal_names_the_config_never_falls_back() {
    // explicit deterministic requests REFUSE typed -- never a silent
    // fallthrough to the f32 atomics.
    let err = det_request(16, DetMode::Two).unwrap_err();
    assert!(err.contains("topk 16") && err.contains("15"), "the refusal names the config: {err}");
    assert!(det_request(8, DetMode::Two).is_ok());
    let err1 = det_request(9, DetMode::One).unwrap_err();
    assert!(err1.contains("8"), "mode 1's own limit is 8: {err1}");
}"#
            .to_string(),
        },
    ]
}
