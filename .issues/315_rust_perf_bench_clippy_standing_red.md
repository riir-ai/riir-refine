# Issue 315 — rust_perf_bench clippy posture carries a standing pre-existing red (the disclosed-red class)

**Status:** Open — the third consecutive batch disclosure of the same red; this issue names it once so the disclosure stops being per-batch prose.
**Claimed:** zed-e9225d24@4090, 1798536737, expires 2026-12-31T08:12:17Z

## The finding

`cargo clippy --all-targets --features rust_perf_bench -- -D warnings` reds at HEAD with **72 errors** (the Batch-626a disclosure said 73 — the 73rd line was the summary line, the count is 72), all in `src/domains/rust_perf/corpus/tests/tests_06.rs` lines ~8915–9282 (the Batch-632-era shipped-code-gate test fns region), cast-lint class (`cast_possible_wrap`, `cast_precision_loss`, `cast_possible_truncation`, `cast_sign_loss`, plus a few `explicit_iter_loop`). None are in any batch's own corpus/fixture files — the red is PRE-EXISTING at the landing HEADs of Batches 626a (disclosed 2026-12-29), 627 (implicit), and 633 (disclosed in this batch's verdict round 1; the reviewer confirmed pre-existing by line range).

## The three disclosures on record

- **Batch 626a** (2026-12-29): "clippy default + no-default -D clean (rust_perf_bench pre-existing red at HEAD, 73 errors, none in the batch's files — disclosed)".
- **Batch 627** (2026-12-29): the landing row's gate list ran default + no-default only.
- **Batch 633** (2026-12-29): verdict session `b8923164` r1 confirmed the red pre-existing ("The errors sit at lines 8915-9282, and this diff only appends after 9668") and its reviewer counted 72, not 73.

## The ask

Either (a) fix the ~72 cast lints in the named region (mechanical — `#[allow]` with the region's reason, or the casts made explicit), then re-pin the three-batch disclosure chain here and remove the red; or (b) pin the red as ACCEPTED-with-reason in the deny/lint posture for this feature combo so future batch gates stop tri-disclosing it. Owner-lane call between (a) and (b) is NOT required — (a) is the default; file a counter-issue only if the region is deliberately cast-heavy (generated benches).

## Non-goals

- No perf/bench behavior change — the lints are in TEST code under a non-default feature.
- The default + no-default clippy postures stay CLEAN (verified every batch).
