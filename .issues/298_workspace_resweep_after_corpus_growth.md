# Issue 298: workspace re-sweep after the corpus growth — cargo refine fix over the contract repos

**Status:** OPEN — the fix-lane stores went cold before the December corpus growth; the sweep is unstarted. Owner ask 2026-12-20 ("the corpus grew so it should re-refine fix all over the repo").

**Claimed:** zed@amo (GLM 5.3 Flash), 1797898533, expires 2026-12-24T00:42:13+00:00
**Claim renewal:** zed@amo, 1797735710, expires 2026-12-22T03:01:50+00:00 — renewed UNEXPIRED 2026-12-22T00:45Z (holder above carries the model stamp; this base line holds the new epoch, sweep resume post-299-gate): the Issue 299 gate cleared (T2/T3 rollback test f530e515, parent guard 4c5347c0, amo job e9568cb4 passed, three pruner paths clean; 299 CLOSED 826f492a with pruner files verified restored). Sweep binary verified post-guard: cargo-refine 0.6.0 build 3f1dcbad2f14 (2026-12-21, contains f530e515). Box gate at booking: amo load 9.4/30 with 4 managed jobs live + disk 44 GB free (<100 GB floor, SDXC1TB unmounted) — the fix legs run under `--exclusive` (waits for quiet) with one repo's isolated target at a time torn down per repo; the dry leg is shared-class.

## The finding (evidence, measured 2026-12-20 on amo)

The corpus grew +~230 rules in December while no consumer repo's fix lane ran against it:

| evidence | value |
|---|---|
| corpus now | 2,392 rules (kernel 1,266 / rust_perf 723 / sec 175 / shader 28 / clippy + rest; `pins_manifest`) — rust_perf alone 717→723 in B558–B560 (2026-12-17..20) |
| last fix-lane touch per repo (`.refine/trajectories.kv` mtime) | riir-ai 2026-11-03 · riir-infer 2026-10-26 · riir-train 2026-10-27 · katgpt-rs 2026-10-28 · riir-rethink 2026-11-11 · the game runtime repository 2026-10-26 |
| score-bench (the self-eval, NOT a fix sweep) | ran 2026-12-19 ×3 (278 rows total) — proves the tool is healthy, not that consumers were swept |
| box state at filing | amo load 17.7/30, 3 managed jobs running + 4 queued + exclusive waiters — the sweep is gated on a QUIET window, not started under contention |

So: every rule landed since ~November (B4xx–B560, hundreds of rules) has never met the live repos. The fix rate the site shows (p50 96%) is the frozen 35-case bench, not workspace coverage.

## The ask

Re-run the fixer over the contract repos, heavy-first, and file residue where `fix` declines:

1. **Order:** riir-infer → riir-train → riir-ai → riir-rethink → katgpt-rs → the rest of `scripts/swept_repos.txt` (skip issues in the game editor and asset toolkit repositories unless katopz created them, per box posture. The game product lane generally has lower priority on amo).
2. **Per repo:** `cargo refine <paths>` (dry) first — read the fixable-% and the `[no corpus rule]` anchors — then `cargo refine fix <paths>` (compile-gated; `--verify-args "--features <set>"` for gated code). Never `--no-verify` on a claim of record.
3. **Commit policy:** each repo's own rule (riir-* = commit directly on develop, conventional prefix; a repo with a merge gate goes through its gate). Commit only your own hunks; `Session:` trailer per the staged-set law.
4. **Residue:** findings the fixer declines → the repo's own `.issues/` (or `--misses` queue output pasted into the repo's issue) with counts; `[no corpus rule]` families → the corpus-gap intake (`--corpus-gap`), which is the next batch's mining input.
5. **Perf-claim law:** any repo whose fix touches a hot path gets `cargo refine fix` BEFORE any benchmark claim is quoted (AGENTS golden rule) — the sweep doubles as the pre-bench hygiene pass for the repos it covers.
6. **Box gate:** run on a quiet amo (`agent-mail rig status` — no managed jobs, load < ~5, disk > 100 GB). One repo per lane; `CARGO_TARGET_DIR=/tmp/<repo>-refine-sweep` if the repo's own target is held by another lane.

## Non-goals

- No new rules are authored here — misses queue into the existing batch lane (the mining queue snapshot owns that).
- No re-pin of `score_history` — the bench fixture set is frozen; a sweep does not move it.

## Close condition

Every repo in the order above has a same-day fix commit (or a filed residue issue naming why zero findings applied), recorded in this file's T-table below; then the issue folds to HISTORY with the counts.

## Progress

- [x] riir-infer — dry + fix + residue — **LANDED 2026-12-22 ~16:4xZ**: retry `01a29e97-9005` preserved the edits via the in-mirror commit+branch (`5b51cd02`); transplanted as a fast-forward onto develop (develop was already at the pin `d8e4c63ddaad`) and **pushed (`5b51cd02`)**: 112 files +365/−326, kept 238 compile-gated edits (2 auto-reverted), fmt 105 files, deterministic with run 1. **Residue filed: riir-infer `.issues/1358` (commit `e772a68f`; renumbered 1357→1358 2026-12-22 — the number had been reused after its first holder, the swiglu teleport doc, closed+removed; citation weight 5-0 kept 1357 with that record)** — pre-existing 9-feature E0432 break in gpu bins `qwen38_cudarc_walk`/`qwen38_prefix_graph_probe` (verified pre-existing by reproducing at the pre-sweep pin in a clean worktree) blocking certification of the 71 cfg-gated kept edits; 40 secret-shaped literals; 9,689 allow-by-default skips census; oracle-quiet 144/238 credited; 1 traj-evidence write-once divergence refusal.** First attempt `01a29e92-27c1` exit 0 but its edits died with the mirror teardown (the process-bug lesson below).
- [x] riir-train — dry + fix + residue — **LANDED 2026-12-22 ~17:1xZ**: retry `01a29ea4-4f60` (7-sib mirror incl. riir-chain+riir-dapps) kept 69 files / 100 compile-gated edits (reverted 2), fmt 66, refine 800.8s over 1,735 files / 18,997 spans; branch `b88b47810` rebased onto the docs-782 tip (`e1800a859`) and **pushed as `06e8345ef`**. Certification: `cargo check -p riir-train-gpu --features edge_lora,sks_agreement_study` **PASS** (27.45s) → 6/7 gated edits certified; the 7th (dspine_distill_gen redundant_closure behind `not(macos)`) is a CUDA-posture disclosure. **Residue filed: riir-train `.issues/783` (commit `a1e76a082`) — 65 secret-shaped literals in 21 files, 18,311 allow-by-default skip census, oracle-quiet 55/100 credited, pre-existing riir-train-gpu --all-features break (same class as riir-infer i1358 item 1).** First booking `01a29e9b-ce9d` failed fail-closed on the optional `../../../` path-dep class (lesson below).
- [x] riir-ai — dry + fix + residue — **LANDED 2026-12-22 ~17:2xZ**: retry `01a29eb9-96b0` (9-sib mirror + riir-kat) kept 22 files / 33 compile-gated edits (9 auto-reverted incl. 2 whole-file rolls in engine integrity probes — the gate rollback working), fmt 22, 3,143 files / 30,533 spans, refine 354.3s; branch rebased onto the 1365/1368 docs tips in a detached rebase worktree and **pushed as `deeb04623`**. Certification complete — no uncertified cfg-gated edits (escalation verified the four game crates at --all-features). **Residue filed: riir-ai `.issues/1369` (commit `a5b95c314`) — 50 secret-shaped literals / 45 files, 17,793 allow-by-default skip census, oracle-quiet 17/33 credited, fixer-gap note (~199.6k heuristic citations vs 33 fixes).** First booking failed fail-closed on the mirror-depth rule (lesson in this file).
- [x] riir-rethink — dry + fix + residue — **LANDED 2026-12-22 ~17:2xZ**: leg 4 (`01a29eba-b56b`, 8-sib depth-rule mirror) kept 6 files / 10 compile-gated edits (reverted 2), fmt 3, 95 files / 971 spans, refine 29.5s; branch `5003e14` ff-merged onto develop (no drift) and **pushed (`5003e14`)**. Full certification — no cfg-gated uncertified class (escalation ran --all-features clean). **Residue filed: riir-rethink `.issues/075` (commit `51ddfbf`) — 26 secret-shaped literals / 9 files, 543 allow-by-default skip census, oracle-quiet 0/10 credited (all instrumentation-file edits), fixer-gap note (98% of heuristic citations unfixable-by-visitor — the known gap, not a sweep failure).**
- [x] katgpt-rs — dry + fix + residue — **LANDED 2026-12-22 ~17:2xZ**: leg 5 (`01a29eba-e011`, no-mirror worktree form) kept 93 files / 165 compile-gated edits (11 auto-reverted — the manual-fix list of record: tokenizer/compose_screen/bench_897/kv_radix/kimi_k3 redundant_closure+manual_map+useless_vec classes), fmt 93, 3,017 files / 28,010 spans, refine 278.8s; ff'd onto develop (carrying the in-flight upstream commit) and **pushed as `f679a668a`**. Certification complete — escalation verified 9 packages at --all-features, zero fell-backs. **Residue filed: katgpt-rs `.issues/1282` (commit `8279b4b98`) — 31 secret-shaped literals / 22 files, 17,500 allow-by-default skip census, oracle-quiet 84/165 credited, 11 reverts of record.** **ALL FIVE PRIMARY LEGS LANDED.**
- [x] remaining-chain leg 6 riir-game-sdk — **LANDED 2026-12-22 ~17:3xZ**: retry `01a29ec5-1bc9` (11 sibs) kept 7 files / 9 compile-gated edits (1 reverted), fmt 7; ff onto develop (no drift) **pushed as `f3c35d8`**; certification complete (escalation verified root+games-cluster at --all-features). **Residue filed: riir-game-sdk `.issues/070` (commit `91784ed`).** First booking failed on the e2e member's depth-3 dep (lesson above).
- [x] remaining-chain leg 7 riir-neuron-db — **LANDED 2026-12-22 ~17:3xZ**: retry `01a29ecc-1a17` (9 sibs) kept 1 file / 1 compile-gated edit (13 auto-reverted — the strictest gate read of the sweep), fmt 1; ff **pushed as `ac4c92a`**; certification complete. **Residue filed: riir-neuron-db `.issues/654` (commit `882519e`).** First booking failed on the cli crate's non-optional depth-3 riir-auth dep (lesson above).
- [ ] remaining `swept_repos.txt` repos — dry + fix + residue — **chain in progress: leg 8 riir-chain BOOKED `01a29ecf-1673` (9-sib cascade mirror incl. post-sweep ndb `ac4c92aef204`). Remaining after: riir-dapps, riir-auth, riir-kat, riir-refine (self), katgpt-web, riir-armageddon, riir-burner, riir-dao, riir-deployer, riir-mmorpg-examples, riir-viewbridge (game-editor/toolkit skips per box posture; retired repos skipped).**
