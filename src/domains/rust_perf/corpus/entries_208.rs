//! Entries slice — Batch 611 (2026-12-25): the microgpt-blood mining
//! batch (Plan 604 — Research 609 the controlling record, verdict gate
//! session `97c00830-dbe1-46c2-ab91-5c0782ff6f3f` r1 REVISE → r2 AGREE;
//! conditions folded: one-commit face landing, re-dedup at authoring HEAD,
//! the Research-070-row-26 backlink — Research 609 IS the backlink).
//! Source: github.com/vixhal-baraiya/microgpt-blood @ `4047c5838a7f32e
//! 91960b852d9f0c366e0990090` (MIT, Blood 0.0.22 language; 1 commit
//! 2026-12-24; clone `.raw/microgpt-blood` KEPT until landing, rm at
//! landing per the .raw law). ONE `rust_perf` rule here (the batch lead);
//! the batch's 5 count-neutral faces ride THEIR OWNERS same commit:
//! the kernel-opt hosts: `entries_gpu_02` (R1's second instance) + `entries_gpu_195`
//! (F3's CPU-scalar twin) + `rust_perf` `entries_03` (R2's attention-score
//! member + F1's compose-adjudication via `entries_142`) + `entries_01`
//! (F2's prefix-table member) + `entries_142` (F1's direct-exp member).
//! THE CONTROLLING LINEAGE: Batch 62 / Research 070 mined microGPT-C —
//! `.research/070_microgpt_c_cpu_simd_distill.md` row 26 already graded
//! the deferred-s² candidate C+ and DROPPED it; this batch records
//! the second instance as a face, never re-argues the drop. Fixtures:
//! `corpus/fixtures/b611_perf_fixtures.rs` — ORIGINAL models only (the
//! Blood `simd<f32,4>` API and `@overflow(wrap)` semantics mean fixtures
//! are full reproductions, not transliterations), standalone debug AND
//! -O. Dedup greps re-run at authoring HEAD (see in-rule; the plan's
//! landing condition).

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![r3_exit_weighted_early_exit_stays_branchful()]
}

// ---------------------------------------------------------------------------
// R3 — exit-weighted-early-exit-stays-branchful (the batch lead; rust_perf,
// dispatch category, suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r3_exit_weighted_early_exit_stays_branchful() -> PerfRule {
    PerfRule {
        rule_id: "exit-weighted-early-exit-stays-branchful".to_string(),
        name: "an inverse-CDF (cumulative-weight) sampling pick whose exits are EARLY on average stays a branchful early-exit scan — the branchless full-scan+select twin pays the whole N twice (full walk + selection) on every draw, while the data-dependent branch walks only the expected-prefix length and, even when mispredicted, lets the backedge prime the next token's chain; do NOT de-branch this loop on the branchless-enables-SIMD folk rule — the running cumulative sum is a sequential dependency chain no de-branching can vectorize, so the branchless twin buys none of the SIMD win and pays the full scan unconditionally".to_string(),
        category: "dispatch".to_string(),
        buggy_code: r##"// NAIVE (per the folk rule "data-dependent branch in a hot loop →
// branchless"): a peaked inverse-CDF sampling pick re-written as a
// full scan + selection — every draw walks ALL N cumulative weights
// and then selects, no early exit anywhere. The running sum chains,
// so this does not vectorize either — the "SIMD win" never arrives.
//
// This is the LITERAL replacement one microGPT port measured SLOWER
// (495 vs 434 cycles/token on the same decode loop).
pub fn sample_branchless(cum_weights: &[f32], total: f32, r: f32) -> usize {
    let target = r * total;
    let mut cum = 0.0f32;
    let mut below = 0usize;
    for &w in cum_weights {
        cum += w;
        below += usize::from(cum <= target); // full walk, always
    }
    below // the first index where cum exceeds target — computed AFTER a full scan
}"##.to_string(),
        fixed_code: r##"// OPT: keep the data-dependent early exit. Under peaked draws the
// expected scan is a short prefix of the vocabulary; the branch is
// often mispredicted, but its misprediction costs less than the
// unconditional full walk, and the loop's backedge prediction primes
// the NEXT draw's scan on the same chain. The tie rule is the same
// predicate on both arms (`cum <= target` counts / `cum > target`
// exits), so the picks agree bit-for-bit — the fixture pins identity.
pub fn sample_early_exit(weights: &[f32], total: f32, r: f32) -> usize {
    let target = r * total;
    let mut cum = 0.0f32;
    let mut id = 0usize;
    for &w in weights {
        cum += w;
        if target < cum {
            return id; // the exit fires EARLY on average under peaked draws
        }
        id += 1;
    }
    weights.len() - 1 // the r == total tail (same answer the scan arm must give)
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: BENCHABLE-shaped decision content, suggestion-tier — the deciding cell is the same-binary one-process A/B over a fixed seeded draw sequence with the BOTH-QUARTILES bar (the entries_191 R5 law: faster only when Q1 > 1 for the branchless twin, slower only when Q3 > 1; a straddle DEMOTES this rule to its annotation at landing — the ungoat law, same commit). SOURCE: vixhal-baraiya/microgpt-blood @ 4047c5838a7f32e91960b852d9f0c366e0990090 (MIT; Blood 0.0.22, a Clang-backed systems language — the transcription is our own Rust model of the LAW, the Blood `simd<f32,4>` API and `@overflow(wrap)` semantics make direct transliteration unrepresentable). THE SOURCE ANCHOR (docs/PERFORMANCE.md, verbatim — provenance, never our bar): "Replacing the early exit in the sampling loop with branch-free code made it slower, at about 495 cycles. The branch is often mispredicted, but predicting it lets the CPU start the next token early." — against the decode loop's 434 cycles/token baseline; the sampling loop itself is src/microgpt.blood L791-797 (`cum += p; if r < cum { return id }; id += 1` + the `vocab - 1` tail). THE MECHANISM (two halves, both load-bearing): (a) EXIT-WEIGHTED expected scan — under a peaked distribution the draw's target lands inside a short prefix of the cumulative array, so the branchful walk averages the prefix length, not N; the branchless twin pays the WHOLE array on every draw regardless of where the target lands (full walk + the below-counter selection). (b) THE BACKEDGE PRIME — the exited loop's taken-branch/backedge history stays warm for the next token's scan on the same predictor (the source's own reading: "predicting it lets the CPU start the next token early"; the decode loop is serial token-to-token, so the next scan starts while the current chain drains). THE VECTORIZATION REFUSAL (why the folk rule does not apply): the folk rule (branchless-enables-SIMD) is REAL for element-independent predicates — entries_01 `branchless-conditional` (the de-branch → vectorize win), entries_04 `sortedness-check-branchless-accumulate` (the mirrored-regime precedent, its own annotation names the direction split), entries_03 `filter-count-to-any` (Bench 48's vectorized-full-count-beats-early-exit refutation at mid-position hits). NONE of those transfers here: the running cumulative sum is a SEQUENTIAL DEPENDENCY CHAIN — `cum += w` feeds the next compare — so neither arm vectorizes the accumulation, and the branchless twin keeps zero SIMD upside while paying the full scan unconditionally. The admission test for this rule's regime is exactly that negative: de-branching pays only when removing the branch UNLOCKS vectorization or the exit rate is high; in a chained-sum inverse-CDF pick it unlocks nothing. ANTI-REGIMES (all in-rule, fixture-pinned on the counted axis): (a) UNIFORM / LATE exits — when the distribution is flat the expected prefix is ~N/2 and the twin's full walk loses only the exit's select cost: the early exit still never LOSES by more than the branch overhead, but the LAW's margin (and the source's own anchor) is a peaked-draw shape; flat distributions are the disclosed pole where the rule declines to fire. (b) EXPENSIVE loop bodies — when the body between exits is costly (a real kernel per candidate), the exit rate dominates and `entries_81 existential-witness-early-exit-scan`'s arity law governs instead (∃ scans stop at the first witness; this rule is that law's EXIT-WEIGHTED cost twin, adjacent, never merged — the witness law owns WHEN to stop by scan SHAPE, this owns why the stop's BRANCH stays). (c) The branchless-enables-SIMD trade named above (the three owners cited, opposite direction, compose on a serving stack: a vectorized full-count scan IS the right arm where the predicate is element-independent — the same `filter-count-to-any` annotation says so; this rule covers the chained-sum shape where it is not). (d) A maintained alias table / OID (offline alias construction) replaces BOTH arms at heavy repeated sampling over a FIXED distribution — a different mechanism entirely (build-vs-per-call, the entries_01 precompute family's axis), not a de-branching. COMPOSE-CITES (adjudicated in-rule, never merge): `entries_81 existential-witness-early-exit-scan` (∃-vs-∀ scan shape — adjacent as above; the two compose: its law stops the scan, this law keeps the stop's branch); `entries_30 prefilter-skip-density-demotion` — the CONTRAST in the opposite direction (adding a branchy GATE to a vectorizable scan costs ~30% there; here KEEPING the exit costs less than removing it — both are the "the branch decision is a measured regime fact" law, directions differ); `entries_04 sortedness-check-branchless-accumulate` (the corpus's own mirrored-regime precedent — its annotation carries the same direction split at the validation axis); `entries_01 branchless-conditional` + `entries_03 filter-count-to-any` (the branchless-enables-SIMD owners, opposite direction, cited never merged). DETERMINISM CLAUSE: the A/B verdict is same-binary in one process, interleaved pairs, seeded draw sequence fixed at fixture-authoring time; per-pair ratios are branchless-over-branchful, quantiles by linear interpolation, verdict BOTH quartiles (Q1 > 1.0 ⇒ "slower" for the twin ⇒ the rule's claim holds; Q3 < 1.0 ⇒ the twin is faster ⇒ the rule DEMOTES; straddle ⇒ within-noise ⇒ DEMOTES — a tie is a loss, never a pass). Also pinned per-draw: exact token identity between the arms (the tie predicate `cum <= target` on both sides, the r==total tail pinned) — a mismatch is a fixture bug, never a verdict. MEASUREMENT POSTURE: the official cell runs on a QUIET rig (bmo) — the m3 authoring box was contended (load 37/16, 21 contenders) at batch time; the fixture prints its rig-provenance line beside the verdict. DEDUP (re-run at authoring HEAD 54163518a, 3+ vocabularies over src/domains/*/corpus): 'homogeneous|scale.invariant' → zero owners of norm-degree folding outside the B29 host (the face's axis, not this rule's); 'lane-per-head|independent reduction' → ZERO; 'branchless|branchful|early.exit' → the four owners named above (all adjudicated, none owns the chained-sum inverse-CDF shape), entries_135/109's 'homogeneous cohort' hits are unrelated senses; 'cumulative|inverse-cdf|alias' → entries_01's prefix-sum query family (a caching layout, not a sampling pick) + entries_161's bit-sliced SELECT (rank, not sampling; its constant-time pick is the SECURITY twin — a timing-channel posture this rule does not claim); 'sampling loop' → entries_42's splash family (queue composition) + entries_01's kumo face (id resolution) — unrelated senses. UPSTREAM: PRESENT at the pin (their landed early-exit decode path; the branchless twin is THEIR reported negative) — decision content only, never a PR (P113: single-commit repo, every pattern their own landed decision). FIXTURE: corpus/fixtures/b611_perf_fixtures.rs — f611_r3a identity (the arms agree per draw over the seeded sequence, the tail pinned), f611_r3b the exit-weighted census (the expected-prefix count under peaked vs uniform draws — the COUNTED axis, load-invariant), f611_r3c the TIMING A/B (interleaved pairs, both-quartiles verdict, the demote is honest), f611_r3d the branchless-SIMD arm PRESENT and correct, DISCLOSED-NOT-GRADED (the trade named; no timing claim rides it), f611_f1a/f1b the direct-exp band re-derivation [1.0000-1.0615 measured] + the saturation-vs-wrap domain-guard arm. Batch 611 / Plan 604 / Research 609. RIDER (Batch 645 / Plan 645 / Research 647 — the TABULATION-side twin, count-neutral): M4cs/Neuron.ttf @ 9c62539005715d89318de704e0ead87c6b5a9ad0 (UNLICENSED, decision-content) diffusion/engine/posterior.mjs `register()` bins a trained categorical distribution by advancing ONE monotone cursor PER CANDIDATE over its sorted threshold row as the noise-bin index rises — `while (states[v] < per && raw[rows[v]+states[v]] <= u) states[v]++` — O(bins + per-candidate) tabulation instead of a per-bin search, with the in-source comment naming both halves of the contract: "CDF thresholds are nondecreasing. Advance a monotone cursor per candidate. The equality case follows the sampler's upper bound." — the `<=` tie at QUANTIZATION is the bin-routing contract the cumulative scan this rule governs consumes downstream, so a tie flipped at tabulation time biases every draw after it; the equality-pin discipline is the same family as `entries_gpu_135 topk-sampler-specialization-carries-general-tie-rule` (a specialized sampler carries the general tie rule — the tabulator IS the specialized sampler here). The scan-side law stays this rule's; the cursor + equality-pin live at the table build."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
