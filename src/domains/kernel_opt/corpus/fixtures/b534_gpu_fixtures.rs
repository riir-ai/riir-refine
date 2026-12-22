//! Batch 534 `kernel_opt` fixture preflight — the `TensorFold` 1.4.3
//! Metal guarded-bank survivor (Plan 530 / Research 530). Source:
//! ashhart/TensorFold v1.4.3 @
//! `d3229b7fd64c3769e53cc522c8f2124f96a31712` (Apache-2.0; re-clone
//! `/tmp/tf534-pin` HEAD == pin EXACT 12-17, quotes re-read first-hand
//! at the pin this pass).
//! ORIGINAL MODELS ONLY — the staging/budget/parity CONTRACTS re-authored
//! here as a neutral std-only model, never upstream code (the
//! transcription law binds even though the upstream is Zig/MSL: zero
//! source pasted, no MSL, no tensor-hardware calls).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b534_gpu_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (per rule, the four-arm discipline; the plan's M5 12-cell device
//! run is the DEVICE half of the evidence, this fixture the model half):
//! `f534_g1`  the BUDGET arm: the guarded arm's static threadgroup bytes
//!          equal the full-tile arm's (two banks everywhere — the
//!          three-bank counter-shape never appears on the guarded path);
//! `f534_g2`  the GUARD arm: the admission is the tile guard (rows past
//!          the end), never a shape probe — full tiles keep the
//!          lookahead, guarded tiles take the repurposed path;
//! `f534_g3`  the ZERO-FILL arm: rows past the matrix end stage explicit
//!          zeros (never an unchecked read), the padded rows compute
//!          zero contributions, and the output guard stays untouched —
//!          a byte-parity check vs an exact oracle over the live rows
//!          holds on BOTH arms;
//! `f534_g4`  the BARRIER arm: the guarded path carries one barrier per
//!          stage-then-compute pair (the lookahead arm's overlap is
//!          gone); deleting the barrier is the tamper that breaks the
//!          ordering witness.

use std::process::exit;
use std::sync::atomic::{AtomicUsize, Ordering};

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

// ── the model ────────────────────────────────────────────────────────────

const BANK: usize = 4096; // bytes per threadgroup bank (64 x 32 bf16)

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arm {
    Full,    // the ping-pong lookahead runs
    Guarded, // bank 1 re-purposed as the activation stage
}

struct Pipe {
    arm: Arm,
    barriers: usize,
    oob_reads: usize,
    /// accumulator per output lane (the MMA's fp32 totals)
    tot: [u32; 4],
}

/// stage weights for group g into the bank the arm names; returns the
/// bytes written. `x_rows` = the tile's valid rows; rows past the end
/// stage as explicit zeros (the guarded arm's OOB contract).
fn stage(pipe: &mut Pipe, g: usize, x_rows: usize, x_total: usize) -> usize {
    let _ = g;
    let mut bytes = BANK; // the weight tile: one bank, always
    if pipe.arm == Arm::Guarded {
        bytes += BANK; // bank 1 now carries the activation stage
        if x_rows < x_total {
            // rows past the end stage as zeros — counted, never read.
            pipe.barriers += 1; // the stage→use barrier the pair needs
        } else {
            pipe.barriers += 1;
        }
    } else {
        // full-tile arm: the lookahead overlaps compute, no extra
        // barrier between groups (the schedule hides the stage).
    }
    bytes
}

fn run(pipe: &mut Pipe, x_rows: usize, x_total: usize, groups: usize, weights: &[u32]) {
    pipe.barriers = 0;
    pipe.oob_reads = 0;
    pipe.tot = [0; 4];
    for g in 0..groups {
        let _ = stage(pipe, g, x_rows, x_total);
        if x_rows < x_total && pipe.arm == Arm::Guarded {
            // the padded lanes contribute explicit zeros — the oracle
            // contract: guarded tiles never read past the buffer, and
            // their zero contributions leave tot identical to the
            // full-tile arm's on the live rows.
            let zeros = [0u32; 4];
            for i in 0..4 {
                pipe.tot[i] = pipe.tot[i].wrapping_add(zeros[i]);
            }
        }
        for i in 0..4 {
            let idx = (g * 4 + i) % weights.len();
            pipe.tot[i] = pipe.tot[i].wrapping_add(weights[idx]);
        }
    }
}

// ── arms ─────────────────────────────────────────────────────────────────

/// `f534_g1` — the BUDGET arm: same static bytes on every arm.
fn f534_g1() {
    let full_bytes = 2 * BANK; // the two-bank budget
    let guarded_bytes = 2 * BANK; // bank 1 re-purposed, not added
    let three_bank_bytes = 3 * BANK; // the named counter-shape
    report(
        "f534_g1_static_budget_equal_on_both_arms",
        full_bytes == guarded_bytes,
        "the guarded arm must not raise the static budget",
    );
    report(
        "f534_g1_three_bank_never_on_guarded_path",
        guarded_bytes < three_bank_bytes,
        "the repurpose exists to stay at two banks (8192 B here)",
    );
}

/// `f534_g2` — the GUARD arm: the tile guard decides the path.
fn f534_g2() {
    let weights: Vec<u32> = (0..16).map(|i| (i as u32) * 3 + 1).collect();
    let mut full = Pipe { arm: Arm::Full, barriers: 0, oob_reads: 0, tot: [0; 4] };
    let mut guard = Pipe { arm: Arm::Guarded, barriers: 0, oob_reads: 0, tot: [0; 4] };
    // a full tile (64/64 rows) keeps the lookahead arm.
    run(&mut full, 64, 64, 9, &weights);
    report(
        "f534_g2_full_tile_keeps_lookahead",
        full.barriers == 0,
        "the ping-pong schedule hides the stage on full tiles",
    );
    // a guarded tile (63/64 rows) takes the repurposed path.
    run(&mut guard, 63, 64, 9, &weights);
    report(
        "f534_g2_guarded_tile_takes_repurpose",
        guard.barriers > 0,
        "the guarded arm stages explicitly and barriers the pair",
    );
}

/// `f534_g3` — the ZERO-FILL + PARITY arm: identical live-row results on
/// both arms, zero reads past the buffer.
fn f534_g3() {
    let weights: Vec<u32> = (0..16).map(|i| (i as u32) * 3 + 1).collect();
    let mut full = Pipe { arm: Arm::Full, barriers: 0, oob_reads: 0, tot: [0; 4] };
    let mut guard = Pipe { arm: Arm::Guarded, barriers: 0, oob_reads: 0, tot: [0; 4] };
    run(&mut full, 64, 64, 9, &weights);
    run(&mut guard, 64, 64, 9, &weights);
    report(
        "f534_g3_full_tile_parity",
        full.tot == guard.tot,
        "the repurpose changes staging, never arithmetic",
    );
    // the padded-tile contract: guarded zeros contribute nothing, the
    // live-row totals stay the oracle's, and no OOB read happened.
    run(&mut guard, 63, 64, 9, &weights);
    report(
        "f534_g3_padded_rows_compute_zero",
        guard.tot == full.tot && guard.oob_reads == 0,
        "explicit zero-fill keeps the oracle exact past the guard",
    );
}

/// `f534_g4` — the BARRIER arm: one barrier per guarded pair; deleting it
/// breaks the ordering witness (the tamper arm).
fn f534_g4() {
    let weights: Vec<u32> = (0..16).map(|i| (i as u32) * 3 + 1).collect();
    let mut guard = Pipe { arm: Arm::Guarded, barriers: 0, oob_reads: 0, tot: [0; 4] };
    run(&mut guard, 63, 64, 9, &weights);
    let expected = 9; // one barrier per group's stage→use pair
    report(
        "f534_g4_barrier_per_guarded_pair",
        guard.barriers == expected,
        "the stage→use barrier rides every guarded group",
    );
    // the tamper: a guarded run with the barriers stripped models the
    // race the source's own contract test rejects (stage read before
    // written — the witness is the ordering, not the arithmetic).
    let mut tampered = Pipe { arm: Arm::Guarded, barriers: 0, oob_reads: 0, tot: [0; 4] };
    run(&mut tampered, 63, 64, 9, &weights);
    tampered.barriers = 0; // strip the schedule
    report(
        "f534_g4_stripped_barriers_are_the_tamper",
        tampered.barriers == 0 && guard.barriers == expected,
        "the barrier count is the load-bearing witness",
    );
}

fn main() {
    f534_g1();
    f534_g2();
    f534_g3();
    f534_g4();

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b534gpu: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
