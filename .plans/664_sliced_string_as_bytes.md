# Plan 664 — Screen sliced_string_as_bytes on Clippy 0.1.99
**Status:** CLOSED 2026-12-30 — review only. The suggested prefix edit skips the character boundary check.
**Lease closed:** codex-6e3286864397@amo, 1798625859, expires 2026-12-31T10:17:00Z

- [x] Reconcile Bench 094 wave 5 against the current corpus and local spans.
- [x] Replay actual suggestions for valid and split UTF-8 ranges.
- [x] Record admission verdict and close the lease.

Claim `6e28109e`. Bench 094 wave 5 (`094_t05`) lists seven warnings
in one crate. The 662_t01 local spans contain zero hits. No existing
corpus entry or earlier screen names this lint.

Run `uv run --no-project scripts/plan664_slice_probe.py` from the repo root.
Clippy 0.1.99 (b940084d7e) suggested `&s.as_bytes()[..n]` for
`s[..n].as_bytes()` with applicability `MaybeIncorrect`. The probe compiled
and ran both forms on 19 input pairs. All nine valid boundaries returned
identical bytes. Both forms panicked on the four out-of-range offsets.
Only the original panicked on the six interior offsets across é, ก and 🦀.
For example, at byte 1 of é the edit returns the single byte 0xc3.

These synthetic inputs establish a counterexample to automatic rewriting.
They do not establish whether any of the seven ecosystem sites can split
a character. Keep the edit out of the automatic fixer.
