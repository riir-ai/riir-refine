# Issue 302: residue from the i298 self-sweep (leg 16: this repo)

**Status:** OPEN — filed by the riir-refine Issue 298 sweep lane (zed-ae65d0fa@amo, 2026-12-22).

**Claimed:** zed-ae65d0fa@amo, 1797994500, expires 2026-12-29T00:00:00+00:00

## Sweep receipt

Leg 16 (the final leg) ran `cargo refine .` + `cargo refine fix .` over THIS repo at `14b509a0f243` in an agent-mail mirror worktree (14-sib closure), binary `cargo-refine 0.6.0 build 3f1dcbad2f14` (auto-oracle demoted). **Landed as `a5e15db2` on origin/develop (rebased onto `87aa8e90`): 453 files, +4,736/−4,677 — the sweep's largest landing** (the rulewright's own source finally met its own December corpus growth). Deterministic: the first run produced the identical census and was lost to a booking-command pathspec bug (recorded in `.issues/298`); the retry reproduced byte-identically. fmt 359 files, 85 pre-existing-drift skips, 9 CRLF skips. Certification: all 3,970 kept edits compile-gated at the default posture; no cfg-gated uncertified class. refine 248.1s.

## Residue items

1. **1,536 secret-shaped literal(s) in 357 files** — **by far the sweep's largest secret census** (expected: the corpus IS hex constants — rule ids, blake3 digests, pinned fixtures; +710 digest-pins already adjudicated benign and suppressed). The 826 NON-suppressed literals deserve one explicit pass to confirm they're all test constants/digests, not real credentials: `cargo refine scan`.
2. **1,372 allow-by-default clippy-lane edits skipped** (per-lint census in the sweep log `/Users/katopz/.agent-mail/jobs/logs/01a29eee-06e4-7cd0-a563-1435773289be.log` — needless_raw_string_hashes×250, use_self×326, uninlined_format_args×109, doc_markdown×429, …). Recorded; `--groups` opts in.
3. **oracle-quiet disclosure (report-only):** 3,141/3,970 applied edits oracle-file-edit shaped (the corpus fixtures + tests dominate); credited_nonhack = 829/3,970, Noeri cross-check 829.0000. The 453-file landing's assembly gates (pins_manifest, score-bench, corpus test counts) are the repo's own standing gates — the sheriff-tier runs them on develop as usual.
4. **Fixer-gap note (report-only):** ~84,243 heuristic citations vs 3,970 compiled fixes (30% fixed) — the known heuristic-vs-visitor gap, largest absolute gap of the sweep; `cargo refine --misses` is the queue.
5. **Post-landing gate note:** this landing touches 453 source files in the tool's own repo — the standing gates (pins_manifest `--write` NOT needed: no corpus change; score-bench is append-only and will pick the new build up on the next run; the release-set binary rebuild is owed before any new `cargo refine` binary claim: `scripts/manual_release.sh` posture). The rebuild is the landing's own residue.

**Lease closed:** zed-ae65d0fa@amo, epoch 1797994500, was expires 2026-12-29T00:00:00+00:00 — items 1–5 recorded (item 5 the actionable half for the repo's own lane); the sweep lane's residue duty is discharged by this filing.
