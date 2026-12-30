# Plan 664 — Screen sliced_string_as_bytes on Clippy 0.1.99
**Status:** ACTIVE — test UTF-8 boundary behavior before admitting edits.
**Claimed:** codex-6e3286864397@amo, 1798625859, expires 2026-12-31T10:17:00Z

- [ ] Reconcile Bench 094 wave 5 against the current corpus and local spans.
- [ ] Replay actual suggestions for valid and split UTF-8 ranges.
- [ ] Record admission verdict and close the lease.
