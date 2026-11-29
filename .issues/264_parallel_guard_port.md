# Issue 264 — parallel guard port (plan-663 fleet rollout)

**Status:** OPEN — unclaimed (fleet rollout; read the ported siblings before starting)
**Claimed:** zed@m3, 1795933616, expires 2026-12-01T06:26:56+00:00

riir-ai plan 663 (`.plans/663_parallel_guard_driver.md`) ported seal-remake's
parallel guard-lane shape (sprint!023_guard_serial; measured 3429 s parallel
vs ~3 h serial on the same gate shape): the serial
`scripts/ci_feature_guard.sh` grows `--layers <ids>` selection (VALID_LAYERS
+ `if want_layer "<id>"` wrappers on every layer block + per-layer `⏱` lines
+ `SELECTED PASS COMPLETE` + the `GUARD REDS:` exit trap — fail-fast law
unchanged), and `scripts/guard_parallel.sh` drives N concurrent lanes (each
`CARGO_TARGET_DIR=<own dir> ci_feature_guard.sh --layers <group>`, APFS-CoW
warm-base clones, lane teardown at close) with any wall-clock rows running
ALONE afterwards. Landed so far: riir-ai `9d3b6e2d1` · riir-chain
`1a545d00` · riir-kat `ae1f4d5` — those commits are the template (guard
wrapper + driver + AGENTS.md routing row, three files per repo).
Owner ask 2026-11-29: "do it parallel all shit" — the whole fleet.

## Shape notes (this repo)

Guard carries 14 `=== Layer <id>:` banners (the 9 CI layers plus sub-rows) — the riir-ai transformer shape applies nearly verbatim. CHECK for cross-layer file dependencies before wrapping (the riir-kat 5c→5d RUNLOG precedent); layer 5c's 7200 s is a WEDGE BUDGET (timeout), not a wall-clock bar — not exclusive. The AGENTS-documented wide-posture verification already routes off-box via `agent-mail rig run`; this port is the LOCAL lane's speedup.

## Tasks

- [ ] read the landed siblings' diffs first (three files each: guard wrapper, driver, AGENTS.md routing row)
- [ ] port the machinery (the banner regex varies per repo — keep every banner byte-identical; the label-uniqueness checks stay untouched)
- [ ] port the driver (EXCLUSIVE_LAYERS empty until a wall-clock census finds rows; GROUPING-LAW comment for any cross-layer file dependency — the riir-kat 5c→5d RUNLOG precedent; sibling barrier + 20 GiB floor + teardown ride the template)
- [ ] validate cheap (bash -n; `--layers <one text-only layer>` + refusals rc 2; driver --dry-run coverage cross-check; one-lane end-to-end) — the first full-gate balance run belongs on a quiet box; rebalance DEFAULT_GROUPS from the ⏱ table it prints
- [ ] AGENTS.md routing row (fleet wording is in the siblings)

## Expected gain

HIGH — the local guard runs the corpus suites; the biggest local landing wall after riir-ai.
