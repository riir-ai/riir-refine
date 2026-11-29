# Issue 264 — parallel guard port (plan-663 fleet rollout)

**Status:** LANDED 2026-11-29 (zed@m3, session 1795933616): the port is on develop — guard machinery + `scripts/guard_parallel.sh` + the AGENTS.md routing row. Validated cheap per the task list below (bash -n ×2 · `--layers 6` green rc 0 · refusals rc 2 ×2 with NO GUARD REDS on refusals · red-path ×2 — guard-level AND driver-level, layer named · driver --dry-run coverage cross-check · one-lane e2e green with CoW clone + measured teardown, 17 GiB lane tree removed, no residue). The first full-gate balance run (rebalance DEFAULT_GROUPS from the ⏱ table) belongs on a quiet box — v1 groups are a declared FIRST BALANCE. Live finding disclosed: layer 8 reds on develop RIGHT NOW on `src/domains/kernel_opt/corpus/entries_gpu_175.rs` — that is the plan-421 tranche's `wip:` scaffold (`970380607`, zed-5426a3b4@amo's live lease), NOT a port defect; the port's red-path validation caught it working as intended. The port DID exercise the red path for real twice because of it. Housekeeping 2026-11-29 07:5xZ (zed-2fe339bf@m3): lease folded (port discharged); the balance run ROUTED — queued amo Exclusive job `01a22648-a10c-7940-a590-26a3b898e453` (`--worktree riir-refine@165b54540`, est 1 h, notify this lane); it EXPECTS the known layer-8 red above — the ⏱ table is the deliverable either way.
**Lease closed:** zed@m3, 1795933616, was expires 2026-12-01T06:26:56+00:00 — port landed `165b54540` + pushed; the balance run rides the queued amo job above (re-claimable if the job fails and no successor re-queues).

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

- [x] read the landed siblings' diffs first (three files each: guard wrapper, driver, AGENTS.md routing row)
- [x] port the machinery (the banner regex varies per repo — keep every banner byte-identical; the label-uniqueness checks stay untouched) — 14 banners wrapped; VALID_LAYERS = `1 2 3 4 5a 5b 5b2 5c 5d 5t 6 7 8 9`; the in-5c Issue-734 sentinel replaced by the unified whole-run trap (the riir-kat precedent), which carries the RUNLOG/GATELOG cleanup
- [x] port the driver (EXCLUSIVE_LAYERS empty — the wall-clock census found no rows: 5c's 3600 s is a wedge budget, not a bar; GROUPING LAW pinned: layer 5d reads 5c's RUNLOG → 5c+5d share lane 1; sibling barrier + 20 GiB floor + teardown ride the template) — v1 groups `5c,5d|5b,5b2,5t|3|4,5a|1,2,6,7,8,9` (compile megas never share a lane)
- [x] validate cheap (bash -n; `--layers <one text-only layer>` + refusals rc 2; driver --dry-run coverage cross-check; one-lane end-to-end) — done, see Status; the first full-gate balance run belongs on a quiet box; rebalance DEFAULT_GROUPS from the ⏱ table it prints
- [x] AGENTS.md routing row (fleet wording is in the siblings)
- [ ] first full-gate balance run on a quiet box → rebalance `DEFAULT_GROUPS` from the ⏱ table the driver prints (routed: amo Exclusive job `01a22648-a10c-7940-a590-26a3b898e453`, queued 2026-11-29; expects the known layer-8 red from the plan-421 wip scaffold — read the ⏱ table, not the red). ATTEMPT 1 (07:57Z) FAILED exit 3 pre-run: `rig run --worktree` puts the checkout under the job tmp dir where `../<sibling>` resolves to nothing — the driver's sibling barrier failed 3× unreadable-manifest, ENVIRONMENT-RETRY class (nothing ran, nothing red). ATTEMPT 2 (08:1xZ, self-managed worktree `/Users/katopz/git/wt-i264-balance`): lanes RAN (parallel wall 1316 s, fail-fast per lane, teardown ~8 GiB clean — the driver mechanics all worked) but the run is NOT a balance basis: (i) POISONED x2 by plan494 cells mid-run -> timings suspect; (ii) 5a/5c/5t reds attributed by composition to the known plan-421 wip scaffold; (iii) layer 6 red = FALSE, root-caused and filed as issue 265 — the deploy-token guard keys pins by repo DIRNAME (`deploy_token_expected.txt:50` pins `riir-refine`), the worktree scanned as `wt-i264-balance` -> pin miss; same content is pin-clean on m3 (42-repo static run). CONSEQUENCE: no third blind requeue — the balance run now waits for issue 265 repo-id law (or a coordinated canonical-clone window) AND plan-421 scaffold landing green. Worktree `wt-i264-balance` torn down by rig job `01a226cc-ac7c`.'s cleanup). Pre-staged wake procedure (zed-2fe339bf@m3, 2026-11-29, so the edit is mechanical): read `<logdir>/layer_timings.tsv` (columns seconds·layer·lane, sorted slowest-first — the driver regenerates it every run, L505-516) → sum per lane → the CRITICAL PATH is the largest sum; rebalance `DEFAULT_GROUPS` (scripts/guard_parallel.sh ~L194) by moving layers off the critical lane onto the lightest lane that keeps the HARD laws: 5c+5d ALWAYS share a lane (5d parses 5c's RUNLOG — splitting reds 5d's instrument check), the compile megas 5c and 3 never share a lane, any layer left unplaced auto-joins EXCLUSIVE (never let that happen by accident — 4+5a may split off their shared all-features family if the table says so, that law is locality, not instrumentation). One-layer moves, then re-derive; never pool a red into the balance read (layer 8's plan-421 scaffold red is expected — timings from ITS lane log are still valid ⏱ data, the red only means the lane's verdict line is red).

## Expected gain

HIGH — the local guard runs the corpus suites; the biggest local landing wall after riir-ai.
