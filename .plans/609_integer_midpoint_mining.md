# Plan 609 — Batch 618 integer midpoint mining
**Status:** T0 source review in progress.
**Claimed:** codex-9b9423361c8a@amo, 1798272656, expires 2026-12-28T08:10:56Z

- [ ] Verify Rust 1.91.0 Clippy manual_midpoint and integer library semantics.
- [ ] Deduplicate against the Clippy and Rust performance corpora. Check overflow, rounding and MSRV constraints.
- [ ] Author surviving entries and tests. Update count pins and frozen data for corpus changes.
- [ ] Run G1/G2/G3, score and retrieval checks for corpus changes.
- [ ] Record research, docs, AGENTS and queue disposition. Commit and push.
