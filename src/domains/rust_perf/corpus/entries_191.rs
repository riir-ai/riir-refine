//! Batch 558 — the coldwave engine transcription `rust_perf` half
//! (`entries_191`; Plan 572 / Research 578 — the replay-checksum NaN
//! canonicalization + the both-quartiles paired verdict). Source:
//! Coldwave-Engine/coldwave @
//! `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (v0.5.0 tip 2026-12-18;
//! Coldwave License = Apache-2.0 + no-game-engine-product clause —
//! transcription-only GO, ORIGINAL fixtures, decision content only,
//! outbound-PR empty by construction: every candidate is the source's
//! own landed decision at the pin). T0 re-clone `.raw/coldwave` HEAD ==
//! pin EXACT 2026-12-19 (this lane); every load-bearing quote verified
//! at the pin (the reader sheet + lane spot-checks). Fixtures:
//! `fixtures/b558_fixtures.rs` — 9 arms standalone-compiled AND
//! executed at debug AND -C opt-level=3 before entry, zero warnings
//! (the pre-flight caught one fixture authoring defect: the R4
//! order-comparison pushed slots where the claim reads instance-order
//! — instance-index sequence now). The kernel half of this batch lives
//! in `entries_gpu_218` (R4), the shader half in
//! `shader_perf/corpus.rs` (R1 + R3 + the R6 face), the sec half in
//! `sec/corpus/entries_18.rs` (R7a + R7b) — same source, one batch.

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ══ replay-checksum-canonicalizes-nan-bits ══
        PerfRule {
            rule_id: "replay-checksum-canonicalizes-nan-bits".into(),
            name: "a cross-platform replay/checksum comparison hashes float BITS after mapping every NaN payload to ONE canonical value — which payload an operation produces is platform-ordered ('0/0 is positive on Arm, negative on x86, either in WebAssembly'), so a raw-bits hash makes two runs of the same game disagree".into(),
            category: "measurement-honesty".into(),
            buggy_code: r"//! ANTI-PATTERN: the replay checksum folds each float's raw bits.
//! Two machines computed the SAME result but their NaN payloads differ
//! (sign/payload bits are platform-ordered), so the checksums differ
//! and every replay comparison between them false-positives a desync.
//! ORIGINAL model; the law is cited to Coldwave-Engine/coldwave
//! (data.rs::bits / column.rs::hash_into) in context_notes.

fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= u64::from(*b);
        *hash = hash.wrapping_mul(0x1_0000_0001_93DE79);
    }
}

/// Hashes whatever bits the platform produced — payload bits included.
fn checksum_raw(values: &[f32]) -> u64 {
    let mut hash: u64 = 0xCB9293087D74DFC9;
    for v in values {
        fnv1a(&mut hash, &v.to_bits().to_le_bytes());
    }
    hash
}

#[test]
fn same_result_different_sum_across_platforms() {
    // arm64 0/0 -> positive quiet NaN; x86 -> negative quiet NaN.
    let arm_nan = f32::from_bits(0x7FC0_0000);
    let x86_nan = f32::from_bits(0xFFC0_0000);
    let arm = checksum_raw(&[1.0, arm_nan, 2.0]);
    let x86 = checksum_raw(&[1.0, x86_nan, 2.0]);
    // The same computed state, two different sums — the desync
    // false-positive the raw-bits fold manufactures.
    assert_ne!(arm, x86);
}
"
            .into(),
            fixed_code: r"// optimized: every not-a-number is ONE value — the canonical quiet
// NaN with no sign and no payload — BEFORE its bits enter the hash.
// The save writes every NaN as `nan`; the checksum, and every compare
// of kept data, reads them alike. Sequential fold, low byte first
// (the fold ORDER is pinned beside the mapping — an unpinned order is
// the same determinism hole one layer up).
//
fn canonical_bits32(value: f32) -> u32 {
    if value.is_nan() {
        f32::NAN.to_bits()
    } else {
        value.to_bits()
    }
}

fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= u64::from(*b);
        *hash = hash.wrapping_mul(0x1_0000_0001_93DE79);
    }
}

fn checksum_canonical(values: &[f32]) -> u64 {
    let mut hash: u64 = 0xCB9293087D74DFC9;
    for v in values {
        fnv1a(&mut hash, &canonical_bits32(*v).to_le_bytes());
    }
    hash
}

#[test]
fn same_result_same_sum_across_platforms() {
    let arm_nan = f32::from_bits(0x7FC0_0000);
    let x86_nan = f32::from_bits(0xFFC0_0000);
    let wasm_nan = f32::from_bits(0x7FC0_0001);
    let a = checksum_canonical(&[1.0, arm_nan, 2.0]);
    let b = checksum_canonical(&[1.0, x86_nan, 2.0]);
    let c = checksum_canonical(&[1.0, wasm_nan, 2.0]);
    assert_eq!(a, b);
    assert_eq!(b, c);
}

#[test]
fn compare_site_reads_payload_flip_as_no_change() {
    // The canonical equality the kept-data compare uses.
    let a = f32::from_bits(0x7FC0_0000);
    let b = f32::from_bits(0xFFC0_0000);
    assert_eq!(canonical_bits32(a), canonical_bits32(b));
    // The WRITEBACK site needs the bits: where the canonical compare
    // says 'unchanged' the writer may still need to know a payload
    // moved — the bit compare is that site's second spelling, not a
    // contradiction (each site picks the equality its decision needs).
    assert_ne!(a.to_bits(), b.to_bits());
}
"
            .into(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (a determinism/correctness law — the fixture-falsification proof path, no Pareto bench; the dial9/Batch-136 annotation class). THE SOURCE LAW VERBATIM (Coldwave-Engine/coldwave @ pin `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`, Coldwave License — transcription-only; T0 re-clone HEAD == pin EXACT 2026-12-19): `data.rs` — 'The bits the world reads a 64-bit number by: its own, except that every not-a-number is one value, the quiet one with no sign and no payload. Machines disagree on which not-a-number an operation makes (0/0 is positive on Arm, negative on x86, either in WebAssembly), and a save writes every one as nan; so the checksum, and every compare of kept data, reads them alike.'; `column.rs::hash_into` — 'Every not-a-number as one value: see data::bits.' — the fold is FNV-1a over the CANONICAL bits, low byte first; `world/checksum.rs` (enum Part :14, fn hashed :69) folds per-step column hashes into the world checksum; `project/replay.rs` folds the per-step world checksums into the run sum — 'Two runs have the same sum only if their worlds were the same at every step.' THE FULL CHAIN VERIFIED AT THE PIN (the reader sheet). THE WRITEBACK SECOND SITE (`frost_physics/src/sim.rs`): the canonicalizing compare 'reads every not-a-number as one', so a NaN-payload writer falls back to `was.to_bits() != value.to_bits()` + a raw put when it must know the value MOVED — the two spellings coexist BY SITE: canonical for hashes/compares of kept data, bits for the writer deciding whether to put. THE PLATFORM CLAIM IS A VERIFIED FACT CLASS, not this fixture's invention: 0/0 sign across Arm/x86/Wasm is the source's own comment and the known IEEE behavior (Wasm NaN-canonicalization leaves payload freedom to engines). KINSHIPS (adjudicated 3+ vocabularies at claim HEAD: canonical NaN / NaN payload / quiet NaN / checksum / replay determinism): `ane-host-lut-bridge-replays-chain-nan-narrowing` (ane corpus, Batch 530 D3) is the ADJACENT named owner — compose, never merge: THAT owns what a fused replacement must REPLACE the payload WITH (narrow like the library chain it replays, never the hardware's canonical qNaN); THIS owns the CHECKSUM/compare side (one canonical value before hashing so cross-platform replays agree). The kernel `decision-bits-identical-across-shards-fixed-order-on-reduced-stats` (gpu_173) owns cross-shard decision determinism — compose (this is the state-hash spelling of the same determinism instinct); the Issue-940 sync-crossing reduction law composes (the fold ORDER is pinned here beside the mapping — an unpinned sequential order is the same hole; the FNV-1a fold is sequential, low byte first, in this fixture and in the source). REGIME: any replay/rollback/checksum comparison of numeric state that crosses platforms or processes — deterministic-replay test harnesses, rollback-netcode state hashing, save/load round-trip equality, distributed state-sync diffing. ANTI-REGIMES: single-platform same-binary comparisons (the payload is stable there — canonicalizing is harmless but unneeded); compares that MUST distinguish payloads (the writeback site — use the bit spelling, not this one). Fixture: `fixtures/b558_fixtures.rs` f558_r2_nan (three simulated platforms diverge on raw bits and agree on canonical) + f558_r2_fold_order_is_deterministic. Plan 572 / Research 578. Batch 558. FACE (Batch 628f — Plan 635 T6 / Research 639, count-neutral — eris @ `0b5ffbd644d1` MPL-2.0, foreplay-ai/src/encounter_director.rs:35-53 (`fnv1a_update`/`fnv1a_f32`) + the two `state_hash` methods :400-421 (the token pool) + :423-433 (the pacing director), quotes byte-verified at the pin 2026-12-29; T0b — every float in both state folds flows through `fnv1a_f32`, the `active_roles`/`cooldown_until` iterations walk BTreeMaps (sorted-key order by construction), and the module doc pins the purpose: 'Deterministic & Rollback-Friendly: Uses `BTreeMap` storage, transcendental-free smoothing, and canonical FNV-1a [`EncounterPacingDirector::state_hash`] for lockstep and rollback verification'): the rollback-state-hash instance of the canonicalization law — the same canonical quiet-NaN fold (0x7fc0_0000) PLUS the −0.0 fold this rule does not carry (`value == 0.0 → 0u32`, :47-51 — the zero's sign bit is a platform/pragma artifact exactly as the NaN payload is): 'Canonicalize -0.0 and NaN so state hashes stay bit-exact across rollbacks.' (verbatim :45). THE SECOND COMPOSITION PIECE the fold-order law rides structurally: the state iterates BTreeMaps, never HashMaps — the hash is a pure function of the STATE, not of insertion order (a HashMap iteration would reorder the FNV fold run-to-run and no canonicalization saves it; the sorted-map choice IS the sequential-fold pin carried by the data-structure choice). Compose: the rule owns the canonical-mapping axis; the face adds the −0.0 second class and the sorted-iteration structural pin as the law's second instance.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ══ both-quartiles-agree-paired-verdict ══
        PerfRule {
            rule_id: "both-quartiles-agree-paired-verdict".into(),
            name: "a paired A/B change verdict lands only when BOTH quartiles of the per-step ratios agree in sign — faster iff Q3 < 1.0, slower iff Q1 > 1.0, anything else within_noise — never a median-only call, which a straddling tail flips".into(),
            category: "measurement-honesty".into(),
            buggy_code: r#"//! ANTI-PATTERN: the paired A/B verdict reads only the MEDIAN of the
//! per-step ratios. A distribution that is mostly faster with a fat
//! slow tail has median < 1.0 and Q3 > 1.0 — the median-only verdict
//! declares "faster" for a change whose upper quartile says the
//! opposite. ORIGINAL model; the law is cited to Coldwave-Engine/
//! coldwave (frost_remote/src/ab.rs) in context_notes.

fn quantile(sorted: &[f64], share: f64) -> f64 {
    let pos = share * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - pos.floor();
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// The verdict from the median alone.
fn median_verdict(ratios: &mut Vec<f64>) -> &'static str {
    ratios.sort_by(f64::total_cmp);
    let med = quantile(ratios, 0.5);
    if med < 1.0 { "faster" } else if med > 1.0 { "slower" } else { "within_noise" }
}

#[test]
fn median_alone_flips_a_straddling_tail() {
    let mut ratios = vec![0.85, 0.88, 0.90, 0.91, 0.92, 0.93, 0.95, 0.96, 1.40, 1.60, 1.80, 2.00];
    assert_eq!(median_verdict(&mut ratios), "faster"); // the upper quartile disagrees
}
"#
            .into(),
            fixed_code: r#"// optimized: the verdict is the QUARTILE-AGREEMENT gate — faster only
// when Q3 < 1.0, slower only when Q1 > 1.0, everything else
// within_noise. The point estimate stays the MEDIAN of the per-step
// ratios (the house interleaved-paired doctrine); the quartiles are
// the ACCEPTANCE gate, not the estimate. Quantile by linear
// interpolation on the sorted ratios (the clean form).
//
fn quantile(sorted: &[f64], share: f64) -> f64 {
    let pos = share * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - pos.floor();
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

fn quartile_verdict(ratios: &mut Vec<f64>) -> &'static str {
    ratios.sort_by(f64::total_cmp);
    let (q1, q3) = (quantile(ratios, 0.25), quantile(ratios, 0.75));
    if q3 < 1.0 { "faster" } else if q1 > 1.0 { "slower" } else { "within_noise" }
}

#[test]
fn straddling_tail_refuses_faster() {
    let mut ratios = vec![0.85, 0.88, 0.90, 0.91, 0.92, 0.93, 0.95, 0.96, 1.40, 1.60, 1.80, 2.00];
    assert_eq!(quartile_verdict(&mut ratios), "within_noise");
}

#[test]
fn clean_faster_and_slower_still_land() {
    let mut fast = vec![0.80, 0.82, 0.84, 0.85, 0.86, 0.87, 0.88, 0.89, 0.90, 0.91, 0.92, 0.95];
    assert_eq!(quartile_verdict(&mut fast), "faster");
    let mut slow = vec![1.05, 1.08, 1.10, 1.12, 1.15, 1.18, 1.20, 1.25, 1.30, 1.40, 1.50, 1.60];
    assert_eq!(quartile_verdict(&mut slow), "slower");
}
"#
            .into(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (a measurement-verdict law — the fixture-falsification proof path; the dial9/Batch-136 annotation class). THE SOURCE LAW VERBATIM (Coldwave-Engine/coldwave @ pin `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`, Coldwave License — transcription-only): `frost_remote/src/ab.rs` — 'each side is played rounds times, alternately (A B, B A, ...) so that heat and load fall on both alike, and each step keeps its fastest round; the answer is the median of the per-step ratios with the quartiles around it. A change is faster or slower only when both quartiles say so.' The verdict: faster iff Q3 < 1.0, slower iff Q1 > 1.0, else within_noise (`ab.rs:204-208`, verified at the pin). THE PREMISE ROWS VERIFIED TOO: same recorded steps both sides; 'every step is deterministic, so both sides play exactly the same game as long as their checksums agree' (the R2 checksum rule is this lane's premise twin); the ABBA alternation + per-step fastest-round are the schedule half — CITED, never re-owned. THE POINT ESTIMATE (median of per-pair ratios) IS THE HOUSE DOCTRINE (the interleaved-arms/median law, the tests/common/ab_timing shape; entries_53 is the bbtree batch, not its home) — cite, never re-own; THIS rule's axis is the ACCEPTANCE GATE. KINSHIPS (adjudicated at claim HEAD across the measurement-honesty family, 3+ vocabularies: quartile / quartiles / IQR / sign agreement / paired verdict): `wall-clock-ungated-shared-ci-noise-floor` (`entries_79`) — compose: the floor/sandwich law owns the SCHEDULE and the noise-floor context role, its forge face's three-way gate owns the significance instruments (Mann-Whitney U + separated IQRs as a U-test INPUT); THIS adds the DIRECT quartile-sign-agreement acceptance criterion — the distribution-aware generalization of that face's small-n extremes fallback; a quartile straddle of 1.0 demotes even when the median clears. `score-is-lower-median-pair-never-mean` (`entries_96`) — compose: a league cell quartile-gates the verdict per pair AND lower-medians across pairs; the lower-median pair remains the certified artifact figure. `benchmark-spread-above-threshold-reports-unstable` (`entries_70`) — adjacent-distinct: UNSTABLE prices DISPERSION; THIS prices DIRECTIONAL INCONSISTENCY (the median can be stable while Q1/Q3 straddle 1.0). `sequential_ab_timing_audit`'s BUCKETS law (the katgpt-rs audit) composes — the interleaved schedule this verdict assumes is its instrument. DEDUP: `quartile|quartiles|iqr` over the corpus = the Tukey-IQR outlier-trim citation (`entries_48`), the forge face's IQR-as-significance-input (`entries_79`), and a Q3 budget derivation (gpu_170) — no sign-agreement verdict owner. REGIME: any paired A/B measurement answered with a verdict — perf cells, bench gates, engine-held-verdict propose/try lanes, ab-timing harnesses. ANTI-REGIMES: single-arm measurements (nothing to pair); acceptance bars pinned as absolute budgets (a bar is a different gate — this is the SIGN-AGREEMENT gate over a ratio distribution); verdicts from a significance test alone (compose — the gate and the test price different inconsistencies). Fixture: `fixtures/b558_fixtures.rs` f558_r5_quartiles (straddle refused, clean pass/fail land, 32 seeded draws' verdicts consistent with their own quartiles). Plan 572 / Research 578. Batch 558.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
