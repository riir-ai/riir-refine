# Plan 682 — Constant emptiness and redundant patterns
**Status:** CLOSED, review only 2027-01-02. Bench 094 merged histogram, four reports per key.
**Lease closed:** codex-84382924d5c3@amo, 1798841373, was expires 2027-01-03T22:09:33Z

- [x] Replay const_is_empty and redundant_pattern on the pinned driver.
- [x] Compare suggested edits and record eligibility.

Probe `e23206ab`, amo job `fde40258`, Clippy 0.1.99 b940084d7e.
Run `RUSTUP_TOOLCHAIN=1.99.0 uv run --offline --no-project python -B scripts/plan682_const_pattern_probe.py`.
These are independent examples for the merged 094_t05 histogram.

- `const_is_empty` reported only the literal condition, with no edit.
  Both named strings, the assertion and the effectful trait were silent.
  A name-only rewrite risks removing the trait's observable print.
- `redundant_pattern` offered three MachineApplicable edits. Each
  preserved the binding mode (value, ref, mut) and printed `ok`.
  This sample does not establish safety for comments, macros or complex
  patterns. Restrict any future trial to exact diagnostic spans.
