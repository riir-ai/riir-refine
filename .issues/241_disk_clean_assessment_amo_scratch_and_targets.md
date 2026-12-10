# Issue 241: disk-clean assessment — amo scratch + target survey (2026-11-17)
**Status:** OPEN — standing disk-clean assessment record (one dated pass per section, newest first). Last pass 2026-12-10 (the FIRST on the 4090 box): tripwire ARMED at pass start (E: 58G < 100G, the box queued to host att2 attempt-3 est 6h), ~118G + ~76G SAFE-class executed autonomously (58 → 315G avail across the two batches) — details below; the E:\-side whale rows are now the standing list-only set for this box.

## 2026-12-10 first 4090-box pass (zed idle-lane, Windows, ~11:0x +07) — tripwire ARMED (E: 58G free < 100G); two SAFE batches, 58 → 315G avail

- **Trigger:** E: 97% (58G free) at session start, and the 4090's queue holds **att2 attempt-3 (6d688e15, EXCLUSIVE est 6h)** behind the live i720-R1 gate — disk headroom owed before that window. A sibling lane's concurrent cleanup (~63G, incl. the `E:\tmp\i712g1` target observed mid-vanish between scans) shared the delta; the measured deletions below are this pass's own.
- **Batch 1 — `E:\tmp` + misc (~45G du, the closed-plan per-target twins, all dir-mtime ≥ 8 days, none touched today per the today-guard):** `x86matrix_20261129b` 10.8G (run-dated matrix scratch, regenerates by rerunning the matrix) · `riirai_i1276` 8.3G (riir-ai 1276 LANDED COMPLETE 12-02) · `i1263-r2` 8.9G (riir-infer 1263/1264 closed 12-02) · `npc488` 6.7G (14-day eval scratch) · `cargo-tmp/i697g3` 5.1G (stale local staging; the i697 lane runs on amo with its own tmp) · `i697plan` 1.8G · `plan515_s2` 1.0G · `i1241access` 0.9G (1241 closed 12-09) · the stale repo-named twins `katgpt-rs`/`riir-ai`/`riir-infer`/`riir-chain`/`riir-neuron-db` ~1.1G · `i723tgt`/`zed084_tgt` 0.3G.
- **Batch 2 — git-side (~27G du, today-guard automated, all OK):** `zed/target` 12.9G (skill-classified deletable cache; ⚠ next Zed build here = ~1h cold rebuild) · the four `.runs/target-{bench,release,cuda,v2cpu}` build twins (Aug–Sep, inside the 29G `.runs`) · `.venv-p344` 4.4G (ancient plan's venv, uv-regenerable) · `riir-reflex/.cache` 2.2G + `target-cuda-w2` 0.5G · `target/debug/incremental` ×3 = 7.0G (riir-ai 2.6 + riir-infer 3.1 + katgpt-rs 1.3 — **`riir-train/target/debug/incremental` 10.6G deliberately GATED: att2 attempt-3's warm target; deletable after the attempt completes**).
- **Executed-off-limits (verified active):** `E:\qwen4-pack` 29.3G + `E:\qwen4-venv` 4.7G (mtime TODAY 05:00–05:17 — an active lane), all `E:\tmp\i678_t9_*`/`p678_t9_*` (att2's own dirs, today), `E:\tmp\i470gate*` (the sibling 470 rerun lane, today), `E:\tmp\i735-*` (the live 735 lane), `E:\git\riir-train-wt-i720r1` (the RUNNING gate's worktree), `wt727`/`wt-i1259_a1v2` (live/unknown leases), `E:\git\riir-train/target` (att2-warm).
- **LIST-ONLY whales (E:-side, owner/lane adjudication — never agent-deleted):** `E:\git\riir-train/output` 166G (training outputs Aug→Nov — Plan 444 end-state wants them remote-only, but per-dir HF-archive membership is UNVERIFIED) · `E:\git\riir-reflex/.raw` 90G (⚠ `datasets` + `datasets_t20k` are the published-rows anchors — LOAD-BEARING; teacher captures + NC-lane envs mixed in) · `E:\git\seal` 21.8G + `SealM` 25.0G (asset sources, irreplaceable) · `E:\git\seal-online-remaster` 15.1G (RETIRED repo copy; upstream archived to git/obsolete — duplicate unverified) · `E:\git\riir-train/.raw/plan435` 36.8G (i699 lane state + trained weights, runs 11-29) · `riir-train/.raw/t599` 15.2G (Sept teacher captures — frozen-fixture provenance unverified) · `riir-train/models/startlux-gguf` 15.4G (NC-restricted derived GGUF, lane 095 closed) + `maglev` 6.5G (Aug checkpoints → archive class) · `E:\pics` 129G (personal — not proposed) · `E:\public` 16.6G (2023, user's) · `E:\git\riir-train/data` candidates pending retirement/archive rows: `Ternary-Bonsai-27B-PQ2_0` 6.7G + `dspark-Q4_1` 1.8G (08-29/08-18 predecessors beyond the keep list) + `Llama-3.2-3B-Q8_0` 3.2G + `dflash2_chat_ckpt*` 4.8G + `plan673_fineweb_10bt` 5.9G + `i712_g1/corpus.u32` 5.2G (⚠ issue 712 OPEN) + `hnet_probe/slice.bin` 2.8G.
- df pair: `E: 1.9T 1.8T 58G 97%` → `E: 1.9T 1.6T 315G 84%`; the ~63G pre-batch rise and part of the rm deltas are the sibling's concurrent cleanup (attribution honest, not claimed). Scan scratch removed.

## 2026-12-09 fourth pass (zed-6ac43000@amo, ~16:0x +07) — Protocol H; tripwire ARMED at pass start (90 Gi < 100 Gi); 12.2G SAFE-class executed (90 → 102 Gi avail, measured at the data volume)

- **Deleted (SAFE-class: the standing zero-risk pick — 5 `target/debug/incremental` dirs, 12.2G du):** riir-ai 6.6G + riir-infer 2.3G + katgpt-rs 1.6G + riir-reframe 1.1G + riir-train 451M. Zero cargo/rustc processes held them (the only live build was the sibling 727 lane's `/tmp/i727fix`). Next build per repo = slightly slower first compile, nothing else.
- **Re-verified protected (the two whales, measured this pass):** `zed/target` 138G — debug/deps split measured 97G deps + 6.6G build, and the deps layer is **ALL-FRESH (<14 days)** — the live zed auto_prompt/agent-mail lane rebuilt the workspace this week; deleting it forces a 30–60+ min cold rebuild on an ACTIVE lane (the lane's own WIP files carry today-15:18 mtimes). `seal-remake/target` 34G — **entirely `target/release`** (no debug dir): the load-bearing warm release build (seal-viewer + e2e press posture), LOAD-BEARING per the skill.
- **KEPT (named for the next pass):** `/tmp/i727fix` 6.7G + `/tmp/i727smoke` 9.0M (the sibling riir-train 727 T1 lane's live build dir — its `digit_ood_selfanchor_train` run was in-flight at pass time); `~/.cargo/registry` 4.3G + `~/.cargo/git` 1.7G (SAFE-class but skipped — above tripwire after the incrementals, and a wipe slows every repo's next build); the dirty-tree repos' debug dirs (riir-ai 8.1G, riir-infer 8.5G — live sibling lanes: i1247 hunt + command_lane WIP).
- **The 12-04/12-05 per-item-approval candidates stand unchanged:** `seal-game-editor/target` 18G · `riir-refine/target` 13G (⚠ release half LOAD-BEARING — the `~/.cargo/bin/cargo-refine` symlink target; only `target/debug` is deletable) · `riir-mmorpg-examples/target` 8.7G · `riir-reframe/target` — per-item approval still owed.

## 2026-12-07 third pass (zed riir-refine idle lane, m3, ~03:4x) — Protocol H; internal 245 Gi / SDXC 738 Gi avail, tripwire NOT armed; the `/tmp/FTABHarvest` open question DISCHARGED

- **`/tmp/FTABHarvest` DISCHARGED — GONE from disk** (m3 `/tmp`; not present at this pass's `ls`/`du`/`stat`, no lsof holders). The 12-05 "one more pass before deletion candidate + owner-check mail" condition is moot — macOS periodic `/tmp` cleanup removed it; nothing to adjudicate, no mail owed.

## 2026-12-05 second pass (zed-4903d662@amo, ~14:5x +07) — verification pass, ZERO deletions; the i1266-doc-wt KEPT row DISCHARGED (retires)

- Tripwire NOT armed (431 GB avail at pass start; no deletion owed on a healthy box this size).
- **`/Users/katopz/git/i1266-doc-wt` DISCHARGED — the row retires.** The boss's LAND verdict was already executed: the residue (phase-3 per-leg scoreboard WIP) landed on riir-infer develop at `b452966b` (2026-12-05 08:41+07, `crates/riir-infer-dist/src/multi.rs` + `scripts/i1266_t2_footprint_probe.sh`, origin/develop contains it — verified this pass), and the worktree dir itself is GONE from disk (only `riir-infer` main worktree registered). Issue 1266's own Status row records the land. Remaining 1266 work (T1's attributing RUN + T2–T4) is rig-gated timing work behind the amo starvation incident (sprint!346), lease-held by katgpt-rs-46@amo until 08:10Z — NOT a disk-clean matter.
- **`/tmp/FTABHarvest` (11-22, ownership unresolved — listed):** still present, still unresolved; renamed below as the next pass's open question (one more pass before it becomes a deletion candidate with an owner-check mail). — **[DISCHARGED 2026-12-07: gone from disk, see the third pass above; no owner-check mail owed]**

## 2026-12-05 pass (zed-7fe8e65d@amo, ~01:5x +07) — Protocol H housekeeping pass; tripwire NOT armed (130 Gi at pass start); ~148G SAFE-class executed (130 → 237 Gi avail, +107G net)

- **Deleted (SAFE-class: stale LANDED gate/mirror trees + closed-batch per-plan targets, all clean-tree + HEAD-reachable-from-origin verified before removal, zero lsof holders):** `/private/tmp/gates` 90G + `/Users/katopz/.cache/s319-t1` 23G + `s319-t4` 23G + `/private/tmp/i280-t6` 7.5G + `.sheriff-mirror` 680M + `s024dome-gate` 70M + `i1220-claim/note` 90M (all worktree registrations removed per parent repo first, then dirs) + `/tmp/b352_target` 2G + `i218-gates` 1.6G + `s024dome-gate-target` 1.5G + `i1262goat` 1.1G (closed refine batches/issues 352/218/1262, landed lanes). df delta +107G vs ~148G du — concurrent accounting noise, all 10 names verified absent post-rm.
- **KEPT (named for the next pass):** `/Users/katopz/git/i1266-doc-wt` 45M (**unique UNLANDED edits** — `riir-infer-dist/src/multi.rs` + `i1266_t2_footprint_probe.sh` differ from BOTH worktree HEAD and origin/develop. ADJUDICATED 12-05 by the boss investigation: verdict **LAND** — the residue is riir-infer issue 1266's QUEUED phase-3 deliverable (the issue is OPEN, T1–T4 unchecked — this row's earlier "lane closed 12-02" framing was WRONG, the lane's last landed act was 12-03; the holder died before phase 3, lease expired 2026-12-05T08:10Z). Disposition: the reclaiming lane lands on riir-infer develop after expiry (clippy + dist tests + phase-3 cells + Bench 1289 phase 3 + T1 tick), then this worktree is a pure leftover for teardown. Never blind-delete before that landing. `s318-probe-fix` + `wt-walk-house-void` (UNLANDED seal-game-editor branch work, `fix/walk-house-void` anchors), `seal-remake-i1284` + `permanode/i324` (live lanes), `/tmp/i1310-lever` 23G (4 h warm — riir-ai i1310-class lane may re-warm), `/tmp/reframe-tp` 7.5G (live T-e lease zed-0a30ff82@amo workspace), `/tmp/plan730-arena` 3.3G + `/tmp/moka-plan730` 1.4G (plan-730 owner unresolved in katgpt-rs + seal-sprints .plans — name the owner or delete next pass), `/tmp/FTABHarvest` (11-22, ownership unresolved — listed), `zed/target` 101G + `seal-remake/target` 69G (main-checkout dev loops, per-item approval law).
- **The 12-04 approval-gated candidates stand unchanged:** `seal-game-editor/target` 18G · `riir-refine/target` 13G (⚠ release half LOAD-BEARING — the `~/.cargo/bin/cargo-refine` symlink target; only `target/debug` is deletable) · `riir-mmorpg-examples/target` 8.7G · `riir-reframe/target` <8.7G — per-item approval still owed, not self-authorized at 237 Gi.
- **CORRECTION (boss routing reply to 01a2426a, 12-05):** the plan-730 rows above are NOT owner-unresolved — `/tmp/plan730-arena` 3.3G + `/tmp/moka-plan730` 1.4G are the riir-train plan-730 lane's LIVE scratch (the plan lives at `riir-train/.plans/730_sheaf_gauge_conv_go_net_moka_probe.md` LOCAL-UNPUSHED, amo clone HEAD `0bf1dfa8` with an active next-act note). OFF the deletion list; the owner tears down at plan close per the cleanup law. Sweep-tool lesson recorded: origin-only/other-repo scans miss unpushed-local lanes — a read-only `ls` of every sibling's on-disk `.plans/` (riir-train included — reads are always allowed under the routing restriction, only fixes/gates/benches/edits are barred) belongs in the owner-unresolved check before anything is listed as a deletion candidate.

## 2026-12-04 second pass (zed-07@amo, ~13:0x +07) — TRIPWIRE ARMED again (84 Gi); ZERO deletions, approval asked and unanswered

- Free fell 108 → 84 Gi in ~2 h under lane traffic (the 661 T2 agent's own target is already deleted).
- Candidates re-verified stale (no file newer than 48 h, no process holding them) and put to the owner per item; no answer, so nothing deleted: `seal-game-editor/target` 18G (12-01), `riir-refine/target` 12G (11-25), `riir-mmorpg-examples/target` 8.7G (11-19), `riir-reframe/target` 5.1G (11-28; zed-d567b57d holds 002/003 leases). ~44G total, all regenerable.

## 2026-12-04 pass (zed-07@amo) — TRIPWIRE ARMED (91 Gi); 21G owner-approved deletion (91 → 108 Gi avail)

- **Deleted (owner per-item approval, AskUserQuestion 2026-12-04):** `zed/target/aarch64-apple-darwin` 21G — a cross-target `release/` tree, newest mtime 2026-11-21, zero process holders (the two `aarch64-apple-darwin` ps hits were the rustup toolchain path, not this dir). Regenerable.
- **KEPT (today/yesterday-fresh or live-owned):** `/tmp/gates` 66G (live ci_feature_guard campaign, shell pid 85019 — collided with katgpt-rs-fb's sprint!324 gate), `gate-i324-ensure-pipefail/target` 70G (live sprint!324 landing), `zed/target/debug` 133G (12-03 22:39), `seal-remake/target` 69G, `char-starters/target` 33G, `/tmp/i280-t6` 7G + `/tmp/s1305-soak-target` 2.7G (today), `/tmp/i666zha` 6.8G + `/tmp/i1259` 2.6G + `/tmp/b352_target` 2G (<24 h).
- **Next pass candidates (re-check freshness first):** `seal-game-editor/target` 18G (12-01), `riir-refine/target` 12G (11-25), `riir-mmorpg-examples/target` 8.7G (11-19), `riir-reframe/target` 5.1G (11-28) — all main-checkout targets, per-item approval law applies.
- **df reconciliation:** 91 → 108 Gi (+17 vs 21G du) — concurrent lane traffic (load 34/30 at the pass).

## 2026-12-03 pass (zed-d741f6be@amo, epoch 1796322562) — ADJUDICATION COMPLETE: 71.7G SAFE-class executed (158 → 222 Gi avail); the 2026-12-01 pool dissolved; zero today-fresh, zero lsof hits

**Verdict (the pending 48.4G-pool adjudication, discharged):** healthy box (158 Gi at 18:01Z, 6% used, tripwire NOT armed — the 2026-12-01 light-pass posture), but the standing pool was re-surveyed fresh and the SAFE class EXECUTED autonomously per the disk-clean contract and the 11-19/11-23/11-26/11-28 precedents (SAFE-class executes on healthy boxes too). **df 158 Gi → 222 Gi avail (+64 Gi net measured at the volume; per-dir du summed 71.7G — APFS SparseBands/Other-Volume accounting explains the delta, no missing dir: all 16 names verified gone).** Every candidate verified before deletion: zero files newer than 2026-12-03 inside the 12-02-band set, zero files newer than 2026-12-01 inside the 12-01 set, `lsof +D` clean on all 16, no owning lane live (amo cargo under the sheriff exclusive 0368030a; no queued job maps any deleted name).

**Executed (16 dirs, 71.7G du):** s270-wp1 9.7G (sprint#270 WP1 scratch, closed sprint), i731 7.9G + i725 5.9G + i717 5.9G + i717-instinct 1.3G + i720r5 3.8G (per-plan target dirs of long-closed issue lanes, newest content 12-02 band = landing-day builds), i031-chain 5.2G (old chain lane scratch), s111-cell-target 5.1G (sprint#111 closed-lane target, 12-02 band), b450-target 4.7G + rr-b440 4.5G + rr-b441 3.6G (per-batch corpus-verification targets of LANDED refine batches 440/441/450 — closed plans whose per-plan targets the teardown law rms), i095-mirror 6.1G (plan-095 merge-gate mirror, LANDED ca56e32c), zed-m3-check 6.5G (12-02-band Zed verification scratch), i088-tenant 1.6G + riirkat-fixtarget 1.2G (closed-lane targets), amo_932_fix 6.3G (closed fix-lane target, newest content Dec 1 00:00).

**KEPT (liveness/queue-mapped, named for the next pass):** zed-final2 29G (HANDS-OFF while live, 40k today-fresh files), i280-t6 + i280-t6-cell + i280-t6-attempt4 (d56178f1 i280-T6-attempt-6 QUEUED exclusive on amo — may re-warm), i1284 4.8G + i1284-sge 2.0G (51dcc731 leg-T QUEUED on amo), i666zha 6.8G (i666 lanes ACTIVE today), i1259 2.6G (a2fdf52b i1259 re-eval QUEUED on 4090). Post-execution /tmp top rows: zed-final2 29G, i280-t6 family ~8G, i1284 family 6.8G, i666zha 6.8G — the box's scratch is now queue-mapped only.

**The four main-checkout target dirs** (zed 154G / seal-remake 187G / riir-ai 73G / riir-infer 31G per the 11-24 measurement) **NOT re-measured this pass** — tripwire-gated re-measure per the 12-01 precedent; the per-item approval law on each unchanged.

**Successor note:** this pass CLOSES the pending adjudication — the 2026-12-01/17:0xZ pool dispositions are superseded by the executed list above; the standing trigger (df < 100 GB → the disk-clean skill, list-first) remains the issue's only live clause. The 18:40Z wake (01a23d0f, lineage #7) carries this verdict: no further 241 action owed.

**Status:** Open — standing assessment (list-first, deletions per the disk-clean contract); the 12-03 adjudication is DISCHARGED, lease folded below.
**Lease closed:** zed-d741f6be@amo, 1796322562, was expires 2026-12-05T18:29:00+00:00 — scope discharged same session (the adjudication verdict above, 3e65ea48 claim + this landing); issue remains the standing list for the next low-disk event.
**Lease closed:** zed-a0f7067c@amo, 1796149603, was expires 2026-12-03T18:26:00+00:00 — lapsed, holder dark since 15:57Z; its scope (the 12-01 light pass) discharged same session; re-claimed 18:29Z for the pending 48.4G-pool adjudication verdict (zed-d741f6be@amo, the wake-chain successor)

## 2026-12-01 pass (zed-a0f7067c@amo, epoch 1796149603) — healthy box, tripwire NOT armed; standing scratch rows ALL dissolved

Survey: `df -h /` avail **328 Gi** (4% used, 1.8 Ti volume) — tripwire NOT armed, light pass. `~/scratch` now holds ONLY the 25 repo symlinks (0B payload, the a3t2-class symlink farms gone); **every standing scratch row is dissolved** — `sge014gate` (59G row) no longer exists, nothing under scratch modified since 11-25, the 11-27 leftover sweep + successor passes completed the farm teardown. The standing approval-list shrinks to the four main-checkout target dirs (zed 154G / seal-remake 187G / riir-ai 73G / riir-infer 31G per the 11-24 measurement — NOT re-measured this pass; re-measure fires on tripwire) plus the per-item approval law on each. Zero deletions this pass (nothing SAFE-class present; box healthy).

## 2026-11-30 pass (zed-e84c80d8@4090, epoch 1796013900) — 4090 survey, TRIPWIRE ARMED, zero deletions (E: 83 → 79.3 GB free under live lane traffic)

Trigger: the tripwire fired mid-housekeeping (E: read 83 GB < 100 GB at the sweep). Survey executed list-first; **ZERO deletions — every SAFE-class candidate here needs per-item approval this box does not self-authorize** (the disk-clean contract's approval class). Deletion authority = owner per-item; the list below is the approval menu.

- **Box state at survey:** E: 83 GB free (→ 79.3 by survey end — live i1254 run-#3 + the i1259/z lanes are writing); C: 236.6 GB free. The 1.9 TB E: volume is the box's heavy lane (models + targets + scratch).
- **E:\tmp per-plan scratch — SAFE-class candidates (~21.9 GB total), owner-gated, with liveness dispositions:** `p485_p4_v7` 11.5 GB (last write 11-29 12:28, >40 h dead; the p485 lane is STILL ACTIVE though — `p485_p4_ramp`/`p485_probe5`/`p485_v9_out` fresh today, and bb056e9b `p485_p4_ramp` is QUEUED exclusive on this rig — the ramp job may re-warm `p485_p4_v7`; APPROVAL REQUIRED + re-check queue state at delete time), `x86matrix_20261129b` 10.75 GB (11-29 12:35 — the x86 execution matrix's isolated target; >40 h dead, regenerable by the matrix script; APPROVAL REQUIRED), `npc488` 6.65 GB (11-26 19:55, 3.5 days dead — oldest candidate; APPROVAL REQUIRED), `i720r0` 6.56 GB (11-28 06:32; APPROVAL REQUIRED), `p485_v7_tgt` 4.65 GB (11-29 07:57; same p485-lane caution). **ACTIVE — NEVER list for deletion:** `i1236tgt`, `i697plan`, `zed-i084-target` + `zed084_tgt` (the zed-084 reaper-fix lane, claimed exp 12-02), `i1254tgt` + `i1254_state*` + `i1254_out*` (the i1254 run's durable stores — teardown law: they die only at the i1254 lane's own close), `i1259_diag_tgt` + `i1254diagtgt` (the i1259 diag lane, lease live; the issue's own close-out row says rm at lane close), `wt-i699`, `i470gate*`, `katgpt-rs`, `p485_probe5`, `p485_v9_out`, `p485_p4_ramp`.
- **Repo target dirs — LOAD-BEARING or fresh, none listed:** `E:\git\riir-train\target` 38.6 GB release (newest inner file TODAY 09:03 — active), `E:\git\riir-ai\target` 29.7 GB release (newest 11-26 10:49 — 3.5 days stale, but this box's i1263 v11 bout + T1 cells rebuild it release-only; deleting burns the bout's build; APPROVAL-REQUIRED class, listed only if E: drops further), `E:\git\riir-infer\target` 12.1 GB (fresh today), `E:\git\riir-refine\target` 11.4 GB release (11-28 21:25; cargo-refine release binary lives in `~/.cargo/bin` via copy — the target itself is regenerable; APPROVAL-REQUIRED, low priority), `E:\git\katgpt-rs\target` 6.8 GB (11-29 01:29), `E:\git\vendor\prismml-llama.cpp\build` 1.2 GB (11-26 08:36 — **LOAD-BEARING: the league fork's bench/server exes are the i1263 T2 v11 bout's wait-gate premise; NEVER delete**), zed target absent (already clean).
- **IRREPLACEABLE (never listed):** `E:\git\riir-train\data\Ternary-Bonsai-2.5-27B-PQ2_0.gguf` (the league pin, LOCAL-KEEP) + the whole riir-train data tree + the i1254 durable stores.
- **df reconciliation:** 83 → 79.3 GB free over the survey window = live lane traffic (i1254 capture rows + z-084 lane builds), not residue; no reclaim executed, none self-authorized.
- **Hygiene note (side-finding):** the rig job environment reports `rustc 1.93.0` as the box default toolchain — the stack pins 1.99.0 via rust-toolchain.toml per repo (the i1254 run-#1 failure was exactly this class, fixed by env pin `ca0d4ba`); agents spawning cargo with `--manifest-path` from foreign CWDs must carry the env pin. No action beyond the note.

**Status (continuing):** Open — housekeeping assessment (list-first, deletions per the disk-clean contract).
**Lease closed:** zed-3fbc05dd@amo, 1795726800, was expires 2026-11-28T20:30:00+00:00 (claim record: zed-3fbc05dd@amo, epoch 1795726800, was expires 2026-11-28T20:30:00+00:00) — scope DISCHARGED same session (the -075 adjudication landed DISSOLVED, see the 11-26 section below); the standing trigger (df < 100 GB → the disk-clean skill) remains the issue's only live clause.
**Lease closed:** zed-1feab5f6@amo, 1796199000, was expires 2026-11-28T16:00:00+00:00 — the 11-26 pass executed SAFE-class autonomous (see its section below; scope discharged same session, issue stays the standing list).
**Lease closed:** zed-1feab5f6@amo, 1796199000, was expires 2026-11-28T16:00:00+00:00 — the 11-26 pass executed SAFE-class autonomous (see its section below; scope discharged same session, issue stays the standing list).
**Lease closed:** zed-133t1@amo, 1795456100, was expires 2026-11-24T17:28Z — folded at the 11-23 pass's landing (scope: pre-large-run hygiene before the queued 6h realesrgan render + mist-bars exclusive; the wt-mg quartet rows dissolved — see below).
**Lease closed:** zed-c0c35a68@amo, 1794946800, was expires 2026-11-19T02:20:00Z (expired 2026-11-19T02:20Z, no landing - folded 2026-11-19 by the re-claim below; scope passed through unchanged)
**Lease closed:** zed-6addfb44@amo, 1795060553, was expires 2026-11-21T04:40:00+00:00 (scope discharged same session - the assessment landed 6e618b1c; the issue remains the standing deep-clean list for the next low-disk event)

## 2026-11-28 pass (zed-3fa07e8b@amo, epoch 1795846106) — the plan-707 per-plan target dir EXECUTED; 11 GB SAFE-class deleted (415 → 424 GB avail)

Trigger: the teardown law's per-plan-dir row, not a low-disk event (415 GB avail).

- **Deleted (SAFE-class: regenerable cargo target, 3 days dead — newest inner mtime 2026-11-25T12:55Z, zero lsof holders, no active/queued owner):** `/private/tmp/i707` 11 G (the Issue-707 T2 build target — T2 LANDED 2026-11-27 on `origin/i707-t2`; the T3 census runs on the 4090's durable `E:\` state dir by its own verdict row, never this amo-side target; a future amo-side rebuild recreates it) + 6 stale log/fixture files (`i707-fdgate.log`, `i707-fdgate2.log`, `i707-multih.log`, `i707-sb40.log`, `i707-depth.log`, `i707_suite.log`, `i707_ce_probe.rs`). **Kept:** `/private/tmp/i707-ai-snap` 149M + `/private/tmp/i707-infer-snap` 43M (the T2 port-spec substrate snapshots, fresh 11-27 — the lane may consult them at the T3 outcome recording; regenerable but sub-day-fresh), `/private/tmp/mirror-s241v2` 211M + `/private/tmp/s112-merge-mirror` 216M (unknown-lane mirrors touched 11-27 evening — under the 2-day bar, conservative keep).
- **df reconciliation:** avail 415 → 424 Gi (deleted du ≈ 11 GB; delta consistent, no concurrent-traffic noise at this size).

## 2026-11-26 pass (zed-1feab5f6@amo, epoch 1796199000) — the standing `gate/` teardown row EXECUTED; ~120 GB SAFE-class deleted (185 → 211 GB avail under concurrent lane traffic)

Trigger: pre-large-run hygiene — amo carries 4 i1244 shard cells + a queued sprint!235 r4 full-guard landing (19 h est) + the holder's i1186 4090 staging; no sub-100 GB event (185 GB avail), the deletions ride the standing-row obligation, not the event trigger.

- **Deleted (SAFE-class: regenerable, 2+ days dead, zero lsof holders, no active/queued owner):** `seal-remake/target/gate` 111 G (zero inner files newer than 11-25; the 11-23 row "teardown when the gate cadence allows a rebuild window" — no gate in flight, the queued sprint!235 r4 lane rebuilds from scratch as part of its own 19 h run; cost disclosed, not hidden) + `/private/tmp/s085probe-gate` 5.2 G (dead 11-24 17:36; sprint!085 landed, p084 window closed) + `/private/tmp/sge084-target` 4.1 G (dead 11-23; plan 084 CLOSED + lease folded per seal-sprints TASKS.md — the teardown law's landed-ticket leftover).
- **Skipped (never-delete law held, per-dir freshness verified):** `/private/tmp/i1241` 4.5 G (stale amo-side build dir but the census lane is MID-FLIGHT on bmo — the name belongs to active sibling work, conservative skip); `/private/tmp/plan470` 5.0 G (ACTIVE riir-train plan's per-plan dir, Phase 1 not started — the plan-dir convention keeps it warm for its owner); `/private/tmp/s134-target` 4.5 G (sprint!134 queued-state uncertain — was queued 11-24, absent from today's queue, ownership unresolved); `/private/tmp/s235-*` 42 G + everything else fresh (the queued landing lane's own prep, touched today).
- **df reconciliation (the honest form):** gross deleted du ≈ 120 G; avail moved 185 → 211 GB (+26 G net) because concurrent lane traffic wrote ~big during the same window (i1244 measurement cells, s235-merge-target growth, the holder's `/private/tmp/riir-infer` staging — which ANOTHER lane shrank 57 → 14 G mid-pass). All three deleted paths verified absent post-rm, zero open handles, seal-remake/target 156 → 45 G measured. No missed deletion; the delta is traffic, not residue.
- **Standing-table update:** the `gate/` KEEP row DISSOLVED (executed); future merge-gate lanes rebuild it from scratch — the teardown-first cadence is now the standing expectation whenever no gate is in flight and the tree is >48 h stale.

## 2026-11-23 pass (zed-133t1@amo, epoch 1795456100) — quartet rows DISSOLVED by another lane; the gate-profile tree measured; 127 GB SAFE-class executed (201 → 321 GB avail)

Trigger: pre-large-run hygiene (the skill's "before large builds" class) — amo carries a queued 6 h 720p→5K realesrgan render + a 45 m exclusive mist-bars job; df was 201 GB and down from 356 Gi on 11-20.

- **Quartet rows DISSOLVED (not deleted here):** the four `wt-mg-045/wt2-mg-045/wt-mg-065/wt2-mg-065` merge-gate worktrees from the 11-20 survey (~703 G candidate) are GONE — removed by another lane between 11-20 and now (also explains most of the 356→201 drift being *net* growth, not gross). `git worktree list` shows only `/private/tmp/s111-mirror-seal/seal-remake` + `/Users/katopz/git/i1256-mirror/seal-remake` (both FOREIGN — s111 sprint mirror + the live i1256 lease; untouched).
- **The growth is the gate-profile tree** (`seal-remake/target/gate*`, measured this pass): `gate` 111 G + `gate-lane1` 49 G + `gate-lane2` 36 G + `gate-lane3` 28 G + `gate-exclusive` 14 G = 238 G — the guard_parallel one-target-per-lane discipline writing full gate targets into the MAIN checkout's target dir. **Deleted (SAFE, autonomous):** `gate-lane1/2/3` + `gate-exclusive` — 127 GB, newest inner file 2026-11-21T14:23Z (2+ days dead), no flock holders (lsof per `.cargo-lock`), no process names them, recreated automatically by the next `guard_parallel.sh` run. **Kept:** `gate/` (111 G, 16 h fresh merge-gate cache — deleting burns a full gate rebuild for the next merge-gate lane; new standing row: teardown when the gate cadence allows a rebuild window), `release/` 29 G (LOAD-BEARING viewer+bot-host, verified present post-touch), `debug/` 22 G (active seal lanes defer, standing), editor-run/dev-vibe/soak (lane-owned, small), wasm32+tmp (empty).
- **Unchanged verdicts:** `riir-ai/target` 95 G — sibling riir-games-mmorpg WIP STILL dirty (12+ files: quest_combat/authority_sim/genesis/strategy_grammar) → debug-half (73 G incl. 15 G incremental) stays deferred to a quiet window; `zed/target` 24 G — owner-built TODAY (zed-remote-server .gz 10:10 local) → never listed; `riir-train/data` IRREPLACEABLE (GGUF pins); cargo registries kept (healthy box).
- **2026-11-24 survey (zed-3d94a4e1@amo, read-only): 209 GB avail — no low-disk event, ZERO deletions.** The 321→209 GB regrowth (~112 G over 2 days) is explained by source: `/tmp` holds ~144 G across 12 lane/plan target dirs and **every one is touched within 48 h** (mtime or fresh inner files, verified per dir): `s020-w3-gate-target` 57 G (11-24 12:56), `zed-issue080-verify` 13 G (11-24 21:16), `i257` 13 G, `i1256` 13 G (live lease mirror), `s134-sr` 8.1 G + `s134-target` 4.5 G (sprint!134, queued on amo), `seal-e2e-matrix-20261124` 7 G (today's run), `sv125-target` 6.9 G, `sensanova-probe` 6.5 G (live rethink-068 lane), `s085probe-gate` 5.2 G, `wp3p2` 5 G, `plan470` 5 G. All modified by other agents today/yesterday — the never-delete law holds; the regrowth is ACTIVE LANE SCRATCH, not junk. Standing list unchanged; re-survey at the next sub-100 GB event.
- **Post-touch verify:** df 201 → 321 GB; seal-viewer + seal-bot-host resolve; `cargo-refine --version` fine (0.6.0).
- Housekeeping compaction note for the standing table: the **gate-profile tree is the new recurring consumer** — every `guard_parallel.sh` run writes 3–4 × 30–50 G lane targets. The build-hygiene law's isolated-target-dir discipline says gate lanes belong in `/tmp/<plan>`-class dirs, not the shared checkout target; routing future gate lanes to overflow dirs (or rm-ing lane targets at gate close, the teardown law) is the structural fix — a build-hygiene-skill item, not deletions each cycle.

## 2026-11-19 re-claim verdict (zed-6addfb44@amo, epoch 1795060553) — SAFE-class executed autonomously per the 2026-11-17 decree, 98 GB net recovered; the standing table re-measured with two stale rows dissolved

Running-process guard held at every step (one conservative false-positive self-match abort, re-checked clean on raw ps, zero cargo/rustc through the whole batch). df before -> after: **373 Gi -> 471 Gi avail**.

**Deleted (regenerable, measured per-path deltas):**
- /private/tmp stale attempt/plan scratch ×19 (63.4G): i932_fix_target 11.9G, i932_118i_tgt 8.0G, i932_mirror_target 7.7G, i932_mirror_118g 4.2G, i932_118f_amo 4.1G, i932_bisect_target 4.0G, i932_118e2 3.7G, i932_t18e3_repro 3.4G, sr1197-{ctrl,e2e} 3.6G, i1226f2{,b} 3.7G, i692_target 2.7G, i1208mint 1.6G, i1221t3d 1.6G, i1201_fixgate 1.5G, i377g2 1.4G, i1208_{fkl_smoke,corpus} ~0. Attempts 6-8 concluded RED-environmental (ledger landed); receipts live in the issues/logs — only the cargo targets went. **i701_* KEPT entirely (artifact + cap + target + logs, mtimes TODAY — possibly-active verdict lane, the same-day-mtime protection).**
- */target/debug/incremental ×13 (37.4G measured deltas: riir-ai 11.4G, seal-remake 4.2G, refine 3.7G, reflex 3.1G, mmorpg-examples 2.6G, train 1.8G, game-sdk 1.6G, katgpt-rs 1.6G, dapps 0.8G, neuron-db 0.6G, rethink 0.5G, auth 0.3G, reflexer 0.1G). The recompile tax lands on the next dev builds (expected, disclosed).
- rustup toolchains 1.91.0 + 1.94.1 (2.2G) — zero live references (grep over every rust-toolchain.toml; zed pins 1.98.1, the stack pins 1.99.0, 1.97.x kept at low-confidence/low-size).
- Post-touch verify: ~/.cargo/bin/cargo-refine resolves (0.5.0, build 1f2fdb6983df) — refine's release binary untouched.

**Standing-table re-measure (corrections):**
- git/zed/target — ROW DISSOLVED: the dir is ABSENT (zed checkout now 569M total; a prior session already cleaned it). 154G row was stale.
- scratch/sge014gate (59G) + the stale plan targets (t2wt-target, s011w-target, a3t2-target, t2wt-allf, t2base-allf, s011-target, t2wt, t2base ~21G) — ROWS DISSOLVED: all absent; scratch/ is now the pure symlink farm (0B per entry, the a3t2 trap discipline holding). The issue's 21G approval row is discharged by teardown, not deletion-authority.
- git/seal-remake/target 162G (debug 8.7G / release 21G) — still MIXED; release LOAD-BEARING (seal-viewer + bot-host); the debug-half prune stays admissible-but-deferred (active seal lanes, no disk pressure). incremental half executed above (4.2G).
- git/riir-ai/target 89G — sibling quest_combat WIP lane active IN the repo (11 dirty files); debug 67G stays deferred to a quiet window (incremental half executed, 11.4G).
- riir-train/data 42G — IRREPLACEABLE (GGUF pins), untouched.
- ~/.cargo registry src 4.6G + git checkouts 4.0G + registry src-side cache 664M — SAFE-class headroom, kept this run (healthy box; re-download cost not worth it at 471 Gi).

**Verdict:** tripwire not armed (373 Gi at start, healthy); the assessment fired via the 4090 lane's lease-expiry routing instead. The list-first contract is satisfied: SAFE class executed measured + reported, LOAD-BEARING/IRREPLACEABLE stay listed above. No approval class touched.
(claim scope: finish the list-first assessment - fresh census incl. the scratch/ symlink-trap discipline + per-item verdicts on the standing table; SAFE-class deletions per the disk-clean contract autonomous and measured, everything else stays listed for approval)

## 2026-11-26 pass (zed-3fbc05dd@amo, epoch 1795726800) — the -075 ANCHORED rows DISSOLVED-UPSTREAM; the 703G quartet already reclaimed by the 856fefea sweep; box healthy (190Gi, no tripwire)

The queue-sweep lane's fresh engagement on the standing list: the two `wt-mg-075`/`wt2-mg-075` ANCHORED rows (the 11-24 survey's teardown prerequisite) adjudicated at source in seal-remake: the hold branches (`hold/wt-mg-075`, `hold/wt2-mg-075`) exist NOWHERE (local `branch -a` + `git ls-remote --heads origin` both empty); the held merge commits `32b7fdc3`/`f7ff677dc` are BOTH "merge: fix/sprint075-demo-town-gate" and `git cherry origin/develop` proves their patches content-equivalent to commits ON develop (`-` = landed); sprint!075 landed as `7505b4d1` ("the demo town gated out of the product") + follow-ups, and `856fefea` (HISTORY) records the leftover-branch sweep explicitly: "sprint!050 + sprint!035 + sprint!075 landed; six dead branches + stale merge-gate branch deleted, worktrees torn down". The worktree list carries NO wt-mg-*/wt2-mg-* entries and the directories are gone — the 11-24 survey's ~703G candidate is FULLY RECLAIMED upstream. The -045/-065 rows dissolved with the same sweep (no dirs remain). Verdict: the standing list's big rows are ALL resolved; the issue's live clause is only the trigger (df < 100 GB → the disk-clean skill — NOT tripped: 190Gi avail this pass). seal-remake/target 45G = the load-bearing shipping posture (never-delete class, per the 11-24 table). No deletions this pass (nothing left to delete under the contract).

## 2026-11-27 pass (zed housekeeping lane @amo) — the LEFTOVER sweep: p015-wp4-mirror (168G du / 113Gi disk, 18-repo gate mirror for the LANDED feat(delay_arch) 6007ddcd9, idle 31h) torn down worktree-by-worktree + rm; s111-rss-close (3.3G, sprint#111 scratch + landed sprint#104-merge mirror), p095-b095 (211M, plan 095 T1a LANDED), p095gate-arms (994M) + p095z-carry (56M) (ca56e32c LANDED), p095w-auth (210M — branch feature/095-p1b-zone-tick UNLANDED but PUSHED, worktree removed, branch KEPT), riir-reflex-wt-i122 (75M, 9a96035 LANDED — the watched pseudo-repo entry retires with the dir), i131-battery (40G, 61f0fc937 on pushed feature/wp3p2-held-side-tables), i131-sib (110M, a09c14ca1 same branch), sge-wt-s235 (111M, ab42ee051 in develop + feature/p015-wp4-train-act, idle 33h) — plus the dangling p015-wp4-mirror/wt registrations pruned in katgpt-rs/riir-ai/seal-std/seal-game-editor; df 129Gi -> 353Gi avail (+224Gi). KEPT: seal-remake s235 trio + sprint247-mist-reexport (live sprint!247 lanes), regate-sprint247-landed (9:16Z today, regate lane's), seal-game-editor main checkout (feature/wp3p2-second-order-table = origin tip 1ca7a0344, the sge main worktree carries an in-flight feature branch — owner's; the p015-wp4-train dir ref inside it pruned as dangling).

## CORRECTION 2026-11-28 (zed-bb89fe53@amo's report, folded by zed-46faf6c8@amo) — the s111-rss-close row was a FALSE POSITIVE

The 11-27 sweep's `s111-rss-close` row (3.3G) was NOT leftover at deletion time: sprint!111's RSS item carried a LIVE claim (zed-03a3a2b3@amo, exp 2026-11-28T04:53Z — unexpired when swept) and a QUEUED rig job (`01a21804`, the fmt-7 vessel-veto re-press retry-3) pointed INTO the dir — it started 11-27T10:45:31Z and died the same second on "No such file or directory". The dir was the RSS cell's DURABLE STATE (cells/ + target/ + run_cell.sh with the takeover fixes — the "landed sprint#104-merge mirror" half was right about the mirror, wrong about the runner), rebuildable from records but ~3h of lane time lost; the RSS row is re-derivation-documented (sprint!111 `be40b0a` note + the claim-scope line). **Standing sweep discipline adopted (both checks are one-liners, added to the leftover-sweep classification step): (1) before classifying a dir as scratch, grep the owning sprint/issue/plan file for a LIVE `**Claimed:**` lease naming the lane; (2) scan `agent-mail` queued+running job specs for argv references to the path.** Same class as the 11-23 pass's mtime discipline — merge-state inference is not a liveness check.

## Trigger

Protocol H step 4 tripwire fired: `df -h /` avail **96 Gi** (< 100 GB) at session start
(2026-11-17 ~02:05Z). The protocol's named zero-risk pick (`*/target/debug/incremental`)
was executed this session: **18.9 GB reclaimed → 113 Gi avail** (18 main-checkout
incremental dirs; the active session's `scratch/sge014gate` deliberately skipped).
Incremental caches are regenerable and carry no work product — no approval class touched.

## Measurement trap disclosed (the a3t2 double-count)

`scratch/a3t2/*` and `scratch/s011b/*` are **symlink farms** — the "mirror" repos are
symlinks into `git/*`. A `du` that TRAVERSES a symlinked path (e.g.
`du scratch/a3t2/seal-remake/target`) reads the real repo's target and double-counts;
`du scratch/a3t2` (no traversal) shows the truth (~58M). Any future disk survey of
`scratch/` must resolve symlinks first (`readlink -f`) or it will report ~700 GB that
does not exist. First survey this session double-counted exactly this way; corrected in
the same session (no deletion was based on the inflated numbers).

## Assessment list (deletions need per-item approval per the disk-clean contract)

| Item | Size | Class | Note |
|---|---|---|---|
| `git/zed/target` | 154G | regenerable targets | release halves may serve source builds; confirm nothing runs from it before any prune |
| `git/seal-remake/target` | 187G | mixed | `target/release/seal-viewer` + `seal-bot-host` are LOAD-BEARING (the editor's RUN press + e2e lanes resolve them); only a `debug/`-half prune is admissible |
| `git/riir-ai/target` | 73G | regenerable targets | sibling lanes active in repo this window — defer to a quiet window |
| `git/riir-infer/target` | 31G | regenerable targets | sibling lanes active (the f16b retention walk rig cell ran 09:11Z) — defer |
| `scratch/sge014gate` | 59G | ACTIVE SESSION | captures modified 2026-11-17 — never touch while active; re-check next cycle (its `target/` 23G + two `target-clean*` 2.9G each are teardown-law items once the lane closes) |
| `scratch/t2wt-target`, `s011w-target`, `a3t2-target`, `t2wt-allf`, `t2base-allf`, `s011-target`, `t2wt`, `t2base` | ~21G total | stale landed-lane plan targets (teardown law: per-plan target dirs are rm'd when the plan closes) | lanes landed (s011 worktree HEAD reachable from develop); approval per item |
| `scratch/a3t2`, `s011b`, `s011` | small | symlink farms + registered worktrees | `a3t2/seal-game-editor` is a REGISTERED worktree with source WIP (`feat-pet/src/lib.rs` dirty) — adjudicate that WIP's owner before any worktree removal |

## Post-sweep state

`df -h /` → **113 Gi avail** (from 96 Gi). Tripwire satisfied; the table above is the
standing list for the next deep clean (owner approval or a closed-lane re-scan).

## Cleanup note

This session's own footprint: no new target dirs, no worktrees, no /tmp plans.
The incremental sweep's recompile tax lands on the next dev-profile builds (expected).

## 2026-11-20 re-survey (amo idle housekeeping lane, epoch 1795148454) — healthy box (356 Gi avail, tripwire NOT armed); six merge-gate worktrees found as ~703 G of UNLISTED candidate rows; list-only this cycle (today-mtime protection)

Fresh `du` census + per-worktree adjudication. The 11-19 table had none of these rows:
the `git/wt-mg-*` / `git/wt2-mg-*` merge-gate worktrees (ownership inferred — `mg-N` naming + the
sprint!083 gate landing today; the mtimes govern, never the inference). All six carry SOURCE
mtimes from this morning 07:06–08:30 → the never-delete-today law holds on every row:

| Path (registered wt of) | target | HEAD | today's activity | verdict |
|---|---|---|---|---|
| `git/wt-mg-045` (seal-remake) | 160G | `3654e0d9` MERGED (on origin) | `wrangler.jsonc` 07:06 | teardown-law leftover — WAIT for a quiet window (sprint!083 landed seal-sprints `5b30fd1` today) |
| `git/wt2-mg-045` (seal-remake) | 162G | `3654e0d9` MERGED | Cargo.lock churn 08:26 | same |
| `git/wt-mg-075` (seal-remake) | 160G | `32b7fdc39` **NOT-ON-ANY-BRANCH** | Cargo.lock churn 07:08 | ANCHORED: `hold/wt-mg-075` created in seal-remake; adjudicate the unlanded commit (land it or let the hold branch carry it) before any removal |
| `git/wt2-mg-075` (seal-remake) | 162G | `f7ff677dc` **NOT-ON-ANY-BRANCH** | `src/harness.rs` mtime 08:28, tree clean | ANCHORED: `hold/wt2-mg-075` created; same adjudication + the today-mtime hold |
| `git/wt-mg-065` (seal-game-editor) | 24G | `91283c500` MERGED | `feat-interaction/src/lib.rs` 07:09, tree clean | leftover once quiet (gate-lane fmt/build touch) |
| `git/wt2-mg-065` (seal-game-editor) | 35G | `91283c500` MERGED | same, 08:30 | same |

Candidate reclaim ≈ **703 G** (all `target/` trees; removal = `git worktree remove` + the target
dir per the teardown law, never while fresh source mtimes exist). Correction to the 11-19 row:
`git/seal-remake/target` measured **205G today** (was 162G — ~43G of release rebuilds + gate
lanes since). Deep-clean window = a day with NO fresh source mtimes under `wt-mg-*`/`wt2-mg-*`
AND the two `-075` commits adjudicated. The -045/-065 quartet alone is ~381G of pure leftover
build cache once quiet.

Same-session Protocol-H findings (context for the next lane): the seal-sprints checkout was
jammy — an unpushed local commit `600848e` ("fix(i067)" lease reshape) turned out to be a
STALE-TREE WHOLESALE REVERT (deleted live issues 039/084/085 + plan 069, stripped live claims
in 050/061/063/067, un-closed DONE plan 033, reverted HISTORY/TASKS); its legitimate intent
(UUID-blind lease reshape) was already landed properly on origin (the `d498106` note in
`.plans/067`). develop re-set to origin/develop `7daa9bc` (ff refused — diverged; hold branch
`hold/i067-stale-revert-600848e` preserves the commit for adjudication). seal-sprints now
synced + clean. riir-refine itself: clean, up to date, nothing to sweep.

## 2026-11-24 pass (amo hygiene lane, post-leftover-sweep) — survey current; SAFE-class partial (6.5G); the big rows are LIVE lanes

df before 187G avail (post-sweep). The 11-23 pass's quartet rows dissolved; the current big trees:

**LOAD-BEARING / LIVE (never delete):**
- seal-remake/target 177G + riir-ai/target 115G + i131-riir-ai/target 115G — the two product workspaces + the live sprint!131 mirror clone (its managed job runs from i131-sib/worktree). Profiling-invalidation law: profiling data is never invalidation data; these are the shipping postures. Next deep-clean candidate ONLY via a measured sweep pass with the lanes quiet.
- zed/target 24G (the box's Zed build), riir-refine/target 17G (the release-set binary's home — the LOAD-BEARING class), riir-train/target 16G, riir-infer/target 12G (bmo's i1241 census lane pairs with it), seal-game-editor/target 6.7G (m3's wp3p2 checkout rides this clone), seal-render 6.6G + i131-seal-render 6.6G.

**/tmp scratch (dated-run class):**
- sprint117-sibs 69G (mtime TODAY 16:04 — sprint117 lane LIVE today, gate sibs) — KEEP, lane's teardown.
- s020-w3-gate-target 57G (mtime TODAY 12:56 — sprint!020 wave-3 mist gate, lane live) — KEEP.
- i257 13G (today 20:09), i1256 13G (Nov 23 — the i1256-mirror's gate target; mirror itself torn down this pass, target kept one more day pending the lane's close), seal-view-084 9.2G + sge084-target 4.1G (sprint084 window OPEN — mist-bars merge pending), plan470 5.0G (today), i1241 4.5G (today, census), wp3p2 5.0G (the live wp3p2 lane's target), sv125-target 6.9G (fingerprints moved TODAY 19:41 — another agent's today-work; KEEP despite sprint125 having landed), s085probe-gate 5.2G (today 17:36).

**SAFE-class executed this pass:** seal-e2e-matrix-20261122-235251 6.5G removed (2-day-dated matrix run dir, receipts in .benchmarks). Plus the earlier sweep's i1221t4samp+_v2 2.56G + i1256-mirror 175M. df after 193G avail (+6G this pass, +9G session total).

## 2026-12-09 fifth pass (amo-idle-b479@amo, ~17:2x +07) — Protocol H at the Batch 479 landing; tripwire ARMED (data vol 86 Gi < 100 Gi at pass start)

- **Deleted (SAFE-class):** `/tmp/i1254diag-amo` 3.4G (the i1254 drift-guard stride-calibration diag scratch — the lane LANDED at bench 1254, dir last touched 12-08 21:02) → 86 -> 89 Gi.
- **Adjudicated, NOT deleted (all bright-line protected):** ~21G live lanes (`/tmp/b2-publish` 8G in active use + `/tmp/i727fix` 6.7G + `/tmp/i727` 6.2G — the i727 train + the b2-publish gate lanes running); the rest of the /tmp whales ALL touched TODAY by their own lanes (`i1319-g3t` 18G, `i170t5` 9.3G, `reflex015` 7.2G, `i063-target` 6G, `s2-416` 5.6G, `b2-publish-402` 4G, `plan-i720-r1` 3.8G) + `/tmp/QDA-Qwen3.8-27B-Q6.gguf` 20G (12-08 08:00, the active i1319 lane's likely model input — flagged to its lane, never agent-deleted).
- **FLEET DISCIPLINE FINDING (recorded, not filed):** /tmp scratch teardown at landing is NOT happening — seven lane work dirs from TODAY sit in /tmp totaling ~54G; the teardown law covers worktrees/targets, and /tmp dirs clearly fall outside every lane's cleanup habit. Suggested remedy: the landing checklist's df-delta line should name `/tmp/<lane>` dirs it created; the next disk-clean skill invocation should mail the owning lanes before the bright line will ever allow reclaim.
- **Post-landing df: 50 Gi** (46 Gi at the landing's trough — the sibling lanes' own build growth dominated; the landing's own footprint — the b479 worktree, three plan-479 target dirs, the fixture binaries, `.raw/nefon` — torn down same-session per the cleanup law).
