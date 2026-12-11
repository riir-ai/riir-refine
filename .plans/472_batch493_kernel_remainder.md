# Plan 472: Batch 494 (nominal 493) — the 11-13 kernel remainder slice (lower-tier kernel rows)

**Status:** LANDED 2026-12-12 — Batch 494 (renamed from the nominal 493 at landing; slice A landed first as B493 `137db93d`, landing-order arbitration per the holder's mail); 4 rules (entries_gpu_188) + fixtures b494 10/10 debug AND -O; kernel 1194→1198; research 504 the record; lease folded below
**Lease closed:** zed-111d3784@m3, 1797030504, was expires 2026-12-13T23:10Z — discharged by the Batch 494 landing (research 504 the record)
**Pool:** `.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 11-13 delta sweep" (zed-d2d18aff-c2@m3, 2026-11-13) — kernel_opt pool (21 staged), remainder after slice A + slice B; B485's landing row names the lower-tier set "next slices for the queue"; B487's landing confirms "kernel_opt ~12 rows UNCLAIMED"
**Batch:** 494 at landing (nominal 493 at claim — slice A took it, `137db93d`; the push-arbiter convention)
**Disjointness:** slice A (plan 463, katgpt-rs-d5@amo, in flight exp 2026-12-12T16:00Z) owns uzu f271cdf / llamacpp 57d0482 / tensorfold 6a62797e + the tie pair + the NaN-at-selection faces — ZERO commit overlap with this batch's rows; the three-slice precedent (B484+B485+B487 concurrently, 2026-12-10/11) governs — concurrent disjoint slices, sequential landings, push is the arbiter
**Numbering coordination (mailed to slice A's holder):** entries_gpu_186 = B490 (landed). Slice A's rules take entries_gpu_187; this batch takes entries_gpu_188 (first-push arbitrates on conflict, the B490/491 renumber precedent as fallback)
**Dedup posture:** dedup-at-mining binds; the snapshot's sweep-stage greps are staging-grade — zero-owner proofs re-grepped at 3+ vocabularies at landing HEAD; kinship cited in-rule both directions

## Rows (T0 re-grades bind; strongest-first)

1. cubecl `17c2974` #2140 — vectorize the gathered LHS along the contraction, one vector read serves consecutive contracted steps; typed `Refusal::LhsVectorNotServed` for unserved layouts (body-quoted in the pool row)
2. vllm `c2a60420` #65791 — warp-shuffle group-max inside the fused activation-quant kernel; 16B vector loads, no shared memory or `__syncthreads`; alignment prerequisites named (body-quoted, fused_silu_mul_block_quant.cu ~L103)
3. tensorfold `b7183378` #2764 — decode window (row,expert) pairs sorted by expert; grouped kernels the default from five rows, ≤4 rows keep per-row launches; bit-equality contract per-row vs grouped (body-quoted; kin gpu_148 counting-sort-route-permute-one-kernel — adjudicate compose-never-merge)
4. llamacpp `0fb8f15` #31533 — dedicated few-row int8-MMA MMQ kernel for 2-24 src1 columns (spec-decode verify shape), dispatched MMVQ → few-row → MMQ (body-quoted; kin B117 fewrow-mma-fragment-matvec-silicon-tiered-dispatch — the quant-weight MMQ instance, adjudicate)
5. tensorfold `19106138` — two query heads share one prompt-attention block when head groups can't split; HPC-2 instances at head dims 128/64; the wide path's control switch folds away so existing SASS is untouched (body-quoted; kin vllm c06ddca8 4-heads-per-program face + gpu_146 fragment families)
6. cubecl `440f393` #2120 — fence-without-barrier: release/acquire ordering of one unit's own accesses, valid in divergent code, for atomic-flag hand-offs (body-quoted; WGSL/Metal refuse it — portability carve in-rule)
7. Subject-graded lower-tier (T0 body reads decide fold-vs-stage): cubecl `2968bb8` #2070 (unroll only where a local-array index changes), cubecl `572df66` #2143 (scaled reductions + unrolled leaf loads + capped plane launches), vllm `8bb11478` #65874 (SplitV CTA cluster + DSMEM partial sums), vllm `b8a3e82d` #65481 (per-XCD work-split, RDNA), tensorfold `3184d127` (fail closed on uncovered numeric order, act_mode 0)

## Tasks

- [x] T0 clone the slice sources at lead pins (blobless/shallow, ephemeral `.raw/leads493/`): tracel-ai/cubecl, vllm-project/vllm, ashhart/tensorfold, ggml-org/llama.cpp; read each row's commit body/diff in full; byte-verify every pool quote per row; re-grade each row at the body (the subject-only rows upgrade or fold honestly); pins re-verified at tip (drift disclosed per row)
- [x] T0b select the batch scope from the re-grades (target 4-6 rules; rows that fail the body read fold with the reason recorded, never forced)
- [x] T1 dedup re-verification at landing HEAD, 3+ vocabularies per atom over kernel_opt corpus: (a) LHS-gather vectorization vs the gather/vectorize families; (b) warp-shuffle act-quant vs gpu_148 GEMV-prologue act-quant ANTI-face + gpu_149 batch-wide actmax; (c) expert-grouped decode window vs gpu_148 counting-sort-route-permute-one-kernel; (d) few-row MMQ vs B117 fewrow-mma + the 459ab1c MMVF face; (e) shared head blocks vs gpu_146 fragment families + the vllm c06ddca8 face; (f) fence-without-barrier vs the barrier/elision families (uzu K-i2 adjacent, Research 378)
- [x] T2 author the rules (kernel_opt, entries_gpu_188 — the 187 slot held for slice A per the mailed coordination; first-push arbitrates) + ORIGINAL Rust CPU-twin fixtures per the transcription law
- [x] T3 bench adjudication per rule at authoring: GPU-only laws graded NotBenchable-by-platform honestly, never rigged; benchable-shaped cells pre-registered and run quiet (box quiet-verified first; heavy cells route to bmo via rig run per Plan-337)
- [-] T4 count-neutral (STAGED with named owners, disclosed in research 504 — the owner files are shared with concurrent lanes; the count-neutral edits ride the next lane touching each owner) faces on live re-read owners only, never invented
- [x] T5 standing gates: fixtures standalone debug AND -O; `cargo test --lib` green; clippy -D ×3 postures (default / no-default / the batch posture); retrieval floors at the DEFAULT posture; `py scripts/pins_manifest.py --write` (corpus moved); count web one-landing (AGENTS + README + `.docs/11_domains/kernel_opt.md` + health_views + the corpus pins + the kernel-side witness)
- [x] T6 research note 504 → DISTILLED/RECORD; AGENTS.md kernel_opt count bumped in the same landing; snapshot LANDED row + lease fold (RESHAPE the claim line to `**Lease closed:**`)
- [x] T7 batch verdict gate (request_verdict negotiation, verdict recorded in the landing commit) + numbering gate (`py ../katgpt-rs/scripts/numbering_gate.py .`) + commit/push + teardown (`.raw/leads493/` rm'd, /tmp scratch removed, df reported)

## Laws carried

- NOTHING INVENTED — every quote at the pin; ORIGINAL Rust fixtures only (transcription law).
- The receipts bind: the 11-13 rows are staging-grade; T0 re-verification at THIS lane binds (the snapshot's own header says so).
- Dedup-at-mining: zero-owner proofs re-grepped at landing HEAD at 3+ vocabularies; kinship cited in-rule both directions.
- Concurrent-lane law: slice A (plan 463) in flight — disjoint commits, sequential landings; a red on their landing rebases mine (the B492-after-B491 dirty-tree-ff disjoint-file pattern).
- Batch discipline: plan-first (this file), claim-first (pushed pre-T0), commit+push at landing, `Session:` line in the commit body.
- m3 box posture: gates run only at a verified-quiet window; heavy cells route to bmo via `agent-mail rig run`.
