# Plan 646 — Clippy manual_hash_one screen
**Status:** Closed 29 December 2026 ICT. [Research 649](../.research/649_manual_hash_one.md) found the suggestion fires-and-breaks on inherent `build_hasher` receivers (typeck territory) and zero default-eco evidence mass. Review-only.
**Lease closed:** glm-flash@amo, 1798589646, original expiry 2026-12-31T22:00:00Z (claim `debbb711`).

- [x] Check existing coverage (zero corpus/research/snapshot hits verified by grep at HEAD) and pinned upstream fixtures (tests/ui/manual_hash_one.rs + the lint source read at `b940084d7e`).
- [x] Replay the suggested edit on the canonical/slice/owned shapes with a fixed-seed digest-identity control, and on the hazard classes (inherent build_hasher trust probe, double finish, two hashes, finish-before-hash, other hasher, no hash).
- [x] Record automatic rewrite eligibility, evidence census (0 default-eco rows) and queue outcome.
