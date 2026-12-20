# Plan 576 — Batch 561: the 12-17 delta sweep kernel remainder + tensorfold scratch face-or-rule

**Status:** LANDED 2026-12-20 — Batch 561 complete (session zed-m3-b561-mining@m3; Research 583 the record; lease folded at the landing).

Scope: Plan 573's STILL STAGED row (the 12-17 delta sweep pool residue, snapshot lines ~3888–3908): kernel_opt faces-or-thin — llamacpp `4e3b93a` (#32159 one-column MUL_MAT_ID store past expert rows) / `4530d1c` (#34805 MUL_MAT_ID tiles contiguous per expert) / `622b721` (#34769 widen MoE MMQ tiles on Blackwell) / `3f4c934` (#34215 BF16 SSM_CONV + GDN q/k/v) + cubecl `d03b432` (#2524 prime compute encoder before indirect exec) / `20a8b53` (#2515 fold valueless logit row into online softmax normalizer) + mlx `7c34b3e` (#5127 two-pass attention partials in f16 range) — and rust_perf tensorfold `f224f547` (plan phase-aware transient scratch lifetimes, face-or-rule).

The pool head is ALREADY CONSUMED (Batch 553: cubecl host-import family entries_gpu_216 + tensorfold split-selection pair + wgpu/mlx faces) — this batch is the REMAINDER only.

- [x] Claim row committed + pushed BEFORE authoring (this plan rides the claim commit)
- [x] T0: blobless shallow clones `.raw/b561-{llamacpp,cubecl,mlx,tensorfold}` at the pins; full SHAs + license re-verified; commit bodies + diffs read in full
- [x] Dedup greps (3+ vocabularies) re-run at claim HEAD per candidate; owners named per row
- [x] Face-vs-rule adjudication per row — 2 rules (cubecl d03b432 priming, tensorfold f224f547 scratch plan) + 6 faces onto named owners (4 kernel + sec + ane); P113 upstream-state re-check at authoring (all 8 rows are landed fixes — decision content, outbound-PR NA)
- [x] Corpus entries authored — `entries_gpu_219` + `entries_194` (allocation confirmed at T0: both numbers were free); faces folded count-neutral onto owners
- [x] Fixtures standalone debug AND -O for every RULE (13/13, zero warnings; the gate caught 3 model defects en route, repaired)
- [x] Gates: lib default 4238/0 + kernel 549/0 + rust_perf 264/0 + clippy -D ×5 postures + fmt bare-per-file on touched files
- [x] pins_manifest --write + count web one-landing (health_views 724/1267/2394 + README + AGENTS ×2 + .docs ×2 + rust_perf mod.rs head + kernel mod.rs KERNEL_CATEGORIES D+1 + the 4 count-assertion messages + Plan 003 table + router pin + tests_02/04/05 pins)
- [x] Retrieval floors re-run on the kernel_opt delta — 31/0 HELD, no re-pin (461 s, the Issue-170 lane)
- [x] Research 583 written (highwater 582→583 in the same commit)
- [x] Snapshot LANDED row + plan checkbox walk + lease fold; dual_allocation gate green pre-push
- [x] Commit `feat: batch 561: ...` + push; teardown `.raw/b561-*` clones at the landing
