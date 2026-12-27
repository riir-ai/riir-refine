# Issue 310 — Restoring the L4 miss control
**Status:** In progress. The Plan 510 replay aborts on a covered control.
**Claimed:** codex-96ab6d89ac6c@m3, 1798356465, expires 2026-12-29T07:27:45Z

- [ ] Replace covered vec_init_then_push and ptr_arg examples while retaining nine strict empty lookups.
- [ ] Verify both new lints with Clippy, replay twice and record the changed baseline in Bench 037.

Claude verdict 45d062a5 approved the fixture correction. The old control population cannot be used for a direct comparison.
