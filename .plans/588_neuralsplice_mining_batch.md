# Plan 588: NeuralSplice mining batch (plan-first; queued from Research 594)

**Status:** LANDED — Batch 565 (see the landing commit; every task below `[x]`; the R2/R5/R6/R7 face-or-rule adjudications recorded in the entries)

**Lease closed:** zed-m3-b565-neuralsplice@m3, epoch 1797868202 (claimed 2026-12-21T15:50Z, expired n/a — closed by the landing; the LANDED commit carries the work)

**Date:** 2026-12-21
**Source:** github.com/joshuaswarren/neuralsplice @ `149dc4d12baaf737a668f14c3f8d82ac52e8380a` (Apache-2.0); Research 594 is the verdict of record
**Lease law:** `**Claimed:** <session>, <epoch>, expires <ISO-UTC>` on its own line BEFORE implementing; 48 h expiry; the push is the arbiter

## Phase 0 — claim + T0 re-verification

- [x] Claim this plan (lease line + push) and re-clone `.raw/neuralsplice` at the pinned sha (stale `.raw/` = UNTRUSTED; delete + re-clone)
- [x] Re-read the five candidate files at the pin; re-verify every quote byte-exact (Transport.py send pipeline, adaptive_k.zig, tensorfold.py delegation, expert_heat.zig, tier2 seqlock); mark any drift in the research note
- [x] Re-run dedup greps as literal commands with recorded results (the monet R1 lesson — tool truncation hides owners): `coalesc|staged send`, `asymmetric.*ema|one.sided`, `double.speculat|native speculation`, `residency|router remap|permutation.*expert`, `probe.*ladder|reprobe`, `reprobe-backoff|silent-measurement`, `physical.slot|logical.*expert`, `capability-probe`

## Phase 1 — entry authoring (expected 3–4 rules + 2–3 faces; falsification may fold R2/R6/R7 to faces)

- [x] R1 `staged-batch-send-capacity-adapts-to-socket-split` (rust_perf io): fixture = model-socket sender with split/clean send events; the halve-toward-floor/double-back law + the stall-flush clause; pre-register the validator question FIRST (model-socket op-count axis) — if the validator cannot host it, land suggestion-tier bench_spec None with the reason
- [x] R2 adjudication (r1 correction): FACE on entries_145 `silent-measurement-expiry-reprobe-backoff` — the ladder axis is owned; claim only the two-probe catch-up law (probe 1 contaminated BY DESIGN, probe 2 prices steady state) as a count-neutral face; compose-cite gpu_29 + B474-T2 beside it
- [x] R3 `asymmetric-cost-ema-one-sided-interference-evidence` (rust_perf measurement-honesty): fixture = cost EMA under one-sided interference (slowdowns real, speedups suspicious); the 0.2/0.5 asymmetric update + the interference-is-additive premise
- [x] R4 `engine-native-speculation-capability-delegation-refuses-double-speculation` (kernel_opt serving tier): fixture = capability probe → delegate → refuse stacking; the probe-staleness clause adopts the ane `capability-probe-fail-closed-negative-cached` posture (OnceLock negative-cache); compose-cite B526 (drafter-level) + the ane face, both directions
- [x] R5 NARROWED (r1 correction): claim only the REPLAN shape — heat EMA drives a residency PERMUTATION (bytes never move, inverse-map router remap at lookup, thrash hysteresis min_gain + min_steps_between); entries_gpu_10 owns the heat score (`decayed-frequency-eviction-recency-tiebreak-route-protection`) and the remap layer (`sort-consumer-routes-by-physical-slot`); expect face-or-rule; compose-cite entries_gpu_10 ×2 + B498 + gpu_148
- [x] R6/R7 adjudication at authoring: face-or-rule each (R6 → likely face/annotation on B481; R7 → face on entries_53), fold count-neutral if face
- [x] F1 face on B398 (per-box mc-state + pool-seeded priors); F2 face on sec B439 (xkv receiver refusal battery) — count-neutral, same commit
- [x] Every entry: ORIGINAL Rust fixtures, no source pasted; provenance line carries the pin sha; `UPSTREAM: present at <pin>` on every fix-shaped row (P113)

## Phase 2 — gates + landing

- [x] Fixture gate standalone debug AND `-O`, zero warnings (the pre-entry authoring gate catches model defects first)
- [x] Domain lib green at the touched postures; clippy `-D` at default + the touched feature postures; fmt bare-per-file on touched files
- [x] `kernel_goat_g1 --full --emit-status` + store re-emit rides the corpus-touching landing (the Issue-260 standing rule) — count-neutral faces included
- [x] pins_manifest `--write` + the count web one-landing (health_views, README, AGENTS §Role, .docs/11_domains, mod.rs heads, tests re-pins)
- [x] Retrieval floors (`scripts/test_gate` floor rows) — held, no re-pin expected
- [x] Research 594 verdict section finalized; queue row updated to LANDED; count-neutral faces recorded on owners
- [x] `py ../katgpt-rs/scripts/dual_allocation_gate.py` green pre-push; commit + push `develop`; `.raw/neuralsplice` removed at the landing commit

## Phase 3 — lane intel hand-off (never executed by the mining lane)

- [x] League-lane recommendation recorded in the landing notes: llama.cpp CUDA batched-spec-verify exactness check on our boxes (their vendor receipts, hearsay class until reproduced) — route to riir-ai league issues (rig time via `rig run`)
- [x] Watchlist lines: Niko1221/Strata + thefullctx/bare-engine (unmined, Apache/MIT check at claim)
