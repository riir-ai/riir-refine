# 305 — track the three pre-existing all-features clippy reds

**Status:** OPEN — filed by the Batch 601 authoring lane (the landing verdict's condition: "file or cite an issue for them").
**Claimed:** zed-amo-i305-clippy@amo, 1798039284, expires 2026-12-25T15:21:24Z

- [ ] T1 fix `collapsible_if` ×2 in `src/domains/sec/proposers/secret_file_create.rs:172` + `src/domains/unbounded_read.rs:785` (the `if` inside the outer `match` arm collapses; mechanical).
- [ ] T2 fix the third red (the doc-quote line without `>` marker class in `tests_06.rs:845` — the batch478 doc-comment continuation; a `>` prefix or reflow).
- [ ] T3 after both: `cargo clippy --all-targets --all-features -- -D warnings` exits 0; note the fix commit here and remove the file (the resolved-issue hygiene rule).

## Evidence (measured 2026-12-23, the Batch 601 lane)

- `cargo clippy --all-targets --all-features -- -D warnings` → 7 errors, of which 5 were this batch's own doc-markdown lints (fixed in the batch); the residual 3 at HEAD `9d98d539` (verified by `git stash` + re-run at HEAD, count 3):
  - `collapsible_if` — `src/domains/sec/proposers/secret_file_create.rs:172:21`
  - `collapsible_if` — `src/domains/sec/proposers/unbounded_read.rs:785:17`
  - `doc quote line without '>' marker` — `src/domains/rust_perf/corpus/tests/tests_06.rs:845` (the batch478-r1 GOAT-cell doc comment, landed `70a27929`)
- Not load-bearing: every standing gate posture (default / no-default / rust_perf / rust_perf_bench clippy; lib tests) is green; the all-features clippy posture is the only red, and `rust.yml`'s Layer 5a runs it only on main pushes (the develop-work convention is the local run).
- Fix path: mechanical clippy findings → `cargo refine fix` first (the rulewright's own lane) per the standing lint-fixing law; the doc-quote is a one-line reflow.

Session: zed-amo-i595-author@amo, epoch 1798033606.
