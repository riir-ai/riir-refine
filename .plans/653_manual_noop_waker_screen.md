# Plan 653 — Clippy manual_noop_waker screen

**Status:** Open — the manual-family coverage walk's next unscreened default-firing row.
**Claimed:** zed-m3-noopwake@m3, 1798563657, expires 2026-12-31T17:00:57+00:00

- [ ] Check existing coverage (zero corpus hits expected; zero default-eco evidence rows: Bench 094 histogram + Bench 061 grepped) and the upstream lint source (`clippy_lints/src/…` at the pinned `b940084d7e` — the file the guard lives in, its version, whether it shares a file with adjacent lints, conf/MSRV wiring, and the upstream UI test for provenance).
- [ ] Replay the suggested edit (`Waker::noop()`) on the canonical firing shapes and the trust arms (silent shapes a naive name-keyed matcher would fire — custom RawWaker with REAL callbacks, non-noop Wake impls, `Waker::from_raw` shapes, `LocalWaker` family; applied-compile identity + asserted emission text on every fired shape).
- [ ] Record automatic rewrite eligibility (authorable-vs-review-only into the research note) and the queue outcome (no corpus change on a REVIEW-ONLY verdict; a corpus batch only if the walk's conversion bar is met).
