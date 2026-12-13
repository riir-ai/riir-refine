# Research 512 — the ryhl.io "Async: What is blocking?" RE-DISTILL (Batch 506)

**Status:** RECORD — Batch 506 landed 2026-12-13 (zed@m3, the m3 mining lane; R1 = `entries_159` `multithreaded-runtime-absorbs-blocking-tasks-in-tests`, the ONE unowned axis; ZERO faces per verdict C2; rust_perf 623 → 624; fixtures b506_perf 11/11 standalone debug AND -O; the landing commit carries the verdict session and the pool-row corrections).

## Source

`https://ryhl.io/blog/async-what-is-blocking/` — "Async: What is blocking?" (Alice Ryhl, 2020-12-21). POST-ONLY: the URL is the pin (the dial9 / `entries_125` precedent); no license on the page — short attributed quotes only, never pasted wholesale; ORIGINAL fixtures only (the transcription law). Live-fetched 2026-12-13 at the claim (full text read).

## The re-distill finding of record

**The source is ALREADY MINED — and the pool that named it was stale.** This note exists as the correction of record for a three-lane chain of title-level pool naming that the dedup gate caught at its own batch:

1. **Research 180 / Batch 153 mined the source's CODE half** (2026-09): `blocking-sleep-in-async` (entries_06) cites the blog verbatim ("Source: ryhl.io/blog/async-what-is-blocking/ ... verified live 2026-09-18"); `rayon-bridge-oneshot` (entries_06) cites §"The rayon crate" + the danger quote; `spawn-blocking-cpu-pool-choice` was DECLINED as an annotation ("CPU-boundness is unprovable from shape alone", folded into `batch-blocking-pool-segment`'s notes, carrying the pool-choice table + the dedicated-thread-for-forever row as anti-regime (c)); the 10–100 µs rule of thumb was folded into `async-yield-point`'s regime notes (entries_02).
2. **Research 180's own follow-up row** named "the Tokio blog 'Reducing tail latencies with automatic cooperative task yielding'" — but that blog IS `tokio.rs/blog/2020-04-preemption`, ALREADY cited in entries_02 + entries_06. The row named the TITLE, not the URL; a URL check at naming time would have shown it consumed.
3. **Research 511's accumulation clause** (the B505 landing's follow-up pool: "Alice Ryhl blocking-in-async + the tokio shared-state tutorial + mini-redis") was written pool-level, not dedup-verified. Batch 506's T1 dedup proved all four pool rows consumed: ryhl.io (R180/B153, above); the coop-yield blog (= 2020-04-preemption, cited); the shared-state tutorial (consumed as decision content in entries_158's notes — "the tokio tutorial's own shared-state chapter makes the same point"); mini-redis (entries_06's canonical-instance cite on the semaphore rule, server.rs @ 3d93b42b).

The lesson (standing, worth carrying): **a pool row names a source only after a URL/dedup check** — title-level naming is the false-pool class, and the dedup gate auditing its own queue is the gate working, not a failure.

## The one unowned axis (the batch's yield)

The blog's remaining genuinely-unowned axis: **the testing-visibility trap** (R1 `multithreaded-runtime-absorbs-blocking-tasks-in-tests`, measurement-honesty, B−, suggestion-only NotBenchable-by-domain). Attributed claim: "if you replace it with tokio::spawn and use a multi-threaded runtime, you will be able to run multiple blocking tasks until you run out of threads. The default Tokio runtime spawns one thread per CPU core... This is enough that you can miss the issue when testing locally, but sufficiently few that you will very quickly run out of threads when running the code for real."

Mechanism: a blocking hazard reachable through `tokio::spawn` is invisible under the multi-threaded runtime — it absorbs up to ~#cores concurrent blocking tasks, the task still COMPLETES, so a completion-only assertion stays green while the park is fully present. Exposure: the `current_thread` flavor serializes (the park stalls every task on the one worker), and `#[tokio::test]`'s DEFAULT flavor IS current-thread — the trap is an explicit-opt-in shape (`flavor = "multi_thread"` or a hand-built multi runtime, the second sub-shape). Fix-space two arms: declare the exposure flavor for blocking-hazard paths, or assert concurrency observably (an interleaving/latch/barrier witness the hazard prevents from completing), never completion-only under multi_thread.

Zero-owner evidence: greps `multithreaded runtime / out of threads / testing locally / miss locally` → zero owner corpus-wide at landing HEAD; the verdict's independent re-grep concurred (`current_thread`/`multi_thread` appear only in an unrelated kernel fixture + a vello path cite).

## Verdict gate

Session `567a60b6-ddec-47e7-a60e-273fc2671d98`, round 1 **AGREE** (8 conditions, all folded at recording):

- C1 — wording pins both halves (absorption + exposure), the `#[tokio::test]` default-flavor fact carried, fix-space two arms, the second sub-shape in-rule.
- C2 — **ZERO faces**: cite both directions with `blocking-sleep-in-async` (the code-level twin), never a face — the same-family cross-axis kinship precedent (`await-boundary-breaks-write-coalescing-window` vs `blocking-sleep-in-async`).
- C3 — the B505 F1 face on `tokio-guard-across-await` (entries_02) occupies the `current_thread`+`join!` vocabulary — named adjacent-distinct in-rule (compile-net coverage vs test-instrument blindness).
- C4 — the fourth anti-regime (tests inside blocking contexts where blocking is correct).
- C5 — fixtures + standing gates endorsed (b506_perf decision-table shape; the 623→624 count web).
- C6 — this note born-complete RECORD + the R180 dated pool-delta line + the R511 status update + the snapshot corrections.
- C7 — score-bench B368 posture accepted (suggestion-only rust_perf delta, zero clippy_lints surface; NOT owed).
- C8 — grade B−.

## Batch 506 gates (the landing record)

- Fixture `b506_perf_fixtures.rs`: 11/11 standalone debug AND -O, zero warnings, ORIGINAL models only.
- lib default: 4183 passed / 0 failed (after `pins_manifest.py --write`: rust_perf 624 / notbenchable 453 / total per-domain counts consistent).
- clippy -D: touched surfaces clean; the one residual `entries_gpu_186` too_many_lines stash-verified PRE-EXISTING at HEAD (the B505 disclosure, unchanged).
- Retrieval floors at the default posture: 30 passed / 0 failed — HELD, no re-pin.
- Count web one-landing: mod.rs header + tests chains (tests_02 ×3, tests_04 ×1, tests_05 ×4) + the kernel-side rust_perf witness + health_views ×2 + AGENTS §Role + README + this domain doc + pins_manifest --write, all in the same commit as the corpus change.
- Numbering: plan 484 / research 512 / no issue allocated.

## Pool state after B506

The tokio-prose pool is EXHAUSTED (this note is its closing record). The 12-13c staged-leads addendum (90c3be4d5, zed-01eb4674@amo) refilled the kernel_opt/rust_perf pools — Batch 507+ consumes those rows per the batch-number arbitration mailed to the staging lane (the push-arbiter law: the B506 claim 2bfaea8e epoch 1797157610 predates the addendum's landing by one minute; no competing claim existed).
