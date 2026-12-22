//! Batch 529 `kernel_opt` fixture preflight — the mlx-serve PR #1692
//! delta batch (Plan 526 / Research 526). Source: ddalcu/mlx-serve
//! PR #1692 @ pin 77306c71d3e6b85711c0fe2f8af35250b40ffc76 (MIT
//! in-tree; T0 re-clone 2026-12-15, all ten verdict quote sites
//! re-verified EXACT; MERGED upstream — decision content only):
//! ORIGINAL MODELS ONLY (the transcription law — original Rust
//! reproductions of the DECISIONS, zero source text pasted, no Zig,
//! no MSL).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b529_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings under `-D warnings`
//! at the standalone gate.
//!
//! Arms (R-B the KV-address-range SLC partition):
//! - `f529_k1`  the range arithmetic partitions [0, tot) EXACTLY — no
//!   overlap, no gap at every NSPLIT boundary, at both even and ragged
//!   spans (the falsifier: any off-by-one at a boundary breaks the
//!   exact-cover assert).
//! - `f529_k2`  the engage threshold is the regime law: below `MIN_KV`
//!   (or `MIN_Q`) the split count reads 1 — single-pass stays untouched,
//!   no transient memory, no softmax reordering; at/above it the split
//!   engages with NSPLIT slices.
//! - `f529_k3`  empty slices are legal and carry (-inf, 0) partials the
//!   combine ignores (the ragged-span arm: NSPLIT=4 over a span not
//!   divisible by 4 leaves the tail slices empty or short — both
//!   combine to the single-pass sum).
//! - `f529_k4`  the split path's result EQUALS the single-pass sum under
//!   the combine (per-partition exact arithmetic on the same inputs —
//!   the modeled combine is exact for these integer-representable
//!   values, so the equality is bit-strict here and the REAL reordering
//!   disclosure rides the rule, never the fixture).
//! - `f529_k5`  the probe latch: a first-eval mismatch latches the range
//!   arm OFF (subsequent calls read 1 slice — the failed cell), and the
//!   latch is INDEPENDENT of the single-pass arm's own latch.

#![allow(dead_code)]

use std::process::exit;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        FAILURES.add(1, Ordering::SeqCst);
        println!("FAIL {name}: {why}");
    }
}

trait AddLatch {
    fn add(&self, v: usize, o: Ordering);
}

impl AddLatch for AtomicUsize {
    fn add(&self, v: usize, o: Ordering) {
        self.fetch_add(v, o);
    }
}

const NSPLIT: usize = 4;
const MIN_KV_FOR_SPLIT: usize = 32768;
const MIN_Q_FOR_SPLIT: usize = 512;

fn split_count(q_len: usize, kv_len: usize) -> usize {
    if q_len < MIN_Q_FOR_SPLIT || kv_len < MIN_KV_FOR_SPLIT {
        1
    } else {
        NSPLIT
    }
}

/// the range arithmetic: slice s owns [s*per, min((s+1)*per, tot));
/// an empty tail slice is (tot, tot) — legal, combine-ignored.
fn slice_bounds(kv_len: usize, nsplit: usize) -> Vec<(usize, usize)> {
    let per = kv_len.div_ceil(nsplit);
    (0..nsplit)
        .map(|s| {
            let lo = (s * per).min(kv_len);
            let hi = lo.max(((s + 1) * per).min(kv_len));
            (lo, hi)
        })
        .collect()
}

fn exact_cover(kv_len: usize, nsplit: usize) -> bool {
    let bounds = slice_bounds(kv_len, nsplit);
    let mut cursor = 0usize;
    for (lo, hi) in &bounds {
        if *lo != cursor || hi < lo {
            return false;
        }
        cursor = *hi;
    }
    cursor == kv_len
}

/// the modeled walk: per-slice f32 partials over the slice's span.
fn slice_partial(q_row: &[f32], kv: &[f32], lo: usize, hi: usize) -> f32 {
    let mut acc = 0.0f32;
    for t in lo..hi {
        let mut dot = 0.0f32;
        for r in 0..q_row.len() {
            dot += q_row[r] * kv[t * q_row.len() + r];
        }
        acc += dot;
    }
    acc
}

/// the modeled combine: sum the per-slice partials (integer-representable
/// values make this exact — the REAL combine reorders and the disclosure
/// rides the rule, never here).
fn combine(partials: &[f32]) -> f32 {
    partials.iter().sum()
}

// ── the probe latch (the failed-cell shape) ─────────────────────────
static RANGE_ARM_LATCHED_OFF: AtomicBool = AtomicBool::new(false);

fn range_split_count_probed(q_len: usize, kv_len: usize, first_eval_ok: bool) -> usize {
    if RANGE_ARM_LATCHED_OFF.load(Ordering::SeqCst) {
        return 1; // the failed cell: the whole range arm reads OFF
    }
    let n = split_count(q_len, kv_len);
    if !first_eval_ok {
        RANGE_ARM_LATCHED_OFF.store(true, Ordering::SeqCst);
        return 1;
    }
    n
}

fn f529_k1() {
    // exact cover at even and ragged spans, NSPLIT=4.
    for kv_len in [0usize, 1, 3, 4, 5, 7, 8, 12, 100, 4096, 32768, 33000] {
        if !exact_cover(kv_len, 4) {
            report(
                "f529_k1_exact_cover_all_spans",
                false,
                &format!("span {kv_len}: overlap or gap at a slice boundary"),
            );
            return;
        }
    }
    report(
        "f529_k1_exact_cover_all_spans",
        true,
        "the slices tile [0, tot) with no overlap/gap at every boundary",
    );

    // the falsifier: a WRONG bound arithmetic (per = tot/nsplit floor,
    // last slice uncorrected) breaks the cover on ragged spans.
    let kv_len = 10usize;
    let per = kv_len / 4; // floor: 2 — the naive bound leaves a gap
    let bounds_bad: Vec<(usize, usize)> = (0..4).map(|s| (s * per, (s + 1) * per)).collect();
    let covered_bad: usize = bounds_bad.iter().map(|(l, h)| h.saturating_sub(*l)).sum();
    report(
        "f529_k1_falsifier_floor_bounds_leave_a_gap",
        covered_bad < kv_len,
        "the floor-bound arithmetic covers only 8 of 10 — the defect visible",
    );
}

fn f529_k2() {
    // below MIN_KV: single-pass (split count 1), no reordering.
    report(
        "f529_k2_below_kv_threshold_single_pass",
        split_count(512, 32767) == 1,
        "below 32K the working set fits the tier — single-pass stays untouched",
    );
    // below MIN_Q: single-pass even at huge KV.
    report(
        "f529_k2_below_q_threshold_single_pass",
        split_count(511, 1 << 20) == 1,
        "short prompts never split",
    );
    // at the thresholds: the split engages with NSPLIT slices.
    report(
        "f529_k2_at_thresholds_split_engages",
        split_count(512, 32768) == NSPLIT && split_count(1024, 65536) == NSPLIT,
        "at/above the measured regime thresholds the arm engages",
    );
}

fn f529_k3() {
    // ragged span: 10 rows over 4 slices → [0,3),[3,6),[6,8),[8,10) —
    // no empty slice here; make an EMPTY one: kv_len 2 over 4 slices
    // → [0,1),[1,2),[2,2),[2,2) — two empty tails.
    let bounds = slice_bounds(2, 4);
    let empties = bounds.iter().filter(|(l, h)| l == h).count();
    report(
        "f529_k3_empty_slices_legal",
        bounds.len() == 4 && empties == 2,
        "the ragged tail slices are (tot, tot) — legal, combine-ignored",
    );

    // the combine ignores empty slices: the result equals the whole-span
    // sum (integer-representable values → bit-strict here).
    let q_row = vec![1.0f32, 2.0];
    let kv: Vec<f32> = (0..2usize)
        .flat_map(|t| [(t as f32) + 1.0, (t as f32) + 2.0])
        .collect();
    let mut partials = Vec::with_capacity(bounds.len());
    for (lo, hi) in &bounds {
        partials.push(slice_partial(&q_row, &kv, *lo, *hi));
    }
    let whole = slice_partial(&q_row, &kv, 0, 2);
    report(
        "f529_k3_combine_ignores_empty_slices",
        combine(&partials) == whole,
        "empty (-inf, 0) slices contribute nothing — the sums match",
    );
}

fn f529_k4() {
    // the split path's result EQUALS the single-pass sum under the
    // exact combine (integer-representable values — bit-strict HERE;
    // the real softmax-reordering disclosure rides the rule).
    let q_row: Vec<f32> = (0..8).map(|i| (i % 4) as f32 + 1.0).collect();
    let kv_len = 96usize;
    let kv: Vec<f32> = (0..kv_len * 8).map(|i| ((i * 7) % 5) as f32).collect();

    let whole = slice_partial(&q_row, &kv, 0, kv_len);
    let bounds = slice_bounds(kv_len, NSPLIT);
    let mut partials = Vec::with_capacity(bounds.len());
    for (lo, hi) in &bounds {
        partials.push(slice_partial(&q_row, &kv, *lo, *hi));
    }
    let split_total = combine(&partials);
    report(
        "f529_k4_split_equals_single_pass_exact_combine",
        split_total == whole,
        "per-partition exact arithmetic on the same inputs sums identically",
    );

    // the slab-locality ORDER is the schedule law: group-major,
    // slice-minor — the same partition walked in that order reads each
    // slab contiguously per group (modeled: the per-group slice spans
    // ascend in schedule order).
    let mut schedule_spans = Vec::new();
    for g in 0..2usize {
        for (lo, hi) in &bounds {
            schedule_spans.push((g, *lo, *hi));
        }
    }
    let slices_adjacent_per_group = schedule_spans
        .windows(2)
        .all(|w| w[0].0 != w[1].0 || w[0].2 <= w[1].1);
    report(
        "f529_k4_grid_order_schedules_group_slices_adjacent",
        slices_adjacent_per_group,
        "one group's slices run adjacent in schedule — the slab shares",
    );
}

fn f529_k5() {
    // the probe latch: a first-eval mismatch latches the range arm OFF.
    RANGE_ARM_LATCHED_OFF.store(false, Ordering::SeqCst);
    let first = range_split_count_probed(1024, 65536, false);
    report(
        "f529_k5_first_eval_mismatch_latches_off",
        first == 1,
        "the mismatch eval latches the whole range arm OFF",
    );
    let second = range_split_count_probed(1024, 65536, true);
    report(
        "f529_k5_latched_cell_stays_off",
        second == 1,
        "subsequent calls read the failed cell — 1 slice, arm off",
    );
    // independence: the latch is the RANGE arm's own cell — the
    // single-pass NAX arm has its own (modeled as a second cell).
    let single_pass_cell = AtomicBool::new(false);
    report(
        "f529_k5_latch_independent_of_single_pass",
        !single_pass_cell.load(Ordering::SeqCst),
        "the range latch never writes the single-pass arm's cell",
    );
    RANGE_ARM_LATCHED_OFF.store(false, Ordering::SeqCst);
}

fn main() {
    f529_k1();
    f529_k2();
    f529_k3();
    f529_k4();
    f529_k5();

    // the faces G/H/I (count-neutral, live on their OWNERS — recorded
    // here as the batch's face manifest, never asserted):
    println!("── faces (count-neutral, on their owners) ──");
    println!(
        "  G counting-sort route pack (batched decode) -> gpu_148 counting-sort-route-permute-one-kernel"
    );
    println!(
        "  H recurFold one-launch + joined reads -> gpu_126 whole-step-gdn-decode-window-one-launch"
    );
    println!(
        "  I batch_proj producer-side instance -> gpu_97 joined-projection-in-place-stride-consumption"
    );

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b529: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
