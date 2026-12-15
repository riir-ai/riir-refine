# Plan 527 — Clippy line input mining
**Status:** CLOSED — Batch 531. [Research 527](../.research/527_clippy_line_input.md) records the seven diagnostics and the counterexamples.
**Lease closed:** codex-514@m3, 1797309299, was expires 2026-12-17T04:34:59+00:00

Pin rust-lang/rust-clippy at `3908db84fa183f43713298ae61603ddaca755559`. Review read_line_without_trim and its UI controls. The consumer is riir-refine's Clippy domain.

- [x] Verify source and UI cases at the pin and compare both corpus and proposer coverage.
- [x] Test candidate scope, counterexamples and preservation of significant whitespace. Record the decision in research.
- [x] No rule qualified. Corpus, freezes and retrieval inputs are unchanged.
- [x] Record the queue outcome, push and remove temporary sources.
