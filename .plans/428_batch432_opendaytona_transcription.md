# Plan 428 — Batch 432: the open-daytona rust_perf transcription batch

**Status:** staged — plan-first, cargo half awaits a free window (claim rides this allocation commit)
**Claimed:** zed-batch441@amo, 1796150904, expires 2026-12-04T19:40Z
2026-11-30, session zed-m3-opendaytona-distill. Source verdict: `.research/460_opendaytona_sandbox_pool_distill.md` (YES B−, delegated-owner AGREE round 1, session b098c078, four riders adopted). PIN of record: `6c4dfd1337e89aa8f81cecd982dc847e91f3446a` — re-clone + re-pin at T0.

## Goal

Transcribe open-daytona's measured-incident control-plane laws into rust_perf corpus rules (nominal Batch 432): R1–R5 rules, R6/R7 gate at authoring, F1–F4 count-neutral faces, positive instances recorded. All suggestion-only NotBenchable decision-content (Batch-136 class).

- [ ] T0 — re-clone `.raw/open-daytona` at the CURRENT tip; if the pin moved past `6c4dfd13`, two-pin diff + re-verify every quote at the NEW pin; rm at close
- [ ] T0b — unread-residue pass before authoring finishes: sbxd.py reaper + Capture bodies, builder.py body, daytona_compat.py + daytona_v2.py, replay/ bodies (verdict rider)
- [ ] T1 — dedup re-verification at the landing HEAD (both vocabularies per candidate; the verdict table's adjudications re-checked: entries_54, entries_89, entries_55, B270, entries_02, B328/B365 instances)
- [ ] T2 — authoring: R1 `queued-timeout-parks-place-for-idempotent-retry` (LEAD) · R2 `deadline-enforcer-runs-out-of-process` · R3 `enforcement-effect-latch-blocks-retrigger-until-release` (R2/R3 stay SEPARATE rules per the verdict rider — each fails without the other) · R4 `idempotency-pin-released-on-route-failure` · R5 `polled-counter-reconciles-only-post-write-rounds` · R6 pooled-stale-retry = FACE on entries_55's family unless the retry-exactly-once limit proves unowned · R7 floor-epsilon = DROP-or-FACE (lean drop; vocabulary-translation grep first)
- [ ] T2b — faces: F1 entries_58 += charge-before-forward (533-of-1,536 incident) · F2 entries_99 += hard-backstop instance (1.5×+1 GiB, busiest-by-CPU victim) · F3 entries_45/64 += cause-keyed eviction windows (refused 90 s / silent 600 s, the 610-episode negative) · F4 cache-key-completeness += image-key-covers-mode-bits
- [ ] T3 — fixtures b432: original Rust, four-arm discipline (buggy/fixed/all-safe/tamper), standalone-compiled AND executed BEFORE entry (debug AND -O). **R1 pre-registered falsifiers BOTH directions (verdict rider): (a) retry within grace resumes the original position; (b) an entry nobody retries drops AND never holds up admission; (c) the SDK-regime counter-fixture — not parked. R2 falsifier: a starved in-process monitor lets the limit overrun. R3 falsifier: the poller with the latch removed kills more than one process per breach.**
- [ ] T4 — gates: lib tests, clippy −D at default + no-default postures, retrieval floors both lanes HELD (re-pin only on real regression), fmt gate, pins_manifest --write + the count web one-landing (AGENTS §Role, README, .docs/11_domains, health_views, mod.rs head)
- [ ] T5 — score-bench: NOT owed unless clippy_lints moved (asserted); freeze tables same-batch law if owed
- [ ] T6 — Research 460 status update (DISTILLED → landed) + queue-snapshot BATCH LANDED row
- [ ] T7 — commit + push (conventional prefix, develop), dual_allocation gate pre-push, teardown (.raw, /tmp scratch)
