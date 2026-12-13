# Bench 183 — i274 T2/T4: the 60-cell subagent rebuild run (description-fidelity via fresh agent sessions)

**Status:** COMPLETE — T2 60/60 cells + T3 report (EXECUTED ON M3; the amo cell bb49f278 superseded: worktree-setup refusal — undeclared katgpt-rs sibling) + T4 verdict INCONCLUSIVE per the pre-registered bars; report of record `.benchmarks/184_i274_t3_report.txt`, verdict record `.benchmarks/184_i274_subagent_rebuild_arm_run.md` §T4; issue 274 closed at `0cc35cf1`.
**Lease closed:** zed-847d9f5a@m3, 1796946759, was expires 2026-12-12T23:59:00+00:00 — scope DISCHARGED (T2 60/60 + the T3/T4 legs ticked below; issue 274 closed 0cc35cf1); the close-out left this line unfolded — folded by the 2026-12-13 lease sweep (zed-56986486@m3).

Issue 274's T2 lane executed in full: all 60 prompt cells (description arm 00–29, control arm 00–29) spawned through fresh zero-tool-instructed `spawn_agent` subagent sessions and persisted verbatim. This record is the T4 artifact shell; the paired Δ table + verdict join when T3's report lands (same lease).

## Pre-registration (pinned BEFORE the run — issue 274's bars, unchanged)

- **kill** Δ < 10 points (the audit's own ranked-verdict floor) ⇒ the subagent arm FAILS;
- **pass** Δ ≥ 10 + sign-test p ≤ 0.10 ⇒ the subagent arm is a sanctioned no-credential alternative;
- **UNDECIDED > 20%** (per the verdict ranking's UNDECIDED-shape rows) ⇒ INCONCLUSIVE, never folded.
- The committed prompt manifest `assets/rule_rebuild_audit/prompts_manifest_v1.json` (ae28d6b26) IS the pre-registration surface: 60 digests, the spawn config verbatim.

## Run identity

| field | value |
|---|---|
| orchestrator | zed-847d9f5a@m3 (the spawned-for carrier thread; claim epoch 1796946759) |
| model | GLM/glm-5.3-flash (spawn_agent native subagent, inherited from the orchestrating thread; the manifest's model_id matches) |
| spawn posture | zero-repo-access: prompt bytes verbatim + `ANSWER FROM THIS MESSAGE ALONE — no file reads, no search, no tool use; reply with the answer text only.` — no tools, neutral working directory, no project instructions (the manifest's spawn_config, held per cell) |
| tool-use evidence | none observed in any of the 60 replies (the voiding condition never fired) |
| prompt digests | all 60 blake3-verified against the committed manifest before spawning (60/60 match) |
| reply persistence | RAW final message verbatim → `/tmp/i274-redraft/{description,control}/<idx:02>.reply` BEFORE any extraction; heredoc transport may add one trailing newline (disclosed) |
| wall window | 2026-12-10T23:57:35Z (desc 00) → 2026-12-11T01:0xZ (desc 29); per-cell `wall_utc` in the ledger |
| run state | `/tmp/i274-redraft/{ledger.json,STATE.md}` (mirrored to amo for the T3 cell) |
| fresh-session law | one NEW session per cell, no reuse — 60 distinct session ids in the ledger |

## The 60 cells

Per-cell: prompt digest (manifest), reply digest (ledger, blake3 12-hex), session id, wall time. Full machine table in `/tmp/i274-redraft/ledger.json` (the record of record; this doc does not duplicate it).

| arm | cells | rule indices |
|---|---|---|
| description | 30 | 00–29 (00–13 prior session zed-847d9f5a@m3 continuation, 14–29 this session) |
| control | 30 | 00–29 (00–12 prior session, 13–29 this session) |

Notable honest answers (audit data points, persisted as replied): control 28 (`moe-group-selection-fused-into-topk`) returned a degenerate identity-copy with no grouping logic; description 25 (`verify-fold-gqa-repeats-into-row-axis-tile-fill`) read `gemm_batches_folded` as `broadcast * kv_heads` where control 25 read `batch * kv_heads * tiles_per_gemm(l * repeats)` — the Δ scoring adjudicates, never pre-judged here.

## T3 scoring cell (in flight)

- job: `01a262c9-c918-73d1-92de-1f70bb49f278` on amo, Shared lane, key `i274-t3`, est 60m, timeout 2h
- worktree: `riir-refine@ae28d6b26` (the T1 landing sha — the corpus state the prompt manifest was emitted over; the honest pairing)
- build: `cargo build --release --features rule_rebuild_audit,latent_retrieval --bin cargo-refine` (the bin's required-features law: latent_retrieval named explicitly)
- run: `./target/release/cargo-refine --rule-rebuild-audit --rule-rebuild-writer files --rule-rebuild-redraft-dir /tmp/i274-redraft` (report-only, exit 0)
- output: `/tmp/i274-redraft/t3_report.txt` (on amo; copied here at T4 close)

## What this record still owes

- [x] the T3 AuditReport's per-rule rows + per-domain rates + paired Δ table — **EXECUTED ON M3** (the amo cell bb49f278 was superseded: worktree-setup refusal + the local first attempt held only a shell error); report of record: `.benchmarks/184_i274_t3_report.txt` — scoreable 30/30 · desc 0/30 MATCH · ctrl 10/30 MATCH · Δ −33.3 · UNDECIDED-shape 20/12 · UNDECIDED-signature 5/3 · fence-refusals 1/0
- [x] the verdict against the pre-registered bars above — **INCONCLUSIVE** (UNDECIDED >20% both arms: desc 86.7% / ctrl 50.0%; the pooled kill line recorded beneath with the structural-convergence diagnosis) — `.benchmarks/184_i274_subagent_rebuild_arm_run.md` §T4
- [x] the issue-274 close-out (T3/T4 rows ticked, lease folded, issue file removed, HISTORY.md row) — closed at `0cc35cf1`
