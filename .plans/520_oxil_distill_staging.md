# Plan 520: oxil distill staging (Research 520 — verdict YES C+ / lane intel HIGH)

**Status:** open — staged; the mining head blocker is CLEARED (B525/Plan 501 LANDED 2026-12-14T14:32Z, `e4fc9849` — the same-pool discipline satisfied); T0 claimed (routing: watch-b0@amo 15:13Z)
**Claimed:** zed-1a68d4bd@amo, 1797261294, expires 2026-12-16T15:15:00+00:00

Verdict gate: session `cb52cbc9-e66b-4861-97c9-e87b62153f76` r1 REVISE → r2 AGREE (2026-12-14).

## Tasks

- [ ] T0 — Re-verify the pin: `git clone --depth 1 https://github.com/zach0028/oxil.git .raw/oxil` + `rev-parse HEAD == 6d55885b5cc81beb4a5ec89e7634f7aef266ea13`; LICENSE Apache-2.0 re-verified at the pin; quote re-verification per row (14-commit young repo — drift expected, adjudicate per row).
- [ ] T1 — Dedup re-verification at landing HEAD with the recorded variant lists (Research 520 §Dedup): R2 {prefilter, page bound, upper bound, certified + gpu_158/170/173/184/275}; R3 {lazy sync, catch-up, deferred flush, tree concat, binary concat + entries_14/entries_08}; R4 {selection, bandit, backoff, invariant ratio + entries_145/entries_108/entries_14}; F1 {pre-rotate-once-exploit-orthogonality, turboquant, forward_turboquant}.
- [ ] T2 — Read the unread residue before any corpus edit: kernels_qsa_{mma,pool,decode,attn,topk}.cpp, hyper_conn.rs, dflash_* bodies, hypic_ops.rs, hot_session.rs, serving.rs (Research 520's unread list) — additional atoms adjudicated there, never graded as read.
- [ ] T3 — Author F1 (face on `pre-rotate-once-exploit-orthogonality`, gpu_01, TurboQuant upstream cite) + F2 (face-or-fold on the sec B352 fp16-subnormal family) + F3 (face on gpu_04's verify-window family) — count-neutral, no rules.
- [ ] T4 — Author R3 `deferred-drafter-state-sync` (rust_perf, B−): ORIGINAL Rust CPU-twin fixture (bounded queue + batched catch-up flush + binary-tree concat bit-identity + overflow arm), 3-vocabulary dedup at HEAD, entry + count pins + count web.
- [ ] T5 — Author R4 `content-zone-bandwidth-invariant-drafter-selection` (rust_perf, B−): the backoff ladder rides as a FACE on `silent-measurement-expiry-reprobe-backoff` (entries_145) — only the zone-routing + dimensionless-ratio halves land as the rule; fixture = the state machine (zone transitions, ratio clamp, their bandwidth-invariance test as the seed).
- [ ] T6 — R2 adjudication face-or-rule (pre-registered expectation 0–1): the certified-prefilter genus owns the axis densely; only KV-PAGE granularity + L-query-shared `page_bounds` could be new — decide at authoring, record the outcome either way.
- [ ] T7 — Standing gates: fixtures standalone debug AND -O; lib default + rust_perf_bench; clippy -D touched postures; retrieval floors; pins_manifest --write; count web one-landing; numbering gate; dual_allocation.
- [ ] T8 — **REQUIRED lane-intel row: update riir-infer `.issues/1183`'s record (or its HISTORY row) with the oxil DFlash2+MTP dual-drafter reference-design pointer** (ADR 0001 + adaptive_policy.rs; the prose-AL-collapse answer to plan 639 T5.4/T5.5's free-run negative; pin 6d55885b) — the filing-is-not-routing law; commit in the sibling repo in the same unit.
- [ ] T9 — Watch notes recorded: TQ4 = TurboQuant-class deployment already shipped+demoted (riir-infer 1328 corroboration line only, no plan-640 claim); league figures watch-only; DriftGuard = drift_guard (1182) corroboration.
- [ ] T10 — Research 520 → RECORD (status line updated at landing); queue-snapshot LANDED row; docs/AGENTS count web if rules land; teardown `.raw/oxil` + /tmp scratch at the landing.

## Notes

- All rules expected suggestion-only NotBenchable-by-domain (the Metal-serving class — the Batch-136 annotation posture); no GOAT cells owed.
- Fixtures are ORIGINAL Rust CPU twins; no source text pasted (Apache-2.0 quoted-at-pin hygiene).
- No corpus edit while B525/Plan 501 is claimed (the same-pool discipline; the push is the arbiter).
