# Bench 189 — Batch 478-R1 GOAT cell: `histogram-observe-atomic-cells-cas-sum` lands TWO-REGIME (C2 fired)

**Status:** RECORD — the pre-registered ladder executed (plan 457 T4b; job requeued r6 after five setup-failure classes, all recorded in the queue snapshot's requeue chain).

## The cell

`batch478_r1_goat_cell` (the landed `#[ignore]`d test, `70a279292877`) — `PerfBenchValidator.run_bench_with_determinism(rid, spec, 2)`, sizes = THREAD counts 1/2/4/8/16 (C2's ≥16 arm in), Mutex baseline vs atomic cells + the f64-as-bits CAS sum, dyadic observation values (bit-exact sums under ANY interleaving — the G1 arm).

## Result (bmo, exclusive lane, job `01a29fe5-c415`, 2026-12-22T22:38Z; runner thread-caps 5)

| threads | buggy (Mutex) | fixed (atomic cells) | speedup | allocs | outcome |
|---|---|---|---|---|---|
| 1 | 378,350 ns | 219,114 ns | **1.73×** | 8→6 | Faster |
| 2 | 1,807,148 ns | 5,881,292 ns | 0.31× | 11→9 | **Slower** |
| 4 | 6,922,967 ns | 9,560,625 ns | 0.72× | 17→15 | **Slower** |
| 8 | 15,942,062 ns | 36,472,083 ns | 0.44× | 29→27 | **Slower** |
| 16 | 27,556,389 ns | 55,573,500 ns | 0.50× | 55→53 | **Slower** |

Alloc axis two-run stable (the determinism leg held). Ladder line verbatim: `contented arms win-or-tie 0/3 (>=4 threads), single-thread no-regression=true`.

## Verdict — the pre-registered ladder binds

**TWO-REGIME per gate condition C2 — the falsifier fired, honestly.** The uncontended arm wins big (1.73×, the Mutex's serial-serialization cost is real at one observer), and every contended arm LOSES — worse at 2 threads (0.31×) than at 16 (0.50×). C2's named mechanism is the amplifier: the single f64 sum cell's `fetch_update` CAS loop retries under contention, and the retry storm on ONE cell costs more than the Mutex's own serialization buys — the atomic-cells shape's win survives only where the Mutex would never have contended. Not the predicted "win at moderate counts, erode at ≥16" — the erosion starts at the FIRST contended arm. The honest reading: this workload's contention profile (4 buckets × 50k obs/thread, every thread hitting every bucket) puts the sum cell on nearly every observation; the rule's regime conditions must name this — the win needs an aggregate whose per-observation write set is SPREAD across the cells (many buckets, locality), not one hot cell beside the counters.

**Consequence (the rule's landing class):** R1 stays CORPUS with the measured split carried in-rule — the GOAT does not promote an armed default (there is no default to promote in this corpus — suggestion-only rules are consulted, never auto-applied — so the two-regime split is the rule's own regime-condition sharpening, not a demotion). The in-rule text now carries: win = uncontended/single-observer aggregates (1.73× measured); anti-regime = any hot shared aggregate beside the counters (0.31–0.72× measured at every contended arm) — sharded or per-thread sums beyond (the remedy C2 named in-rule).

## Provenance

bmo exclusive lane (the C3 posture — "a busy rig is NOT the fold"; the rig was empty: the job took the exclusive lane immediately at queue). Runner thread-caps 5 (CARGO_BUILD_JOBS/MAKEFLAGS/RAYON_NUM_THREADS=5). `bench_preflight.sh` is the mac-boxes' instrument — bmo's posture is disclosed by the runner's own caps line + the exclusive-lane grant; the numbers above are the validator's own two-run-stable medians. Debug-profile test harness (the validator's standard posture; the alloc axis is the deterministic read, the wall axis the noisy one — the verdict rests on the ladder shape, stable ×2).

Session: zed-e64126d0@amo, epoch 1797975660.
