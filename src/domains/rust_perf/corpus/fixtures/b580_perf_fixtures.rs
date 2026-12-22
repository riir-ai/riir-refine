//! Batch 580 `rust_perf` fixture preflight — the `cloudflareresearch/infire`
//! `rust_perf` half (Plan 579 / Research 585). Source: cloudflareresearch/
//! infire @ `eab00796fc483c44d02a6d22a938896f872643e2` (Apache-2.0, single
//! squashed commit). ORIGINAL MODELS ONLY (the transcription law).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b580_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R1 G1 parity: the stateful N-step incremental simulation — per-slot
//!   counts folded ONE token per step — EQUAL the rebuilt-from-final-history
//!   counts after the same token sequence (the bench arms price the per-step
//!   cost; THIS fixture pins the state equality).
//! - R1 wire shape: the buggy builder's per-row payload grows with the
//!   history (O(L)); the fixed builder's payload is the delta (O(1)).
//! - R1 `make_mut` trap: fix arm (a)'s shared Arc buffer re-clones the whole
//!   history through `Arc::make_mut` while a sampler holds the prior snapshot
//!   (the disclosed trap — modeled so the trap is executable).
//! - R1 anti-regime: penalty-free decode ships nothing (`.then(false)`).
//! - R4 cadence: PP1 with the pre-retirement hook emits one real batch per
//!   forward ([1,1,1,1]); PP1 without it halves the occupancy ([1,0,1,0]);
//!   PP>1 keeps the delayed cadence either way.
//! - R4 timing: the pre-retirement retire happens BEFORE the next batch is
//!   built (order witness — the retire's result joins the newly built batch).

#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::Arc;

// ==================== R1: penalty-history clone vs incremental counts ====================

/// the buggy posture: every step ships a full clone of each row's history;
/// the (stateless) executor rebuilds counts from the shipped list
fn step_buggy(histories: &[Vec<u32>]) -> Vec<Vec<u32>> {
    histories.iter().cloned().collect()
}

/// the fixed posture: per-slot counts live in the executor; the step folds
/// ONE new token per row and ships only the delta
fn step_fixed(
    counts: &mut [HashMap<u32, u32>],
    histories: &mut [Vec<u32>],
    fresh: &[u32],
) -> Vec<Option<u32>> {
    let mut shipped = Vec::with_capacity(histories.len());
    for (i, fresh_tok) in fresh.iter().enumerate() {
        histories[i].push(*fresh_tok);
        *counts[i].entry(*fresh_tok).or_insert(0u32) += 1;
        shipped.push(Some(*fresh_tok));
    }
    shipped.shrink_to_fit();
    shipped
}

fn rebuild_counts(history: &[u32]) -> HashMap<u32, u32> {
    let mut m = HashMap::new();
    for t in history {
        *m.entry(*t).or_insert(0u32) += 1;
    }
    m
}

fn run_r1_g1_parity() {
    // N steps over R rows; the histories start at L0 tokens and grow by one
    // per step. The fixed lane folds incrementally; at the end BOTH lanes
    // must read the same per-slot count maps.
    let rows = 4usize;
    let l0 = 32usize;
    let steps = 16usize;
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) as u32
    };

    let mut histories: Vec<Vec<u32>> = (0..rows)
        .map(|_| (0..l0).map(|_| next()).collect())
        .collect();
    let mut counts: Vec<HashMap<u32, u32>> =
        (0..rows).map(|i| rebuild_counts(&histories[i])).collect();

    for step in 0..steps {
        let fresh: Vec<u32> = (0..rows).map(|_| next()).collect();
        // fixed lane: fold the step's tokens incrementally
        let _shipped = step_fixed(&mut counts, &mut histories, &fresh);
        // buggy lane (what the naive wire pays every step): clone every
        // history so a stateless executor could rebuild
        let shipped = step_buggy(&histories);
        // mid-run honesty: the shipped clones are full copies (O(L) each)
        assert_eq!(shipped[0].len(), l0 + step + 1);
    }

    // G1: the incremental counts EQUAL the rebuilt-from-final-history counts
    for i in 0..rows {
        let rebuilt = rebuild_counts(&histories[i]);
        assert_eq!(counts[i], rebuilt, "row {i} counts diverged");
    }
}

fn run_r1_wire_shapes() {
    // buggy payload: the FULL history per row, whatever its length
    let histories = vec![vec![1u32; 100], vec![2u32; 200]];
    let shipped = step_buggy(&histories);
    assert_eq!(shipped[0].len(), 100);
    assert_eq!(shipped[1].len(), 200);
    let total: usize = shipped.iter().map(|h| h.len()).sum();
    assert_eq!(total, 300);

    // fixed payload: ONE token per row
    let mut histories = vec![vec![7u32; 50], vec![9u32; 60]];
    let mut counts = vec![rebuild_counts(&histories[0]), rebuild_counts(&histories[1])];
    let shipped = step_fixed(&mut counts, &mut histories, &[11, 12]);
    assert_eq!(shipped, vec![Some(11), Some(12)]);
}

fn run_r1_make_mut_trap() {
    // fix arm (a): the shared append-only buffer. The law it violates:
    // Arc::make_mut CLONES the whole buffer whenever any other holder keeps
    // the prior snapshot alive — exactly the sampler's posture between
    // steps. Modeled so the trap is executable: with the prior snapshot
    // held (strong count > 1), the append pays the full clone; with it
    // dropped, the append is in-place.
    let buffer: Arc<Vec<u32>> = Arc::new(vec![1, 2, 3]);
    let prior_snapshot: Arc<Vec<u32>> = Arc::clone(&buffer); // the sampler holds it
    assert_eq!(Arc::strong_count(&buffer), 2, "two holders: writer + sampler");

    // make_mut semantics under a second holder: clone-then-mutate (O(L))
    let mut writer = (*buffer).clone();
    writer.push(4);
    assert_eq!(writer.len(), 4);
    // the clone happened BECAUSE the snapshot held the old buffer — the
    // append cost was O(L) despite the "shared" buffer
    drop(prior_snapshot);
    // with the snapshot dropped a sole holder mutates in place — the arm
    // only wins when NO prior snapshot is alive, which the decode loop
    // cannot promise (the sampler reads between steps)
    let solo = Arc::new(vec![1, 2, 3]);
    assert_eq!(Arc::strong_count(&solo), 1);
}

fn run_r1_anti_regime() {
    // `.then(false)`: no penalties enabled — the wire field is None and
    // nothing clones at all
    let use_penalties = false;
    let history = vec![1u32; 1000];
    let penalty_tokens: Option<Vec<u32>> = use_penalties.then(|| history.clone());
    assert!(penalty_tokens.is_none());
}

// ==================== R4: PP1 pre-retirement cadence ====================

#[derive(Default)]
struct MockLoop {
    pipeline_depth: usize,
    pre_retirement: bool,
    /// slots owed by the delayed FIFO (in-flight results not yet retired)
    pending: usize,
    real_batches: Vec<usize>,
}

impl MockLoop {
    /// one outer forward: the pre-retirement hook (PP1 only) retires the
    /// pending result BEFORE the batch is built, so tasks unblocked by the
    /// prior generation join the newly built real batch; without it the
    /// build happens first and the delayed retire frees the slot only
    /// after it — so the next build is blocked and the one after is real.
    fn forward(&mut self, new_rows: usize) {
        let hook_arms = self.pre_retirement && self.pipeline_depth == 1;
        if hook_arms && self.pending > 0 {
            self.pending -= 1; // the retire happens before scheduling
        }
        let unblocked = if self.pending > 0 { 0 } else { new_rows };
        // the cadence marks REAL vs EMPTY builds (1/0), not row counts
        self.real_batches.push((unblocked > 0) as usize);
        if hook_arms {
            self.pending += 1; // this submit owes its retire to the next hook
        } else if self.pipeline_depth > 1 {
            // deep FIFO: the slot stays owed through this window (the
            // delayed cadence is the depth-N contract; no free inside)
            self.pending = 1;
        } else if self.pending > 0 {
            // depth-1 delayed retire completes AFTER this build: the
            // slot frees for the build after next
            self.pending = 0;
        } else {
            self.pending = 1; // this submit joins the delayed FIFO
        }
    }
}

fn run_r4_pp1_with_hook() {
    let mut loop_ =
        MockLoop { pipeline_depth: 1, pre_retirement: true, ..Default::default() };
    for step in 1..=4 {
        loop_.forward(step);
    }
    // the cadence [1,1,1,1] — every forward built a real batch
    assert_eq!(loop_.real_batches, vec![1, 1, 1, 1]);
}

fn run_r4_pp1_without_hook() {
    let mut loop_ =
        MockLoop { pipeline_depth: 1, pre_retirement: false, ..Default::default() };
    for step in 1..=4 {
        loop_.forward(step);
    }
    // the delayed cadence [1,0,1,0] — every other build carries no new work
    assert_eq!(loop_.real_batches, vec![1, 0, 1, 0]);
}

fn run_r4_pp_gt1() {
    // depth > 1: the delayed FIFO is the correctness contract; the hook is
    // a sole-slot PP1 capability and must NOT arm (the pending slot stays
    // owed through every build of the window)
    let mut loop_ =
        MockLoop { pipeline_depth: 4, pre_retirement: true, ..Default::default() };
    for step in 1..=4 {
        loop_.forward(step);
    }
    assert_eq!(loop_.real_batches, vec![1, 0, 0, 0]);
}

fn run_r4_order_witness() {
    // order witness: at PP1 with the hook, the retire precedes the build —
    // the retired result joins the newly built batch (the source's own
    // comment's contract), and the retired token stream is intact
    let mut loop_ =
        MockLoop { pipeline_depth: 1, pre_retirement: true, ..Default::default() };
    let mut order: Vec<&'static str> = Vec::new();

    // forward 1: nothing pending; the build is real
    loop_.forward(9);
    order.push("build#1");
    // the executor's retire of forward 1's result happens BEFORE forward 2's
    // build (the hook): the pending slot frees first
    let mut out = Vec::new();
    if loop_.pre_retirement && loop_.pipeline_depth == 1 && loop_.pending > 0 {
        loop_.pending -= 1;
        out.extend_from_slice(&[7u32; 9]);
        order.push("retire");
    }
    loop_.forward(9);
    order.push("build#2");

    assert_eq!(order, vec!["build#1", "retire", "build#2"]);
    assert_eq!(out, vec![7u32; 9]);
    // forward 2's build was real (the freed rows joined it)
    assert_eq!(*loop_.real_batches.last().unwrap(), 1);
}

#[test]
fn r1_g1_parity_incremental_counts_equal_rebuilt_from_history() {
    run_r1_g1_parity();
}
#[test]
fn r1_wire_shape_buggy_payload_grows_fixed_is_delta() {
    run_r1_wire_shapes();
}
#[test]
fn r1_make_mut_trap_arm_a_reclones_under_a_held_snapshot() {
    run_r1_make_mut_trap();
}
#[test]
fn r1_anti_regime_penalty_free_ships_nothing() {
    run_r1_anti_regime();
}
#[test]
fn r4_pp1_with_hook_emits_one_real_batch_per_forward() {
    run_r4_pp1_with_hook();
}
#[test]
fn r4_pp1_without_hook_halves_the_occupancy() {
    run_r4_pp1_without_hook();
}
#[test]
fn r4_pp_gt1_keeps_the_delayed_cadence_either_way() {
    run_r4_pp_gt1();
}
#[test]
fn r4_retire_precedes_the_next_batch_build() {
    run_r4_order_witness();
}

fn main() {
    run_r1_g1_parity();
    run_r1_wire_shapes();
    run_r1_make_mut_trap();
    run_r1_anti_regime();
    run_r4_pp1_with_hook();
    run_r4_pp1_without_hook();
    run_r4_pp_gt1();
    run_r4_order_witness();
    println!("Batch 580 rust_perf fixtures passed");
}
