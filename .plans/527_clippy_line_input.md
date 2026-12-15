# Plan 527 — Clippy line input mining
**Status:** IN PROGRESS — Batch 531, source review.
**Claimed:** codex-514@m3, 1797309299, expires 2026-12-17T04:34:59+00:00

Pin rust-lang/rust-clippy at `3908db84fa183f43713298ae61603ddaca755559`. Review read_line_without_trim and its UI controls. The consumer is riir-refine's Clippy domain.

- [ ] Verify source and UI cases at the pin and compare both corpus and proposer coverage.
- [ ] Test candidate scope, counterexamples and preservation of significant whitespace. Record the decision in research.
- [ ] If a rule qualifies, author entries and fixtures, refresh count pins and generation freezes, run G1–G3 and retrieval checks, and update domain docs and AGENTS.md.
- [ ] Record the queue outcome, push and remove temporary sources.
