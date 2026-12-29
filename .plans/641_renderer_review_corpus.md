# Plan 641 — Render extraction and bloom review
**Status:** Closed. Review-only Rust performance corpus from the tactics renderer.
**Lease closed:** codex-0207f50ce11f@m3, 1798547453, expires 2026-12-31T11:30:53Z

- [x] Check existing guidance for per-frame staging allocation and multi-pass blur cost.
- [x] Add missing review cases with controls for buffer ownership and visual tradeoffs.
- [x] Verify corpus retrieval, counts and tests. Keep automatic rewrites disabled.

Claim `c5499cf4`. [Research 646](../.research/646_renderer_review_corpus.md)
records the source sites and scope. Four renderer checks passed. The wider
selection passed 310 tests with 26 ignored on rerun. One earlier concurrent
run failed the unrelated Batch 470 SIMD timing assertion. No timing claim.

A nonempty leased perf domain replaces the built-in seed by design.
The local CLI showed just two perf rules under epoch 2993. Verify the
seed in a clean workspace without a lease. This change does not publish
a network epoch or alter pinned runs.
