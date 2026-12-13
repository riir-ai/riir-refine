# Plan 488 — subrosa distill batches (Research 516)

**Status:** OPEN — plan-first staged; Batch 509/510 UNCLAIMED (Batch 508 = mlx-serve, Plan 487)
**Claimed:** zed-7a7b9266@amo, 1797185472, expires 2026-12-15T18:11:12+00:00

- [ ] T0 — re-clone `.raw/subrosa` @ `02146cb950750e4c58e775708b0b5304ec02d020` (Apache-2.0) + read the verdict-unread trees: `src/engine/`, `src/exec/`, `src/plan/`, `src/ops/`, `src/model/`, `src/view/`, `src/cli/` bulk, `tests/build/` (2-lane pattern, disjoint scopes; coordinator re-greps every reachability claim)
- [ ] T1 — dedup re-verification at HEAD against the live corpus (both vocabularies per candidate; the verdict's greps are a claim, re-run at claim time per the Batch-409 lesson)
- [ ] T2 — Batch 509 (rust_perf): R1 GOAT cell FIRST — ⛔ pre-registered bench shape (verdict 9a3190de r1): the mtime floor itself is an INPUT class — three arms: (a) stat-changed-bytes-same, (b) bytes-changed-under-preserved-mtime (the bad case the ledger must catch), (c) clean. A bench ignoring mtime measures hashing cost, not the ledger — no such arm may stand for R1. Demotion clause: cell fails → R1 = face on entries_99, batch stays suggestion-grade
- [ ] T2b — Batch 509 (rust_perf): R2 `verify-reuse flaky-vs-unobserved typing` (measurement-honesty, NotBenchable-by-domain annotation, the Batch-136 shape)
- [ ] T2c — Batch 509 (rust_perf): R5 admission two-regime + R6 page-delta (⛔ R6 carries a per-platform Darwin annotation, never a cross-platform claim); staged pool (sweep-pins, hardlink-seal guard, two-pass durability) rides whichever batch claims it
- [ ] T3 — Batch 510 (sec): R4 `portability gate` FIRST (verdict r1: the more distinct of the two); R3 FACE-first on the download-verify family (B345/B483 kin) — `first-publication-wins` is the one point that may still stand as its own rule; adjudicate R4 vs `load-path-per-component-trust-walk` both directions in-rule
- [ ] T4 — fixtures: ORIGINAL minimal Rust reproductions only (the corpus fixture law); every fixture standalone-compiled AND executed debug AND -O pre-entry
- [ ] T5 — verdict gate (request_verdict) BEFORE each landing; standing gates (lib + clippy touched surfaces + retrieval floors) + pins_manifest --write + count web one-landing on every landing
- [ ] T6 — research note status update (516 → RECORD at first landing; both-grade rule if any correction) + queue-snapshot LANDED rows + AGENTS count updates
- [ ] T7 — commit+push each batch on develop; teardown `.raw/subrosa` + scratch target dirs at each landing (Cleanup-at-completion)

Lane-intel riders (advisory, not committed work): test-result reuse is DEV-LOOP-ONLY intel — never a gate verdict (the compile-vs-EXECUTE law binds; gates run in pinned cold lanes on purpose). Owner-gated trial offer stands: an `sr` trial on one gate lane would price test-reuse against the seal merge tier. The riir-deployer portability-scan follow-up (R4 at home for vessel/release artifacts) is offered, not filed.
