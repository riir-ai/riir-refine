//! Batch 534 — the `TensorFold` 1.4.3 release delta, `kernel_opt` half
//! (`entries_gpu_215`; Plan 530 / Research 530 — the Metal guarded-bank
//! survivor; the `rust_perf` half is `entries_185` this batch; the CUDA
//! conditional-fixture arm stays PARKED with its 4090 cell). Source:
//! ashhart/TensorFold v1.4.3 @ `d3229b7fd64c3769e53cc522c8f2124f96a31712`
//! (Apache-2.0; T0 12-15 + re-clone `/tmp/tf534-pin` HEAD == pin EXACT
//! 12-17, quotes re-read first-hand at the pin this pass). ONE
//! suggestion-only NotBenchable-by-platform rule: `guarded-tail-bank-repurposes-activation-stage`
//! (`MemoryAccess`, conditional B−; Deployed reach C — the model-gate
//! disclosure carried). The fixture is ORIGINAL Rust (zero upstream
//! paste — the transcription law binds even though the upstream is
//! Zig/MSL).

use super::KernelRule;

pub fn entries() -> Vec<KernelRule> {
    vec![KernelRule {
        rule_id: "guarded-tail-bank-repurposes-activation-stage".into(),
        gpu_concept: r#"MECHANISM (shared-memory bank RE-PURPOSING under a guarded-tile admission; category — MemoryAccess, conditional B−): a double-buffered MMA pipeline stages its weights in TWO threadgroup banks (bank ping-pong: stage group g+1 into the off bank while group g computes), and its PARTIAL tile arm — the guarded tail where the row/col guard admits only some rows — cannot afford a third bank at its static threadgroup-memory budget. THE LAW: on the guarded-tail arm, STOP the weight lookahead (the ping-pong prefetch — there is no next group to stage into that schedule anyway) and RE-PURPOSE the second bank as the ACTIVATION stage: stage the X tile into bank 1 (the bank the full-tile arm used for the lookahead), compute from bank 1, and the whole guarded path stays at the SAME static threadgroup bytes as the full-tile arm (8192 B here — the 12288 B three-bank alternative is the named counter-shape; the budget is the pipeline's own constant, and the guarded arm must NOT raise it). THE ADMISSION IS THE GUARD, not a shape probe: the repurposed path runs only where the tile guard fails (rows past the matrix end) or a debug/audit control forces it — the full-tile arm keeps the ping-pong lookahead; the two arms share ONE arithmetic contract (identical MMA op sequence, identical accumulation order), so a byte-parity check between the arms is the standing correctness gate — the repurposed bank must never change the arithmetic, only where the tiles are staged. THE BARRIERS MOVE WITH THE STAGING: each stage-then-compute pair keeps one threadgroup barrier between the stage and its use (the bank is written and read by different threads), and the barrier the LOOKAHEAD arm skipped between groups (its stage overlapped the compute) is present in the repurposed arm (stage, barrier, compute per group) — deleting it is the tamper the source's own contract test rejects. THE OOB HALF IS THE POINT of the guarded arm: rows past the matrix end stage as EXPLICIT ZEROS (a zero-fill helper, never an unchecked read past the buffer), so the padded rows compute zeros and the output guard stays untouched — partial tiles produce exact results without a second output-gardening pass. Deployed reach C (disclosed honestly): the guarded arm serves only partial edge tiles of one model family's dense FP8 prefill, gated behind the family's own NAX qualification macro — the mechanism generalizes, the reach is the family. KINSHIPS (adjudicated at claim HEAD `f323b0ca`, 3+ vocabularies: guarded tail / bank repurpose / activation stage / partial tile / threadgroup budget / ping-pong): gpu_50 owns the DOUBLE-BUFFERING schedule (the ping-pong lookahead THIS stops on its arm — compose: THIS is the arm where the schedule deliberately does not run); gpu_15 owns SPARSE-PADDING REUSE (padding consumed from a shared pool — compose: the zero-fill here is written into the repurposed bank, not reused from a pool); entries_gpu_119 owns the few-row MMA dispatch admission (which launcher shape a few-row input takes — compose: THIS is what the kernel does INSIDE the guarded tile that admission lands on). ANTI-REGIMES: a full tile (the guard passes — keep the lookahead, the repurposed path would serialize the pipeline); a static budget with room for a third bank (take the third bank — the repurpose is the budget-constrained arm, not a style); an unguarded kernel (no partial tiles — the arm is unreachable); a bank the lookahead still needs on the SAME arm (the repurpose must own the bank outright on its path — shared live banks need the third bank instead). REGIME: double-buffered MMA pipelines with a static threadgroup-memory budget whose guarded tail tiles cannot afford the activation bank. SUGGESTION-ONLY NotBenchable-by-platform (the win is the guarded arm's static-memory fit on Metal 4 tensor hardware — no validator axis; the contract evidence is the M5 12-cell paired run recorded in the plan + the fixture's original CPU model of the staging/budget/parity contracts). UPSTREAM: present at the pin — their own landed design, decision content, never a PR. Source: ashhart/TensorFold v1.4.3 @ `d3229b7fd64c3769e53cc522c8f2124f96a31712` (Apache-2.0) — zig/kernels/metal/deepseek_v41/fp8_mma.metal:145 (the two-bank layout `threadgroup bfloat wt[2][64 * 32]`), :166-200 (the full-tile arm: lookahead stages g+1 into the off bank mid-compute, `TF_CTL` the audit control), :202-231 (the guarded arm verbatim: "Partial row tile or TF_CTL == 1: reuse wt[1] for staged X to stay at 8192 B TG memory with zero OOB reads" — stage16 + stage_x into wt[0]/wt[1], one barrier per pair, the r0+xr>=R zero-fill inside tf_dsv41_nax_stage_x :105-118), :150-152 (the qualified-tile admission `r0 + 64u <= a.R && TF_CTL != 1`), the static-bytes contract test zig/tests/contract/metal_dsv41_fp8_mma.zig (requires exactly 8192 or 12288 B threadgroup memory, prohibits the SIMD fallback). The plan's M5 device run: 12/12 paired cells PASS (63/64/65 rows x 2/9 K groups x forced guarded full tile x padded readouts; guard untouched; both arms byte-identical to an exact integer oracle; job `01a278a7`, verdict `8fb56e6aa`). Batch 534 (nominal) / Plan 530 / Research 530."#.to_string(),
        ref_shape: r"// naive guarded tail: the pipeline keeps its third bank for the
// activation stage on EVERY arm -- the static threadgroup budget
// pays 12288 B for the whole kernel because the partial tiles need it.
//
// wt: [buf0; 4096] weight bank A
//     [buf1; 4096] weight bank B
//     [xbuf; 4096] activation stage (the dedicated third bank)
fn guarded_tile(rows_valid: usize, groups: usize, stage_x: impl FnMut(usize)) -> usize {
    let _ = rows_valid;
    for g in 0..groups {
        stage_x(g); // reads xbuf -- the third bank's whole reason
    }
    4096 * 3 // the static budget: three banks everywhere
}".into(),
        opt_pattern: r"// optimized: the guarded arm re-purposes the lookahead bank as the
// activation stage -- the static budget stays at TWO banks (8192 B)
// for every arm, the lookahead simply does not run on the guarded path,
// and rows past the matrix end stage as explicit zeros.
//
// wt: [buf0; 4096] weight bank (full-tile arm: stage current)
//     [buf1; 4096] weight bank (full-tile arm: lookahead)
//                 (guarded arm: buf1 IS the activation stage)
fn guarded_tile_banks(rows_valid: usize, rows_total: usize, groups: usize) -> usize {
    let guarded = rows_valid < rows_total;
    if guarded {
        for g in 0..groups {
            // stage weights into buf0, stage X into buf1 (the repurposed
            // bank), one barrier between the stage and its use, compute.
            let _ = g;
        }
    } else {
        // full tile: the ping-pong lookahead keeps both weight banks.
    }
    4096 * 2 // the SAME static budget on every arm
}".into(),
    }]
}
