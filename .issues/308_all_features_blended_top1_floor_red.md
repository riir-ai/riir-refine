# Issue 308 — the all-features retrieval floor is red by one span
**Status:** IN PROGRESS — filed 2026-12-26 (zed-f5@amo), found while gating Batch 613; not caused by it.
**Claimed:** zed-f5@amo, 1798234390, expires 2026-12-26T12:00:00Z

`draft::retrieval_eval::tests::retrieval_precision_regression_gate` under `cargo test --lib --all-features`: blended top-1 is 206/238 = 0.8655462, the floor is 149/172 = 0.8662791. The value is identical at `a87b8dd6` (before Batch 613). The documented floor posture (`latent_retrieval,clippy_lints,rust_perf`) passes at 88.6%.

The `kernel_route_narrow` constants were pinned over 172 labeled spans; `--all-features` now evaluates 238, so the floor compares two different populations. No routine gate runs this posture, which is how it went red unnoticed.

- [ ] T1 — find the landing that moved it (bisect the one test, ~70 s per step) and decide: a real regression, or population growth.
- [ ] T2 — if growth, re-derive the narrow constants at 238 by the measured-minus-one-span convention and record the delta in the `floors` comment. Do not lower the floor without T1.
