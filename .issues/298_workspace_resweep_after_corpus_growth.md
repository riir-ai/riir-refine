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

- [ ] riir-infer — dry + fix + residue — job `01a29180-7406` CANCELLED before start (2026-12-20 ~04:20Z): **sweep GATED on Issue 299 T2+T3** — the fix lane writes into path-dep siblings (`../katgpt-rs` live) and its compile gate did not revert them; re-queue only after the scope guard lands + cargo-refine reinstalled, and still run under `--mirror katgpt-rs@<sha>` as belt-and-braces. **GATE CLEARED 2026-12-22T00:12Z (299 holder codex-315fca73c257@m3): T2/T3 rollback f530e515 + guard 4c5347c0 + amo job e9568cb4 PASS — sweep RESUMING under the same `--mirror katgpt-rs@<sha>` belt-and-braces.** **RESUMED 2026-12-22T16:2xZ (zed-ae65d0fa@amo, this lane):** sweep-wide decisions recorded here — (a) the sweep runs in agent-mail mirror worktrees pinned at **origin/develop** shas, not local HEADs (local clones behind: riir-infer 1 / riir-train 1 / katgpt-rs 3; the dirty 3/30 files are live siblings' WIP, excluded by construction); pins of record: riir-infer `d94afbb884db` · riir-train `ee9ff1788589` · riir-ai `fa6139c70ae1` · riir-rethink `aa1986a257c2` · katgpt-rs `b9ced97a5767`; (b) `RIIR_REFINE_AUTO_ORACLE=0` inside the jobs (a cold workspace clippy per repo adds hours of exclusive time; anchors don't gate the fix lane's visitor edits — the preview census stands in for them); (c) landing = transplant the mirror diff onto the real repo (ff develop → origin/develop → the mirror's fix commit), push, then tear the mirror root down; (d) binary `cargo-refine 0.6.0 build 3f1dcbad2f14` release set complete (fix-verify ✓, coverage_gap_event ✗ → [no corpus rule] families go into the residue issue from the dry output). **riir-infer dry preview (local clone, 1 behind origin/develop — directional read only): 922 files · 9,958 spans · clippy 29,872 / perf 29,871 / kernel 11,229 / ane 1,014 / sec 40 / dist 13 · ~26% fixable · 1 oracle-anchored / 1 corpus-covered / 0 no-corpus-rule · 40 secret-shaped literals in 11 files (suggest-only → residue report).** **Fix leg 1/5 BOOKED: amo job `01a29e92-27c1` (exclusive, pinned; `--worktree riir-infer@d94afbb884db --mirror katgpt-rs@b9ced97a5767`; dry then fix in one job; est 2h/timeout 3h; notify this inbox; backstop wake armed 19:05Z).** **LEG 1 RESULT 16:28Z: exit 0 in 3m43s — dry ~41% fixable (mirror run), fix 240 edits / 114 files → kept 238 edits / 112 files (+365/−326), reverted 2 (hashmap-with-capacity `laya/config.rs:107`, bool_assert_comparison `tests/i1221_t3a_spectra_gates.rs:341` — the compile-gate rollback WORKED), 19 scoped cargo checks + 2 skipped clean packages, cfg-gate escalation verified root+dist+laya at --all-features, riir-infer-gpu --all-features baseline PRE-EXISTING broken → 71 kept cfg-gated edits uncertified (named re-run in the log line 1171), 31 clippy-lane edits correctly skipped (allow-by-default at crate level), 40 secret-shaped literals (→ residue), 1 traj-evidence write-once divergence refusal (store-level, non-blocking).** **⚠ PROCESS BUG FOUND + FIXED: agent-mail tears the mirror worktree down at job close — the 238 kept edits died with the tree (no artifacts preserved); leg 1 RETRY `01a29e97-9005` booked 16:3xZ at the REFRESHED pin `riir-infer@d8e4c63ddaad` (one docs-only commit landed since) with the preservation step added: the job now `git add -u && git commit && git branch -f i298/riir-infer-sweep` INSIDE the mirror at job end — the branch ref lives in the shared object store and survives teardown. All later legs carry the same step.**
- [ ] riir-train — dry + fix + residue
- [ ] riir-ai — dry + fix + residue
- [ ] riir-rethink — dry + fix + residue
- [ ] katgpt-rs — dry + fix + residue
- [ ] remaining `swept_repos.txt` repos — dry + fix + residue
