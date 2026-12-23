# Plan 596 — Batch 602: the Locals v0.2.2 delta-revisit transcription (Research 580's staged pool)

**Status:** LANDED 2026-12-23 (zed-amo-i596-locals@amo, epoch 1798040085 — the landing commit; the lease discharged by the snapshot LANDING row). Plan-first per Protocol A step 0 (the 12-20 verdict staged "plans plan-first UNCLAIMED" but no plan file was written — this file is it). The distill verdict gate already ran 2 rounds AGREE (session `549b5ef0-4e68-499e-833f-fdcd383d6e51`, 2026-12-20; r1 REVISE caught the prior-visit miss — Locals was already distilled 2026-10-25 @ `32cf2feb`: Research 315 / Plan 282 / Batch 278, four rules in `entries_gpu_126`). THIS batch is the AUTHORING lane over the staged pool; the verdict is NOT re-litigated.

**Source:** `Generated-Computers/Locals` — the 12-20 pin `be1474c2a9830ccfac8eb07c7bbaed29d84b5e49` (v0.2.2, Apache-2.0; LICENSE FLIP verified at both pins: prior `32cf2feb` = MIT v0.2.1). Young fast-moving source: T0 re-clones at the CURRENT tip and re-pins; the two-pin delta walk re-runs; drift re-adjudicated per row. **Old-surface rules cite BOTH pins** (quote at `be1474c2` + "present at `32cf2feb`"), never tip-only.

**Controlling records:** `.research/580_locals_v022_delta_revisit.md` (the verdict + ranked pool); `.distill/001_mining_queue_snapshot.md` — the 2026-12-20 DELTA REVISIT row (the pool) + the 2026-12-23 F6 STAGED-FEED row (Batch 601's omlx transient-copy wave = the R9/R10 second-instance feed this batch consumes).

## Tasks

- [x] T0 — re-clone `.raw/Locals` shallow at the CURRENT tip; record tip vs `be1474c2`; license re-check in-tree at the new tip; the two-pin delta enumeration re-run (NEW-at-tip rows + the un-adjudicated OLD surface: blocks.py certification, regions/treedec, budget masking, tree.py LSE, mixed.py one-pass, the 4-script audit kit, sample_each, poison/watchdog recovery, parked rows, admission fixed-state bill, prealloc double-KV, prefill score ladder, DiskPromptCache cross-model cap)
- [x] T1 — dedup re-run at landing HEAD, 3+ vocabularies per candidate; prior-visit own-family greps (`entries_gpu_126` Batch 278's four rules: whole-step-gdn-decode-window-one-launch / constraint-row-recompute-on-device-not-table / ragged-batch-hybrid-feed-two-contracts / overlapped-branch-speculation-commit-or-discard + the two inherited Batch-278 riders) + the named compose-kin reads (entries_174 kv-growth-demand-doubling, entries_58/94, gpu_185, shared-prefix-freeze)
- [x] T2 — author the ranked pool (R2–R11, R14–R16; R17 Qwenputer stays LANE-INTEL/RECORD-ONLY; R1 dropped — `ragged-batch-hybrid-feed-two-contracts` owns it; R8 lazy visited-rows FOLDS into the lazy-row prefetch rider; R13 idle-background autotune FOLDS into the crash-quarantine rider — the two Batch-278 deferrals discharge HERE, never parallel candidates) + the faces (fewrow ×2 on `fewrow-mma-fragment-matvec-silicon-tiered-dispatch`, runtime-M-scalar contrast on `verify-width-named-scalars`, peak-watermark on `sampled-gauge-extremum`, the POSITIVE instances: one-shared-disk-cache per-model cap, compose_msl occurrence-guard, lookup-rewind second-instance on whole-step-gdn, hybrid-state-prefix second-instance, tree-attention LSE merge T0, env-switch positive) — ALL NotBenchable-by-domain (MLX serving metrics, the Batch-136 annotation posture); the B− conditional rows carry their pre-registered face fallbacks
- [x] T3 — consume the F6 feed (the Batch 601 verdict condition): the omlx transient-copy wave (#6878 start-is-None FULL DROP, #6666 layer-by-layer free, #6419 single-row banks as views, #6712 pre-reserve+early-clear, #6867 pooled index bank LAZY via mx.depends, #6853 quantize-drafter-without-full-copy, #6852 never-loaded MTP filter, #6864 load-time MXFP8) rides R9 (`admission-bills-per-request-fixed-state-not-just-kv`) / R10 (`kv-preallocated-to-target-stops-transient-double-cache`) as SECOND-ENGINE-INSTANCE citations at their landing — never parallel candidates
- [x] T4 — fixtures batch602 standalone rustc debug AND -O zero warnings
- [x] T5 — standing gates: clippy -D ×4 postures; lib ×4 (default / kernel+perf+sec / rust_perf_bench / no-features); retrieval floors + the Issue-170 regression lane (corpus delta → owed); pins_manifest --write; count web one-landing; freeze NOT owed if zero clippy_lints corpus delta (the B368 class — verify at T2 close, flip the call if delta); score-bench owed iff clippy-corpus delta (assert zero); fmt gate; numbering + dual_allocation pre-push
- [x] T6 — records: `.research/580` status → LANDED row; AGENTS/docs count updates; snapshot LANDING row (discharge this claim); highwaters same-commit
- [x] T7 — commit + push; teardown `.raw/Locals` + /tmp/b602* at the landing

## Binding caveats (from the verdict)

- arXiv 2610.09139 NOT read — rules CITE its construction numbers, never re-derive.
- docs/benchmarks + why-faster body UNREAD — re-read rows in Research 580.
- Python/MLX original fixtures — transcription-posture fixtures mandatory.
- The macOS Metal command-buffer watchdog drop class = lane intel for the Metal lanes (marks/rewind reference design; named-not-filed per the verdict — do not file from this batch).

Session: zed-amo-i596-locals@amo, epoch 1798040085.
