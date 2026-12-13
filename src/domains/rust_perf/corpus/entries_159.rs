//! Batch 506 — the ryhl.io "Async: What is blocking?" RE-DISTILL (Plan 484 /
//! Research 512). ONE rule, ZERO faces (verdict condition C2: cite both
//! directions, never a face — the corpus's same-family cross-axis kinship
//! precedent). R1 `multithreaded-runtime-absorbs-blocking-tasks-in-tests`
//! (measurement-honesty) — the source's ONE genuinely unowned axis: the
//! testing-visibility trap. The blog's CODE half was mined at Batch 153 /
//! Research 180 (`blocking-sleep-in-async` + `rayon-bridge-oneshot` cite it
//! verbatim; `spawn-blocking-cpu-pool-choice` the declined annotation; the
//! 10–100 µs the `async-yield-point` regime note); the RE-DISTILL found the
//! TEST-posture half uncovered.
//!
//! The re-distill verdict (gate session `567a60b6-ddec-47e7-a60e-273fc2671d98`
//! round 1 AGREE, 8 conditions folded at recording — C1 wording pins, C2
//! zero-faces-cite-both, C3 the adjacency row, C4 the fourth anti-regime, C5
//! fixtures + count web, C6 the corrections shape, C7 the score-bench B368
//! posture, C8 grade B−): the Research 511 "follow-up pool" is EXHAUSTED, not
//! open — the coop-yield blog row names `tokio.rs/blog/2020-04-preemption`
//! BY TITLE, already cited in `entries_02` + `entries_06`; the shared-state
//! tutorial rides `entries_158`'s decision content; mini-redis is
//! `entries_06`'s canonical-instance cite. The dedup gate auditing its own
//! queue's stale pool rows IS the gate working (the correction of record is
//! Research 512).
//!
//! Source: `ryhl.io/blog/async-what-is-blocking/` ("Async: What is
//! blocking?", Alice Ryhl, 2020-12-21). POST-ONLY: the URL is the pin (the
//! `entries_125` precedent); no license on the page — short attributed
//! quotes only, never pasted wholesale; ORIGINAL fixtures only (the
//! transcription law). Live-fetched 2026-12-13 at the claim.
//!
//! Fixture: `fixtures/b506_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B506.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b506_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the TEST-instrument-blindness axis (zero owner at dedup,
        // independent re-grep at the verdict confirmed: `current_thread`/
        // `multi_thread` appear only in an unrelated kernel fixture + a
        // vello path cite). The blog's CODE half (fix the blocking) is
        // `blocking-sleep-in-async`'s (entries_06) — cited both directions,
        // never a face (verdict C2). ────
        PerfRule {
            rule_id: "multithreaded-runtime-absorbs-blocking-tasks-in-tests".to_string(),
            name: "a blocking hazard reachable through tokio::spawn stays invisible under the multi-threaded runtime — test the suspect path under current_thread (or assert an interleaving witness), never completion-only under flavor = \"multi_thread\"".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE BLIND POSTURE: the blocking hazard's test runs under the
// multi-threaded runtime and asserts COMPLETION only. The runtime
// absorbs up to ~#cores concurrent blocking tasks, so every spawned
// task still finishes — the assertion stays GREEN while the hazard
// (a parked worker serializing every task on it) is fully present.
#[tokio::test(flavor = "multi_thread")]
async fn workers_finish() {
    let (tx, mut rx) = mpsc::channel(64);
    for i in 0..8 {
        let tx = tx.clone();
        tokio::spawn(async move {
            block_for_a_while();            // the blocking hazard —
            tx.send(i).await.unwrap();      // parks a worker thread
        });                                 // under multi_thread: ABSORBED
    }
    drop(tx);
    let mut got = Vec::new();
    while let Some(i) = rx.recv().await {
        got.push(i);
    }
    assert_eq!(got.len(), 8); // completion-only: PASSES either way —
}                             // the instrument cannot see the park

// THE SECOND SUB-SHAPE (same blindness, no flavor attribute anywhere):
// the test builds its OWN multi-threaded runtime around a completion
// assertion — the trap is an explicit-opt-in shape and this is the
// explicit opt-in."#
                .to_string(),
            fixed_code: r#"// THE EXPOSED POSTURE: the suspect path runs under current_thread
// (the flavor that serializes — a blocking park now stalls every task
// sharing the single worker and the test DEADLOCKS or overruns its
// deadline instead of passing). `#[tokio::test]`'s DEFAULT flavor is
// current-thread: the trap fires only where the flavor was opted INTO
// (`flavor = "multi_thread"`) or a runtime was built by hand.
#[tokio::test] // current_thread by default — the park is VISIBLE here
// (a deadline via tokio::time::timeout, or the harness's own watchdog,
// turns the serialized park into a RED instead of a hang)
async fn workers_finish_blocking_hazard_visible() {
    // ...the same spawned blocking work; under one worker the park
    // serializes the rest — a stall, a watchdog trip, or a broken
    // interleaving witness is the RED that production deserved.
}

// THE SECOND ARM — assert the CONCURRENCY ITSELF, observably, instead
// of only completion: a latch/barrier witness proving the spawned
// tasks actually interleaved. Under multi_thread with a blocking park
// the witness NEVER completes; under a fixed hazard it fails loud:
//   let witness = Arc::new(Barrier::new(2));
//   spawn both halves; each waits on the witness mid-flight —
//   completion-only tests pass with zero interleaving; this one cannot.
//
// RULE: blocking-hazard paths get the exposure flavor or an
// interleaving witness — never completion-only under multi_thread.
// Tests whose subject IS multi-thread scheduling, load/capacity tests
// that deliberately measure pool exhaustion, and code already inside
// blocking contexts (spawn_blocking / dedicated thread — blocking is
// correct there, the code-level twin's anti-regime) are out of scope."#
                .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is TEST-CLASS honesty (a false-green concurrency test), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ryhl.io/blog/async-what-is-blocking/ (\"Async: What is blocking?\", Alice Ryhl, 2020-12-21), POST-ONLY — the URL is the pin, no license on the page (short attributed quotes only; never pasted wholesale), live-fetched 2026-12-13 at the claim. THE RE-DISTILL FINDING of record: the source is ALREADY MINED — Research 180 / Batch 153 landed its CODE half (blocking-sleep-in-async + rayon-bridge-oneshot cite the blog verbatim, verified live 2026-09-18; spawn-blocking-cpu-pool-choice the declined annotation; the 10-100 us the async-yield-point regime note); Research 511's follow-up-pool rows are STALE (the coop-yield row names tokio.rs/blog/2020-04-preemption BY TITLE, already cited in entries_02 + entries_06; the shared-state tutorial rides entries_158's decision content; mini-redis entries_06's canonical-instance cite) — the re-distill is the correction of record (Research 512). THE ONE UNOWNED AXIS + THE PINNED CLAIM (attributed, C1 both halves): (a) ABSORPTION — \"if you replace it with tokio::spawn and use a multi-threaded runtime, you will be able to run multiple blocking tasks until you run out of threads. The default Tokio runtime spawns one thread per CPU core... This is enough that you can miss the issue when testing locally, but sufficiently few that you will very quickly run out of threads when running the code for real\" — the task COMPLETES, so a completion-only assertion stays green while the park is fully present; (b) EXPOSURE — the current_thread flavor serializes (the park stalls every task on the one worker: stall/timeout/broken interleaving is the RED), and #[tokio::test]'s DEFAULT flavor IS current-thread, which makes the trap an EXPLICIT-OPT-IN shape (flavor = \"multi_thread\" or a hand-built multi-threaded runtime — the second sub-shape, same blindness with no attribute at all). FIX-SPACE two arms: declare the exposure flavor for blocking-hazard paths, or assert concurrency observably (interleaving witness / latch / barrier — a witness the hazard prevents from completing), never completion-only under multi_thread. ADJACENCY (verdict C3, named in-rule): the B505 F1 face on tokio-guard-across-await (entries_02) occupies the current_thread+join! vocabulary — the COMPILE-NET coverage axis (a guard across an await compiles where Send is not required and deadlocks at runtime); THIS owns the TEST-INSTRUMENT-BLINDNESS axis (a runtime flavor absorbing a hazard a completion assertion cannot observe) — adjacent-distinct both directions, the vocabulary overlap must not read as ownership. KINSHIP (C2, cite both directions never a face): blocking-sleep-in-async (entries_06) owns the CODE-level hazard (the blocking call's async twin); THIS owns the TEST posture that lets the hazard ship; a finding can need both halves (fix the call AND expose the test). batch-blocking-pool-segment + rayon-bridge-oneshot (entries_06) cite the work-HOME choice; async-yield-point (entries_02) the await-distance budget — none own the test axis. DEDUP (3+ vocabularies, live at landing HEAD): multithreaded runtime / out of threads / testing locally / miss locally — ZERO owner corpus-wide (the verdict's independent re-grep concurs: current_thread/multi_thread only in an unrelated kernel fixture + a vello path cite). REGIME: any tokio test suite covering code that can block between awaits (the entries_125 named-home posture; the join!-vs-spawn asymmetry is the demo). ANTI-REGIMES (C4, four): (1) tests whose subject IS multi-thread scheduling (they need the flavor they test); (2) load/capacity tests deliberately measuring pool exhaustion; (3) completion-only tests whose subject has no blocking surface (no hazard, nothing to expose); (4) tests INSIDE blocking contexts (spawn_blocking / a dedicated thread) where blocking is correct — the code-level twin's own anti-regime, out of scope here. UPSTREAM: n/a — blog decision content, no fix space. Fixture b506_perf_fixtures f506_r1a (the decision table: completion-only under multi_thread → BLIND, never a pass posture; current_thread declared → EXPOSED; interleaving witness present → OBSERVABLE; blocking-context subject → OUT-OF-SCOPE; the hand-built-runtime arm reads BLIND too — the second sub-shape) + f506_r1b (the flavor matrix as data: #[tokio::test] default = current_thread, flavor = \"multi_thread\" = multi, tokio::main default = multi, hand-built Runtime::new().enable_all() = multi — the opt-in trap's four cells). Plan 484 / Research 512, verdict session 567a60b6-ddec-47e7-a60e-273fc2671d98 r1 AGREE (8 conditions folded). Batch 506.".to_string()),
            // Not benchable: test-class honesty metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
