//! Batch 622 `rust_perf` fixture preflight — the HKV (HorizonKV)
//! transcription (Plan 614 / Research 618; the distill verdict's gate
//! session `4e4b6c28-2707-4551-9a12-c54a92f55550` r2 AGREE + r3 close).
//! SOURCE: github.com/ashhart/HKV @ pin
//! `29b30469a6405ccbc18466fe9efe968bd89a033c` (MIT; T0 re-verified
//! 2026-12-26 — remote tip == local HEAD == the pin; the kept `.raw/HKV`
//! clone re-read at T2 authoring). ORIGINAL MODELS ONLY — the arms DRIVE
//! THE SHIPPED EXEMPLAR SHAPE (`entries_228`'s fixed_code), named
//! per-arm tests. The T1 gate fixture
//! (`.plans/614_hkv_mining_batch/r2_gate_fixture.rs`) is the
//! failing-then-passing precedent this file re-shapes onto the shipped
//! exemplar. The r1 authoring defect the gate caught: the cut's
//! not-live arm consults the destination tier's POST-eviction ownership
//! set (`live_l2`, built at the call site as the engine builds it) —
//! NOT the cache's pre-eviction set; the first draft conflated the two
//! and refused every candidate.
//!
//! Arms:
//! - a1_raw_join_changes_the_softmax: the buggy raw join (no cut) makes
//!   the duplicated/stale keys shift every weight — blended outputs
//!   diverge from the single-owner ground truth.
//! - a2_cut_restores_ground_truth_bit_exactly: the cut keeps exactly the
//!   legitimate spill; the weight vectors and the blended outputs equal
//!   the ground truth EXACTLY (bit-for-bit).
//! - a3_the_three_cut_arms_individually: eligibility (below-cutoff),
//!   not-live (stale copy), seen-set (within-batch duplicate) + the
//!   first-write-wins payload tie rule.
//! - a4_ownership_transfer_set_invariant: kept rows join the spill tier
//!   (their positions were already evicted from the destination tier);
//!   refused rows' owners keep their rows; the union owns every
//!   position once.
//! - a5_mutations_reopen_the_divergence: deleting ANY cut predicate
//!   (seen-set / not-live / eligibility) demonstrably reopens the
//!   divergence — each arm is a standing mutation check.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b622_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.

#![allow(dead_code)]

use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    pos: i64,
    score: f32,
    value: f32,
}

struct TieredCache {
    /// positions at or above this cutoff are spill-eligible
    sink_cutoff: i64,
    /// rows the spill tier owns, in spill order
    spill: Vec<Row>,
}

impl TieredCache {
    /// the membership cut: eligibility ∧ not-live ∧ first-write-wins
    fn spill_filter(&self, live_l2: &HashSet<i64>, evicted: &[Row]) -> Vec<Row> {
        let mut seen: HashSet<i64> = HashSet::new();
        evicted
            .iter()
            .filter(|r| {
                r.pos >= self.sink_cutoff && !live_l2.contains(&r.pos) && seen.insert(r.pos)
            })
            .copied()
            .collect()
    }

    /// kept rows join the spill tier; refused rows' owners keep theirs
    fn spill(&mut self, live_l2: &HashSet<i64>, evicted: &[Row]) {
        let kept = self.spill_filter(live_l2, evicted);
        self.spill.extend(kept);
    }

    /// softmax weights over live rows + spill rows: the joined set must
    /// carry every position EXACTLY ONCE
    fn attend(&self, live_rows: &[Row]) -> Vec<f32> {
        let mut rows: Vec<Row> = live_rows.to_vec();
        rows.extend_from_slice(&self.spill);
        let max = rows
            .iter()
            .map(|r| r.score)
            .fold(f32::NEG_INFINITY, f32::max);
        let mut weights = Vec::with_capacity(rows.len());
        let mut sum = 0.0f32;
        for r in &rows {
            let w = (r.score - max).exp();
            sum += w;
            weights.push(w);
        }
        for w in weights.iter_mut() {
            *w /= sum;
        }
        weights
    }
}

const SINK: i64 = 2; // positions >= SINK are spill-eligible

/// deterministic row construction (sequential folds everywhere — the
/// determinism law: pinned order, no platform-lane reduction)
fn row(pos: i64) -> Row {
    Row {
        pos,
        score: 0.5 + (pos as f32) * 0.125 - if pos % 2 == 0 { 0.25 } else { 0.0 },
        value: 1.0 + (pos as f32) * 0.0625,
    }
}

/// the stale snapshot shape: a batch copy whose score has drifted from
/// the live row's (an eviction-list row the destination tier no longer
/// backs is stale by construction)
fn stale(pos: i64) -> Row {
    let mut r = row(pos);
    r.score += 2.0;
    r
}

/// the single-owner ground truth: positions 0..=5, each owned once.
/// Positions 0 and 1 (< SINK) are the PINNED sink tier's rows; 2..=5
/// the destination tier's.
fn truth_rows() -> Vec<Row> {
    (0..=5).map(row).collect()
}

fn truth_cache() -> TieredCache {
    TieredCache {
        sink_cutoff: SINK,
        spill: Vec::new(),
    }
}

/// the destination tier's POST-eviction ownership set for the scenario
/// of record: pos 5 was genuinely evicted away (no owner remains — the
/// legitimate spill), pos 4 is STILL held by the tier's other store
/// (the not-live arm's witness). Positions 0 and 1 are below the cutoff
/// and never enter the set (the pinned tier holds them).
fn post_eviction_live() -> HashSet<i64> {
    HashSet::from([2, 3, 4])
}

/// the blended output from weights + values (sequential, pinned order:
/// rows in attend's join order — live rows first, then spill rows)
fn blend(weights: &[f32], rows: &[Row]) -> Vec<f32> {
    let mut out = vec![0.0f32; 8];
    for (r, p) in rows.iter().zip(weights.iter()) {
        for o in out.iter_mut() {
            *o += p * r.value; // sequential ascending fold — pinned
        }
    }
    out
}

fn join(a: &[Row], b: &[Row]) -> Vec<Row> {
    let mut v = a.to_vec();
    v.extend_from_slice(b);
    v
}

fn max_abs_diff(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

/// the eviction scenario of record (T1's batch): pos 1 below the sink
/// cutoff (pinned tier — the eligibility arm drops it), pos 4 STILL live
/// in the destination tier (the not-live arm drops its stale copies),
/// pos 5 a legitimate spill (KEPT), pos 4 AGAIN (the seen-set arm drops
/// the within-batch duplicate)
fn eviction_batch() -> Vec<Row> {
    vec![stale(1), stale(4), row(5), stale(4)]
}

/// a cut with the seen-set arm deleted (the within-batch duplicate
/// survives) — mutation shape, never shipped
fn filter_without_seen(cache: &TieredCache, live_l2: &HashSet<i64>, evicted: &[Row]) -> Vec<Row> {
    evicted
        .iter()
        .filter(|r| r.pos >= cache.sink_cutoff && !live_l2.contains(&r.pos))
        .copied()
        .collect()
}

/// a cut with the not-live arm deleted — mutation shape, never shipped
fn filter_without_live(cache: &TieredCache, evicted: &[Row]) -> Vec<Row> {
    let mut seen: HashSet<i64> = HashSet::new();
    evicted
        .iter()
        .filter(|r| r.pos >= cache.sink_cutoff && seen.insert(r.pos))
        .copied()
        .collect()
}

/// a cut with the eligibility arm deleted — mutation shape, never shipped
fn filter_without_cutoff(
    _cache: &TieredCache,
    live_l2: &HashSet<i64>,
    evicted: &[Row],
) -> Vec<Row> {
    let mut seen: HashSet<i64> = HashSet::new();
    evicted
        .iter()
        .filter(|r| !live_l2.contains(&r.pos) && seen.insert(r.pos))
        .copied()
        .collect()
}

/// run a mutated cut through the full spill + blend path; the divergence
/// vs the single-owner ground truth is the observable
fn mutated_divergence(kept: Vec<Row>) -> f32 {
    let truth_rows = truth_rows();
    let truth_w = truth_cache().attend(&truth_rows);
    let truth_out = blend(&truth_w, &truth_rows);

    let live_rows: Vec<Row> = truth_rows.iter().filter(|r| r.pos != 5).copied().collect();
    let joined = join(&live_rows, &kept);
    let cache = TieredCache {
        sink_cutoff: SINK,
        spill: kept,
    };
    let w = cache.attend(&live_rows);
    max_abs_diff(&blend(&w, &joined), &truth_out)
}

/// ── a1 — FAILING: the raw join (no cut) changes the softmax ─────────
#[test]
fn a1_raw_join_changes_the_softmax() {
    let truth_rows = truth_rows();
    let truth_w = truth_cache().attend(&truth_rows);
    let truth_out = blend(&truth_w, &truth_rows);

    // the buggy arm: the evicted batch joins raw, nothing was cut
    let mut buggy = truth_cache();
    buggy.spill.extend_from_slice(&eviction_batch());
    let buggy_w = buggy.attend(&truth_rows);
    let buggy_out = blend(&buggy_w, &join(&truth_rows, &buggy.spill));

    let div = max_abs_diff(&buggy_out, &truth_out);
    assert!(
        div > 1e-4,
        "the raw join failed to demonstrate the duplicated-key softmax \
         change (divergence {div})"
    );
}

/// ── a2 — PASSING: the cut restores the single-owner ground truth
/// bit-exactly ────────────────────────────────────────────────────────
#[test]
fn a2_cut_restores_ground_truth_bit_exactly() {
    let truth_rows = truth_rows();
    let truth_w = truth_cache().attend(&truth_rows);
    let truth_out = blend(&truth_w, &truth_rows);

    let mut fixed = truth_cache();
    let live_l2 = post_eviction_live();
    fixed.spill(&live_l2, &eviction_batch());
    // membership: exactly the kept spill, nothing else
    assert_eq!(fixed.spill, vec![row(5)], "the cut keeps exactly pos 5");
    // the attention set: the pinned rows + the still-live rows + the
    // spill copy of the evicted position — the ground truth exactly
    let live_rows: Vec<Row> = truth_rows.iter().filter(|r| r.pos != 5).copied().collect();
    let fixed_w = fixed.attend(&live_rows);
    let joined = join(&live_rows, &fixed.spill);
    let fixed_out = blend(&fixed_w, &joined);
    // the weight vectors are bit-identical (same order, same folds)
    assert_eq!(
        fixed_w, truth_w,
        "the cut restores the ground truth weights exactly"
    );
    // the blended outputs agree bit-exactly too
    assert_eq!(max_abs_diff(&fixed_out, &truth_out), 0.0);
}

/// ── a3 — the three cut arms, individually + the tie rule ────────────
#[test]
fn a3_the_three_cut_arms_individually() {
    let cache = truth_cache();
    let live_l2 = post_eviction_live();
    let kept = cache.spill_filter(&live_l2, &eviction_batch());
    assert_eq!(kept.len(), 1, "exactly the legitimate spill survives");
    assert_eq!(kept[0].pos, 5, "the kept spill is pos 5");

    // arm (a) alone: a below-cutoff position is refused even as the ONLY
    // candidate — the pinned tier never spills
    let kept = cache.spill_filter(&live_l2, &[stale(1)]);
    assert!(kept.is_empty(), "the eligibility arm drops pos 1 (< SINK)");

    // arm (b) alone: a still-live position's stale copy is refused
    let kept = cache.spill_filter(&live_l2, &[stale(4)]);
    assert!(
        kept.is_empty(),
        "the not-live arm drops the stale pos 4 copy"
    );

    // arm (c) alone: the within-batch duplicate is refused, first kept
    let kept = cache.spill_filter(&live_l2, &[row(5), stale(5)]);
    assert_eq!(kept.len(), 1, "the seen-set arm drops the second pos 5");
    // first-write-wins is the pinned tie rule: the FIRST payload survives
    assert_eq!(kept[0], row(5), "first-write-wins keeps the first payload");
}

/// ── a4 — ownership transfer; the attention set is invariant ─────────
#[test]
fn a4_ownership_transfer_set_invariant() {
    let mut cache = truth_cache();
    let live_l2 = post_eviction_live();
    cache.spill(&live_l2, &eviction_batch());

    // the kept row joined the spill tier exactly once
    assert_eq!(cache.spill, vec![row(5)], "the spill tier owns pos 5 once");
    // its position was already gone from the destination tier
    assert!(!live_l2.contains(&5), "pos 5 has no live owner left");

    // refused rows' owners keep their rows untouched
    assert!(
        live_l2.contains(&4),
        "pos 4 stayed live in the destination tier"
    );
    assert!(
        live_l2.contains(&2) && live_l2.contains(&3),
        "the untouched rows stayed"
    );
    // the pinned tier's position never entered the spill tier
    assert!(
        cache.spill.iter().all(|r| r.pos >= SINK),
        "a below-cutoff position never spills"
    );

    // the union carries every position exactly once
    let mut seen: HashSet<i64> = live_l2.clone();
    seen.insert(0); // the pinned rows sit outside live_l2 by construction
    seen.insert(1);
    for r in &cache.spill {
        assert!(seen.insert(r.pos), "pos {} duplicated across tiers", r.pos);
    }
    assert_eq!(seen.len(), 6, "every position owned exactly once");
}

/// ── a5 — the MUTATION arms: deleting any cut predicate reopens the
/// divergence ─────────────────────────────────────────────────────────
#[test]
fn a5_mutations_reopen_the_divergence() {
    let cache = truth_cache();
    let live_l2 = post_eviction_live();

    // mutation (c): no seen-set — the within-batch duplicate survives
    // with a second (stale) payload. The dedicated batch: pos 5 twice,
    // a position the other two arms would legitimately keep (not live,
    // above the cutoff) — only the seen-set refuses the second copy
    let div = mutated_divergence(filter_without_seen(&cache, &live_l2, &[row(5), stale(5)]));
    assert!(
        div > 1e-4,
        "the seen-set mutation did not reopen the divergence ({div})"
    );

    // mutation (b): no not-live arm — the stale pos 4 copies slip into
    // the spill tier beside the live owner's fresh row
    let div = mutated_divergence(filter_without_live(&cache, &[stale(4), row(5)]));
    assert!(
        div > 1e-4,
        "the not-live mutation did not reopen the divergence ({div})"
    );

    // mutation (a): no eligibility arm — the pinned tier's pos 1 is
    // displaced by its stale batch copy (pos 5 spills normally beside it)
    let div = mutated_divergence(filter_without_cutoff(&cache, &live_l2, &[stale(1), row(5)]));
    assert!(
        div > 1e-4,
        "the eligibility mutation did not reopen the divergence ({div})"
    );
}
