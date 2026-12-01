# Issue 267 — layer 5c is the whole guard wall: the all-features test sweep runs the retrieval probes unoptimized

**Status:** OPEN — filed 2026-12-01 (katgpt-rs-db@amo) from issue 264's balance read (264 closed in the same commit). Unclaimed; routed to the riir-refine guard lane (whoever next touches `scripts/ci_feature_guard.sh` 5c or the `draft::` probes).
**Claimed:** katgpt-rs-db@amo, 1796084484, expires 2026-12-03T00:21:24Z
**Repos:** [refine]

## Measured (amo, guard_parallel attempt 4, origin/develop 4faa2387 + the 557dec7e reds fix)

guard_parallel's lane 1 (5c+5d) ran ≥ 2985 s and was still inside 5c when it aborted (a since-fixed red); every other lane finished in ≤ 346 s. 5c is one `cargo test --features <all minus net pins> --tests` in the DEBUG test profile:

| target | wall |
|---|---|
| lib unittests (5415 tests) | 1307 s |
| `tests/differential_anchor_ab.rs` (4 tests) | 1393 s — `g1_lambda_sweep_per_weight` alone (7 λ × 3 weights = 21 full evals) |
| the other ~80 binaries | ≈ 1–3 min together |

Per-test, each run alone (debug, 5c feature set, amo): `span_source_defaults_delegate_to_the_fixture_set` 1264 s (six full probes to pin a one-line delegation) · `t1_headroom_across_rerank_modes` 625 s · `t1_headroom_probe_is_deterministic` 420 s · `t1_headroom_decomposition_report` 418 s · `t0_oracle_depth_census_report` 231 s · `t1_headroom_probe_report` 216 s · `eval_report_is_deterministic` 93 s · `rerank_sweep_report` 63 s · `retrieval_sweep_report` not timed alone. One full headroom probe ≈ 210 s.

`sample` of a running probe: the time is debug-build overhead in riir-refine's own code — `ub_checks` precondition checks, unfused iterator adapters (`zip`/`map_fold`), `draft::retriever::cosine`, `sort_unstable_by` in `RuleRetriever::retrieve_for_scoring_into` — not a dependency and not I/O.

## Tasks

- [x] **DONE 2026-12-01 (this commit):** `differential_anchor_ab` 1393 s → 49 s (3 G3/flip tests run, the sweep ignored with its cost + the run command). `g1_lambda_sweep_per_weight`: a measurement sweep (its asserts are finiteness + the selector's own grid property; the gates are the two G3 tests) — `#[ignore = "<cost> measurement sweep — run --ignored --release"]` per the guard's 5c rule (Bench 055). −1393 s.
- [x] **DONE 2026-12-01 (this commit):** the headroom module 13 tests (+1 ignored) in 244 s (was: the slowest test alone 1264 s; 14 full probes for 5 distinct inputs). `decompose_from` extracted (the decomposition's pure half); the T1 tests read a per-binary probe set computed CONCURRENTLY on first access (one scoped thread per probe — a lazy per-cell cache measured 684 s because tests chain their reads); delegation + determinism stay pinned by the no-arg run vs the independently computed explicit-span run, the decomposition delegation via `decompose_from` over both pairs. Measured at the 5c posture, debug, amo. `span_source_defaults_delegate_to_the_fixture_set`: pin the delegation at ≤ 1 probe (or reuse the determinism test's runs) — six full probes for a one-line body is the single largest lib cost.
- [ ] Decide the profile lever with a measured A/B: `[profile.test]` / per-package `opt-level = 1` (or `debug-assertions = false` for the probe crate paths) vs today — compile delta vs run delta on the 5c lane; the `*_report`/`*_sweep_report` probe tests are the other candidates for `#[ignore]` if they assert nothing beyond their own arithmetic.
- [ ] Re-run guard_parallel on a quiet box and re-read the ⏱ table; only then revisit `DEFAULT_GROUPS`.
