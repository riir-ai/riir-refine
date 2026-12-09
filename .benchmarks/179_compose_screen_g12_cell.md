# Bench 179: Compose Screen G1/G2 Fixture Cell + the G3 Cost Projection (Plan 453 Phase 2)

**Date:** 2026-12-10
**Plan:** [453](../.plans/453_compose_screen_assembled_evidence.md) (Phase 2 — T2.1 signature · T2.2 screen + feasibility · T2.3 report)
**Posture:** `--features compose_screen,rust_perf,kernel_opt,span_shape_dispatch`, `cargo run --release --bin cargo-refine -- compose-report` + `cargo test --lib compose_screen` (23 green) + `--test compose_screen_gates` (11 green)
**Box state (m3, PROVENANCE):** AC Power, battery 100% charged, powermode 2 (High), load 3.95 (1-min; the 15-min 29.78 decayed during the runs), df avail 419 GiB. Interactive Zed lanes active (other agents on sibling repos); the release report runs are single-shot metadata math (no GPU, no timing bar at stake — the G3 cell is a projection, see its verdict).

## The fixture space (disclosed)

The T1.1 fixture's OWN pair space: 44 face records × their same-domain owner rules (the participation pool — 7 kernel hosts, 33 perf hosts). NOT the paper's full-pair-space shape (FormalGen's 418,793 field pairs); a scaled-down honest eval, disclosed in the report output and the plan.

## Gate verdicts (the first ranked run of record)

| Gate | Bar | Measured | Verdict |
|---|---|---|---|
| G1 positives | all 44 T1.1 pairs rank compose-compatible | 44/44 ComposeCompatible (record-derived — the record-carrying host gets `RegionEvidence::RecordedRide`; the SCORE is ownership-blind) | **PASS** |
| G1 negatives | all 9 T1.2 pairs screen out in their declared class | 9/9 screened out — posture 3/3 (FM-encoded declared exclusivities), region 3/3 (declared overlap rows), shape 3/3 (machine-derived from the span-shape annotation algebra) | **PASS** |
| G2 (T1.3 pin) | mean recovery rank ≤ 7.34 (⅓ of the pinned 22.0 derivation) | **3.61** (p50 2, support 23/44; max 29; ranks: 20×1, 9×2, 3×3, 2×4, 2×5, …) — connectivity baseline same-read 14.45 vs the pin derivation 22.0; the pinned ABSOLUTE bar governed | **PASS** |
| G3 projection | ≤ 1.0 ms p50 / ≤ 5.0 ms p95 per RUN (registry-level, once) | registry-only (the run-path shape) **55.6 ms median** / 75.1 max; registry+census (the report's own cost) 58.6 / 78.1 — 25 reps, release | **NOT MET at projection** |

## G3 verdict + consequence

The projection is ~55× the p50 bar at the registry granularity. The cost is the REGISTRY BUILD (1937 signatures over 5 compiled domains, incl. tokenizing 1187 kernel concept heads + scanning all note surfaces for the census) — NOT the feasibility leg (the FM solves are µs-class: 44 pool-posture solves + 9 negative-pair systems per report). Per the pre-registered gate table ("over bar = demote the joint-feasibility leg") the consequence is bounded: **the lane stays report-only** (its birth posture — nothing shipped changes; no actuation was attempted, so there is no regression to demote). Phase-3 run-path wiring is BLOCKED until a cost pass lands; levers of record: lazy/cached signature store, amortizing the registry on the scan path's already-built matcher, or census-off-run-path. A failed cost pass at Phase 3 wiring demotes the run-path half permanently (report-only stands forever) — the pre-registered shape.

## The fixture v1.1 correction (same landing, disclosed)

The T1.1 v1 extractor attributed FACE owners by raw file-order `rule_id` spans — which mis-attributes the `let notes = "…";` local-variable pattern (the marker's byte offset precedes the consuming literal, so the PREVIOUS literal was named). The surface-based v2 extractor (owner = the rule whose RESOLVED note surface — inline `Some("…")`, `let`-var, or kernel `gpu_concept` — carries the marker) re-derived all 44 rows:

| face | v1 owner (wrong) | v1.1 owner (surface-true) |
|---|---|---|
| 441 the victim-choice instance | sampled-gauge-extremum-between-sparse-exports | reactive-memory-gate-needs-hard-backstop |
| 478 the observe-side sampled-event ADMISSION instance | jemalloc-narenas-scales-with-host-not-cgroup-quota | body-limit-before-decompression-bounds-the-wrong-size |
| 452 the batched shard-event SECOND instance | tolerated-tail-taxonomy-active-only-integrity-tolerance | group-flush-barrier-latch-skip-synced-segment-barrier |
| 452 TWO cross-volume coalescing instances | hasher-choice-by-key-provenance-not-habit | checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound |

Row count (44), subjects, and every other owner unchanged; `compose_true` 23/44 unchanged. The G2 bar was NOT re-pinned (T1.3's 7.34 stands — the eval set became surface-true, the pin did not move). Window resolution: 0 misses at v1.1 (v1's 4 misses were the same defect seen from the screen side). The dev-run G2 under v1's fixture measured 5.00 with 4 window misses; under v1.1 it measures 3.61 — BOTH under the bar; the recorded number of the first ranked run of record is 3.61 (the corrected fixture is the fixture).

## The soundness boundary (restated)

Only the typed-interface + joint-feasibility legs carry a provable claim (the FM leg's exactness is pinned by the property battery). The fixture-space ranking is MEASURED EVIDENCE (recovery ranks over listed pairs), never a soundness claim about pairs outside the battery. The compile-gate (`fix_verify`) stays ground truth at apply time — this lane never bypasses it.
