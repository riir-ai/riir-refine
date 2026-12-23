# Plan 595 — omlx v0.8.9 delta batch (Research 601)

**Status:** CLAIMED — authoring (T0–T8) in flight on amo

**Claimed:** zed-amo-i595-author@amo, 1798033606, expires 2026-12-25T13:46:46+00:00

Source: jundot/omlx `v0.8.9` = `7053ba8ec993290e17856c317e184a20a4a016f7`, Apache-2.0. Controlling record: `.research/601_omlx_v089_delta_distill.md` (verdict gate session `6bcf8e17-c123-44c6-b2db-4780f2df8b04`, round 1 AGREE). 6th window on the family — prior coverage B84/B94/B114/B543 (see 601 §prior coverage).

## Tasks

- [ ] T0 re-clone `.raw/omlx` at `7053ba8e` + byte-verify EVERY Research-601 quote (the repo moves fast; the tag pin is the record) + T0b re-reads: `lru_leaf` full definition (paged_ssd_cache.py), R3's bounded-piece loop (`_Layout.__init__` + `_copy` — the code bound the reviewer did not confirm), #6878 `_finished_row_store_start` full function incl. the `start is None → row.clear()` branch, #6666/#6419/#6867/#6853/#6852/#6864/#6876/#6819/#6662 bodies (stat/title-level reads at verdict).
- [ ] T1 dedup re-verification at landing HEAD, 3+ vocabularies per candidate (the verdict's grep set re-runs; dedup-at-mining binds).
- [ ] T2 authoring: R1 `group-chunk-layer-sweep-amortizes-streamed-weight-loads` (kernel_opt) + R2 `persistent-chain-store-evicts-leaves-child-count-gated` (rust_perf; in-rule adjudications vs entries_129 R4 / entries_133 / entries_99 + the #6677 compose cite) + R3 `stream-copy-piecewise-ends-before-next-piece` (rust_perf; in-rule two-regime pair with B463 + B480's interrupt face) + R4 face-or-rule decision (copy-window coupling vs B427 + verify-width — pre-registered face fallback).
- [ ] T3 faces F1–F7 on their owners (entries_104 / B542 / gpu_198 / gpu_04 / B427 / staged-feed ROW for the Locals pool / ane B445) + the thin-row gate (#6898 to_singleton, #6703 single-probe — C+/drop-lean decided at authoring).
- [ ] T4 fixtures `b601_fixtures.rs` standalone-compiled AND executed debug AND -O (four-arm discipline per law; original Rust reproductions — never omlx source).
- [ ] T5 gates: rust_perf + kernel_opt lib, clippy −D ×3 postures, pins_manifest --write, retrieval floors both lanes, fmt, count web one-landing.
- [ ] T6 records: Research 601 → LANDED status line + this plan's `[x]` sweep + the queue LANDING row (same commit).
- [ ] T7 verdict gate on the landing (per the skill's recording law — the landing folds the gate conditions).
- [ ] T8 commit+push on develop (`feat:`/`docs:`), dual_allocation 0/0/0 pre-push, teardown `.raw/omlx` at the landing commit.

## Notes

- All rules suggestion-only NotBenchable (streamed-prefill wall clock / cache metrics — the Batch-136 annotation class); no GOAT cells expected, asserted per the verdict.
- The F6 staged-feed row must NOT open a parallel transient-copy family — the Locals-revisit staged pool (R9/R10) owns the landing window; this batch only records the second-instance evidence.
- Lane intel handoff (named-not-filed): plan-623's queue owns the layer-streaming reference-design row; 1253 stays closed (watch-only).
