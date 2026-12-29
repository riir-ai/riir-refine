//! Entries slice — Batch 645: the Neuron.ttf transcription (Plan 645 —
//! Research 648 the controlling record; distill verdict AGREE round 2,
//! session `b1743740-f90c-47c1-89e5-480fca43285a`; owner "do mine"
//! 2026-12-29). Source: github.com/M4cs/Neuron.ttf @
//! `9c62539005715d89318de704e0ead87c6b5a9ad0` (UNLICENSED — decision-content
//! transcription only, ORIGINAL Rust models, the source is never pasted).
//! TWO `rust_perf` rules here: R1a the SWAR guard-digit lane-packed signed
//! dot (arithmetic, the batch lead) + R2b the lookup-row reachability
//! proof (complexity). The batch's count-neutral faces ride THEIR OWNERS
//! same commit: `entries_gpu_01` (R1b's CPU-scalar subset-sum instance) +
//! `entries_208` (R2's tabulation-side twin). R3 (the joint-table
//! factorization) DROPPED — GSUB-host-motivated fix-space, no Rust
//! consumer surface (recorded in Research 648). Fixtures:
//! `corpus/fixtures/b645_guard_digit_fixtures.rs` — standalone debug AND
//! -O. Dedup re-run at authoring HEAD (in-rule; the plan's landing
//! condition).

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![
        r1a_swar_guard_digit_lane_packed_signed_dot(),
        r2b_lookup_row_reachability_proof_before_omission(),
    ]
}

// ---------------------------------------------------------------------------
// R1a — swar-guard-digit-lane-packed-signed-dot (the batch lead; rust_perf,
// arithmetic category, suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r1a_swar_guard_digit_lane_packed_signed_dot() -> PerfRule {
    PerfRule {
        rule_id: "swar-guard-digit-lane-packed-signed-dot".to_string(),
        name: "pack four bounded signed accumulators into ONE integer as 12-bit lanes behind a per-lane guard bias and a DATA-CHECKED L1 bound, with a typed scalar fallback — one add updates four channels, and the bound check is what keeps it exact".to_string(),
        category: "arithmetic".to_string(),
        buggy_code: r#"// THE DEFECT: lanes packed with NO per-lane guard and NO bound check.
// Each lane is 12 bits; a lane whose signed sum leaves [0, 4095] either
// carries into the next lane up (sum >= 4096) or borrows from it
// (sum < 0) — the unpacked reads are plausible but WRONG, and nothing
// at the call site can tell.
#![allow(dead_code)]

const RADIX: i64 = 4096;

fn dot_unguarded(bits: &[u8], weights: &[i16]) -> [i32; 4] {
    // One add per input updates all four lanes together — the win this
    // trick exists for. But nothing proves the lanes stay in range.
    let mut acc = 0i64;
    for (d, &w) in weights.iter().enumerate() {
        let bit = i64::from((bits[d >> 3] >> (d & 7)) & 1);
        acc += bit * (i64::from(w) << (12 * (d % 4)));
    }
    let mut out = [0i32; 4];
    for (l, slot) in out.iter_mut().enumerate() {
        *slot = ((acc >> (12 * l)) & 0xFFF) as i32; // garbage past the bound
    }
    out
}"#
        .to_string(),
        fixed_code: r#"// THE FIX: a per-lane guard bias starts every lane at 2048, a
// DATA-CHECKED bound (per-lane sum of |weights|) refuses to pack past
// the guard's headroom, and the unbounded case falls back to the typed
// scalar path — packing stays exact by construction, never by hope.
#![allow(dead_code)]

const RADIX: i64 = 4096;
const MID: i64 = 2048; // the guard: every lane stays in [1, 4095]

fn dot_guarded(bits: &[u8], weights: &[i16]) -> Option<[i32; 4]> {
    // Data-checked bound: the worst-case lane sum is the sum of that
    // lane's term magnitudes. Past MID the guard cannot hold — refuse.
    let mut limit = [0i64; 4];
    for (d, &w) in weights.iter().enumerate() {
        limit[d % 4] += i64::from(w).abs();
    }
    if limit.iter().any(|&v| v >= MID) {
        return None; // typed fallback: the scalar path owns this input
    }
    // Precompute each weight's PACKED column once; per set bit, ONE add
    // updates all four lanes together.
    let mut acc = MID * (1 + RADIX + RADIX * RADIX + RADIX * RADIX * RADIX);
    for (d, &w) in weights.iter().enumerate() {
        let bit = i64::from((bits[d >> 3] >> (d & 7)) & 1);
        acc += bit * (i64::from(w) << (12 * (d % 4)));
    }
    let mut out = [0i32; 4];
    for (l, slot) in out.iter_mut().enumerate() {
        let lane = (acc >> (12 * l)) & 0xFFF; // exact: 1..=4095 by the bound
        *slot = (lane - MID) as i32; // the guard leaves with the unpack
    }
    Some(out)
}

fn dot_scalar(bits: &[u8], weights: &[i16]) -> [i32; 4] {
    let mut out = [0i32; 4];
    for (d, &w) in weights.iter().enumerate() {
        let bit = i32::from((bits[d >> 3] >> (d & 7)) & 1);
        out[d % 4] += bit * i32::from(w);
    }
    out
}

#[test]
fn packed_matches_the_scalar_oracle_in_bound() {
    // per-lane sums +2047/-2047: the guard holds at both packed extremes
    let bits = [0xFFu8; 2];
    let mut w = vec![0i16; 16];
    for l in 0..4 {
        w[l] = 1024;
        w[l + 4] = 1023;
    }
    assert_eq!(dot_guarded(&bits, &w), Some(dot_scalar(&bits, &w)));
    let mut wn = vec![0i16; 16];
    for l in 0..4 {
        wn[l] = -1024;
        wn[l + 4] = -1023;
    }
    assert_eq!(dot_guarded(&bits, &wn), Some(dot_scalar(&bits, &wn)));
}

#[test]
fn the_bound_check_refuses_and_the_fallback_answers() {
    let bits = [0xFFu8; 2];
    let mut w = vec![0i16; 16];
    w[0] = 1024;
    w[4] = 1024; // lane 0 at L1 = 2048: past the guard's headroom
    assert_eq!(dot_guarded(&bits, &w), None);
    assert_eq!(dot_scalar(&bits, &w), [2048, 0, 0, 0]);
}"#
        .to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-platform HERE — the packed form's win shows where SIMD is absent or unprofitable (the source's host is a JS text shaper, i.e. a scalar runtime with one wide integer); on NEON/x86 the SIMD narrow-dot family owns the fast path and the compiler vectorizes the scalar loop. The exactness contract is the fixture's job, not a timing claim. SOURCE: M4cs/Neuron.ttf @ 9c62539005715d89318de704e0ead87c6b5a9ad0 (UNLICENSED — decision-content transcription, original Rust models), diffusion/engine/parts.mjs `lower()` (read in full at the pin), header verbatim: "Exact additive lowering of a trained integer projection. Each group contributes a signed partial dot product, never a final activation, palette index, or output image. GSUB adds, clamps and gates the results." THE MECHANISM (four atoms, all load-bearing): (1) PACKED COLUMNS — each weight becomes `w + 4096*w' + 4096^2*w'' + 4096^3*w'''`, so ONE add per input block updates four channels; the source goes further and precomputes ALL 2^5 subset sums per 5-bit input block (that half is the FACE on `entries_gpu_01 threadgroup-subset-sum-lut-keyed-by-activation` — the same input-keyed subset-sum memo, CPU-scalar instance). (2) THE GUARD BIAS — every lane starts at 2048 (`start = mid*(1+radix+R2+R3)`), so the lane value is `2048 + signed_sum` and stays in [1, 4095] while the sum stays in [-2047, 2047]; a POSITIVE guard prevents inter-lane carries AND borrows — the JS double needs this because a lane's negative sum would borrow from the lanes above it. (3) THE DATA-CHECKED BOUND — `limit[k] = sum_d |kernel[d][k]|` computed from the ACTUAL weights, and `if (K%16 || limit.some(v=>v>=mid)) return scalar(...)` — the source's own in-source law: "Validate the proof bound against the actual weights before packing." The fallback is TYPED and in the same function: the unbounded case is not a guess, it is a refusal. (4) EXACT UNPACK — low lanes by shift+mask, high lanes by division (`lo=x>>>0, hi=Math.floor(x/R2)` — in Rust one `>> 24` serves), the guard subtracts back out per lane, and per-lane offset/bias (`bias.readInt16LE - origin`) applies AFTER the unpack — never inside a lane (the fixture's ±32767 arm proves the in-lane form corrupts). THE BOUNDARY IS 2047/2048, NOT 4095: the guard consumes half the lane, so the pack's true capacity is HALF the naive reading; the fixture pins L1=2047 packing and L1=2048 falling back, all-positive and all-negative sums both exact. ANTI-REGIMES: unbounded or adversarial weights (fallback); a SIMD-available hot path over the same dot (entries_173 `maddubs-dot-127-headroom` and its family own it — on this fleet's aarch64 targets the vectorized form usually wins; this rule is the scalar/portability lane, mirroring why the source needed it in JS); floating accumulators (the trick is integer-exact by construction); lane counts wider than the accumulator's exact mantissa (JS doubles cap at 2^53 — 4x12-bit lanes plus guard fits; Rust i64/u64 caps at 2^63, so 5x12-bit or 4x15-bit lanes also fit, but re-derive the guard budget per width — never carry the 4x12 constant to a new width without re-deriving). ADJUDICATIONS (compose-cites, never merge): `entries_139 swar-byte-scale-lane-mask` — the closest cousin, and the regime neighbor: THAT rule owns a uniform per-byte scale-blend over 16-bit lanes with a MASKED carry-free contract (the mask is the mechanism; no multi-term accumulation, no bound check — its garbage-lane hazard is handled by masking); THIS rule owns MULTI-TERM SIGNED accumulation where the lane value must stay exact through many adds, so the guard bias + the data-checked L1 bound + the typed fallback are the mechanism. Read together they are the scalar-SWAR family's two contracts: mask-when-You-must (139), bound-when-you-accumulate (this). `entries_gpu_27 swar-lane-widened-base3-dp4a-dot` — the GPU digit-decode twin: lane widening against cross-lane carry incl. PER-LANE BIAS SUBTRACTION (vsub4 vs 0x01010101 — the same bias-after-the-lane discipline), and it carries the signed-sum-error-vs-magnitude caveat this rule's fixture honors (error measured against the sum of term magnitudes, never raw relative error). `entries_173 maddubs-dot-127-headroom` — the SIMD int8 pair-dot saturation law: the regime CLAUSE for this rule (where SIMD exists it owns the dot; the +/-127 clamp and the +/-2047 bound are the same headroom shape at different widths — the guard is this rule's counterpart of their headroom). `entries_208 exit-weighted-early-exit-stays-branchful` — different axis (the scan policy over cumulative weights; this rule is the accumulation encoding beneath any such scan). DEDUP re-run at authoring HEAD (3+ vocabularies over src/domains/*/corpus): `guard digit|guard-digit|digit pack|12-bit.*lane` → ZERO exact owners (the 4096 hits are a table width in sec entries_01's fixture; `entries_gpu_01` bitplane-packing is a LAYOUT rule); `swar` → the two cousins named above + B83/B509 bit-SLICED predicates (one bit per lane — no multi-bit signed accumulators); `subset.?sum` → entries_gpu_01 (the face host); `packed accumulator|carry.*lane|lane.*carry` → buffer-packing and digit-lane contexts, none multi-term-signed-under-a-bound. UPSTREAM: PRESENT at the pin (their own landed compiler decision) — decision content only, never a PR (P113; unlicensed source makes the outbound-PR lane fail-closed regardless). FIXTURES: corpus/fixtures/b645_guard_digit_fixtures.rs — f645_boundary (L1=2047 packs, L1=2048 falls back, both ≡ oracle), f645_signs (all-positive lane value 4095, all-negative lane value 1), f645_bias_after_unpack (+/-32767 bias after the unpack exact; the in-lane tamper corrupts and the oracle catches it), f645_repeated_short (repeated bit rows + a short final group — empty lanes hold the guard and unpack to zero), f645_defect (the unguarded pack corrupts a neighbor lane past the bound — plausible-but-wrong, the oracle catches it). Compiled AND executed debug AND -C opt-level=3. Batch 645 / Plan 645 / Research 648."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R2b — lookup-row-reachability-proof-before-omission (rust_perf, complexity
// category, suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
fn r2b_lookup_row_reachability_proof_before_omission() -> PerfRule {
    PerfRule {
        rule_id: "lookup-row-reachability-proof-before-omission".to_string(),
        name: "prove a table row unreachable from the DECLARED input space before omitting it, and fold content-identical rows — a reachability proof, never a frequency census; an omitted-but-reachable row is a silent wrong answer".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// THE DEFECT: rows omitted by a hot/cold census with no reachability
// proof. A rare input still REACHES the dropped row — the lookup misses
// or reads the wrong entry, silently.
#![allow(dead_code)]

#[derive(Clone, PartialEq)]
struct Row {
    next: u8,
}

fn emit_table_by_census(rows: &[Option<Row>], hot: &[usize]) -> Vec<Option<Row>> {
    // "Nobody hits state 3 in the traces" is not a proof — the traces
    // are a sample, the input space is the contract.
    let hot_set: std::collections::HashSet<usize> = hot.iter().copied().collect();
    rows.iter()
        .enumerate()
        .filter(|(i, _)| hot_set.contains(i))
        .map(|(_, r)| r.clone())
        .collect()
}"#
        .to_string(),
        fixed_code: r#"// THE FIX: reachability is PROVED from the transition model over the
// whole declared input alphabet (every reachable state enumerated
// before anything is omitted), identical rows fold to one entry, and
// only proven-dead rows leave the table.
#![allow(dead_code)]

#[derive(Clone, PartialEq, Debug)]
struct Row {
    next: usize,
}

fn reachable_states(rows: &[Row], alphabet: usize) -> Vec<bool> {
    let mut seen = vec![false; rows.len()];
    let mut stack = vec![0usize]; // the start state — always reachable
    seen[0] = true;
    while let Some(s) = stack.pop() {
        for sym in 0..alphabet {
            let t = rows[s].next; // this model: one row per state, sym-independent
            if !seen[t] {
                seen[t] = true;
                stack.push(t);
            }
        }
    }
    seen
}

fn emit_table_proved(rows: &[Row], alphabet: usize) -> Vec<Row> {
    let reachable = reachable_states(rows, alphabet);
    let mut live: Vec<Row> = Vec::new();
    let mut fold: Vec<Row> = Vec::new(); // content-identical rows fold
    for (s, row) in rows.iter().enumerate() {
        if !reachable[s] {
            continue; // PROVEN dead — no input string lands here
        }
        if !fold.contains(row) {
            fold.push(row.clone());
        }
        live.push(fold.last().unwrap().clone());
    }
    live
}

#[test]
fn the_proof_keeps_exactly_the_reachable_set() {
    let rows = vec![
        Row { next: 1 },
        Row { next: 2 },
        Row { next: 3 },
        Row { next: 3 }, // content-identical to state 2
        Row { next: 0 }, // dead: nothing points here
    ];
    let seen = reachable_states(&rows, 8);
    assert_eq!(seen, vec![true, true, true, true, false]);
    let live = emit_table_proved(&rows, 8);
    assert_eq!(live.len(), 4, "only the proven-dead row omits");
    for (i, row) in live.iter().enumerate() {
        assert_eq!(*row, rows[i], "row {i} must survive the proof intact");
    }
}

#[test]
fn the_fold_collapses_content_identical_rows() {
    let rows = vec![
        Row { next: 1 },
        Row { next: 2 },
        Row { next: 3 },
        Row { next: 3 },
        Row { next: 0 },
    ];
    let reachable = reachable_states(&rows, 8);
    let mut folded: Vec<Row> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if !reachable[i] {
            continue;
        }
        if !folded.contains(row) {
            folded.push(row.clone());
        }
    }
    assert_eq!(folded.len(), 3, "rows 2 and 3 fold to one entry");
}"#
        .to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-model — the win axis is emitted-table bytes vs correctness (a validator prices neither; the corpus's MPH family owns the key-to-slot COMPACTION axis, this owns the REACHABILITY-PROOF gate that must precede any omission). SOURCE: M4cs/Neuron.ttf @ 9c62539005715d89318de704e0ead87c6b5a9ad0 (UNLICENSED — decision-content transcription), diffusion/varphoto/wide_compact.mjs header verbatim: "(1) Fold duplicate caption distributions. (2) Prove a pair state unreachable before omitting any spatial row." THE PROOF IS THE CONTENT (read at the pin, lines 59-92): a pair state is omittable only when "For either center outcome all 32 possible inputs must preserve both wings, and the like-endpoint bridge must also agree. The opposite-endpoint bridge then has no path for any input string" — the `diagonal` census enumerates the WHOLE input alphabet (all 32 inputs per center) and proves no input string reaches the opposite-endpoint bridge; only then does `rank[...] = -1` omit it. Two further atoms fold in: content-identical states fold (`tied` — "Global broadcast requires identical states at all six vertices" is the INVARIANT the fold must prove, not assume), and the surviving rows re-emit through a bank split with a capacity invariant ("All six pairs must remain on the same side of the bank boundary"). THE FAILURE MODES, both in-rule: (a) omit-by-census — a frequency sample is not a proof; the rare-but-reachable row vanishes and the lookup silently answers wrong (the fixture's defect arm); (b) fold-by-assumption — merging rows whose content DIFFERS in any reachable cell corrupts every input that reads the merged cell; the fold needs the identity invariant, checked over the reachable set, not asserted. ADJUDICATIONS: the minimal-perfect-hash / frozen-keyset family (`entries_33`-class) owns COMPACT key-to-slot structures — the hash maps every DECLARED key to a slot; THIS rule owns the step before (which states the input space can even reach) and the fold after (which surviving rows are identical) — compose on an emitted-table build, never merge; DFA-minimization is the classical genus (merge equivalent states, drop unreachable ones) — this rule is that law stated for EMITTED LOOKUP TABLES in application code, where the transition model is the code's own logic and the input alphabet is the API contract; the vacuous-digest/green-zero family is a different axis (an assertion satisfied by absent work — this rule is about ABSENT ROWS, and the proof demand is the same instinct: absence needs evidence). REGIME: any build-time/init-time table emission over a declared input space (state tables, dispatch tables, precomputed ladders) — not per-call lookups (a hash map has no rows to omit). FIXTURES: corpus/fixtures/b645_guard_digit_fixtures.rs — f645_reach (the census arm drops a reachable row and answers wrong vs the oracle; the proved arm omits exactly the unreachable set and folds identical rows, ≡ oracle; the tampered incomplete-proof arm — BFS over a SUBSET of the alphabet — misses a reachable row and the oracle catches it). Compiled AND executed debug AND -C opt-level=3. Batch 645 / Plan 645 / Research 648."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
