# Plan 576 — Batch 561: the 12-17 delta sweep kernel remainder + tensorfold scratch face-or-rule

**Status:** IN FLIGHT — claim pushed 2026-12-20T02:3xZ (zed-m3-b561-mining@m3, expires 2026-12-22T02:30Z); the push is the arbiter.

Scope: Plan 573's STILL STAGED row (the 12-17 delta sweep pool residue, snapshot lines ~3888–3908): kernel_opt faces-or-thin — llamacpp `4e3b93a` (#32159 one-column MUL_MAT_ID store past expert rows) / `4530d1c` (#34805 MUL_MAT_ID tiles contiguous per expert) / `622b721` (#34769 widen MoE MMQ tiles on Blackwell) / `3f4c934` (#34215 BF16 SSM_CONV + GDN q/k/v) + cubecl `d03b432` (#2524 prime compute encoder before indirect exec) / `20a8b53` (#2515 fold valueless logit row into online softmax normalizer) + mlx `7c34b3e` (#5127 two-pass attention partials in f16 range) — and rust_perf tensorfold `f224f547` (plan phase-aware transient scratch lifetimes, face-or-rule).

The pool head is ALREADY CONSUMED (Batch 553: cubecl host-import family entries_gpu_216 + tensorfold split-selection pair + wgpu/mlx faces) — this batch is the REMAINDER only.

- [ ] Claim row committed + pushed BEFORE authoring (this plan rides the claim commit)
- [ ] T0: blobless shallow clones `.raw/b561-{llamacpp,cubecl,mlx,tensorfold}` at the pins; full SHAs + license re-verified; commit bodies + diffs read in full
- [ ] Dedup greps (3+ vocabularies) re-run at claim HEAD per candidate; owners named per row
- [ ] Face-vs-rule adjudication per row — pre-registered: cubecl `d03b432`'s indirect-exec priming atom + tensorfold `f224f547`'s phase-keyed plan axis are the two rule-shaped candidates (unowned axes); everything else faces onto named owners; P113 upstream-state re-check at authoring
- [ ] Corpus entries authored — `entries_gpu_219` / `entries_194` allocation RE-DERIVED at T0 (first-allocation law; B560 took entries_193 + entries_gpu_218 was B558); faces folded count-neutral onto owners
- [ ] Fixtures standalone debug AND -O for every RULE (face-only rows exempt — recorded in notes)
- [ ] Gates: lib default + clippy -D ×3 postures + fmt bare-per-file on touched files
- [ ] pins_manifest --write + count web one-landing (AGENTS/README/.docs/health_views/tests chain) — only where a count moves
- [ ] Retrieval floors re-run on any kernel_opt corpus-file delta
- [ ] Research 583 written (highwater 582→583 in the same commit)
- [ ] Snapshot LANDED row + plan checkbox walk + lease fold; dual_allocation gate green pre-push
- [ ] Commit `feat: batch 561: ...` + push; teardown `.raw/b561-*` clones at the landing
